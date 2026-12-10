//! Selection refreshes: visible data must not wait for optional side panels or receipts.
use super::*;

#[cfg(test)]
mod tests;

pub(super) struct SelectionRefresh {
    pub client: ZaloClient,
    pub ws: WsHandle,
    pub e2ee_svc: E2eeService,
    pub db_clone: ZaloDb,
    pub cache_clone: MediaCache,
    pub sticker_meta_clone: Arc<std::sync::Mutex<HashMap<String, (u32, u32)>>>,
    pub waveform_clone: Arc<std::sync::Mutex<HashSet<String>>>,
    pub active_arc: Arc<Mutex<Option<ThreadKey>>>,
    pub open_popouts: Arc<std::sync::Mutex<HashSet<ThreadKey>>>,
    pub cloud_cursors: Arc<Mutex<HashMap<String, CloudCursor>>>,
    pub user_page_limits: Arc<Mutex<HashMap<String, usize>>>,
    pub board_versions_select: Arc<Mutex<HashMap<String, i64>>>,
    pub pending_seen_bg: PendingSeenMap,
    pub tx_clone: mpsc::UnboundedSender<AppEvent>,
    pub ctx_clone: egui::Context,
    pub key_clone: ThreadKey,
    pub is_locked: bool,
    pub is_cloud: bool,
    pub last_peer_msg: Option<DbMessage>,
    pub prev_unread: i32,
    pub unread_anchor: Option<(String, i64)>,
    pub selection_generation: Arc<AtomicU64>,
    pub request_generation: u64,
}

impl SelectionRefresh {
    pub async fn run(self) {
        let Self {
            client,
            ws,
            e2ee_svc,
            db_clone,
            cache_clone,
            sticker_meta_clone,
            waveform_clone,
            active_arc,
            open_popouts,
            cloud_cursors,
            user_page_limits,
            board_versions_select,
            pending_seen_bg,
            tx_clone,
            ctx_clone,
            key_clone,
            is_locked,
            is_cloud,
            last_peer_msg,
            prev_unread,
            unread_anchor,
            selection_generation,
            request_generation,
        } = self;
        if let Ok(Some(raw_pins)) = db_clone.load_pinned_topics_json()
            && let Ok(cached_pins) =
                serde_json::from_str::<HashMap<String, Vec<PinnedTopicItem>>>(&raw_pins)
        {
            let pin_key = AppState::thread_map_key(&key_clone.thread_id, key_clone.thread_type);
            if let Some(topics) = cached_pins.get(&pin_key) {
                let _ = tx_clone.send(AppEvent::PinnedTopicsLoaded {
                    thread: key_clone.clone(),
                    topics: topics.clone(),
                });
            }
        }
        let cached_media = merge_thread_media_items(&db_clone, &key_clone);
        let _ = tx_clone.send(AppEvent::MediaStoreLoaded {
            thread: key_clone.clone(),
            items: cached_media,
            has_more: false,
        });
        let (cached_topics, cached_reminders) = load_cached_board_from_db(&db_clone, &key_clone);
        if !cached_topics.is_empty() || !cached_reminders.is_empty() {
            let _ = tx_clone.send(AppEvent::BoardLoaded {
                thread: key_clone.clone(),
                topics: cached_topics,
                reminders: cached_reminders,
            });
        }
        if let Ok(voice_items) =
            db_clone.list_thread_voice_messages(&key_clone.thread_id, key_clone.db_type(), 100)
        {
            let _ = tx_clone.send(AppEvent::ThreadVoiceItemsLoaded {
                thread: key_clone.clone(),
                items: voice_items,
            });
        }
        if key_clone.thread_type == ThreadType::Group {
            let cached_receipts = load_cached_thread_receipts(&db_clone, &key_clone);
            if !cached_receipts.is_empty() {
                let _ = tx_clone.send(AppEvent::ThreadMemberReceiptsUpdated {
                    thread: key_clone.clone(),
                    receipts: cached_receipts,
                });
            }
        }
        ctx_clone.request_repaint();
        let is_member_group = key_clone.thread_type == ThreadType::Group
            && db_clone
                .get_group(&key_clone.thread_id)
                .ok()
                .flatten()
                .is_some();

        let media_more = AtomicBool::new(false);
        tokio::join!(
            async {
                if !is_locked {
                    if let Err(err) = client
                        .remove_unread_mark(&key_clone.thread_id, key_clone.thread_type)
                        .await
                    {
                        tracing::warn!(
                            thread_id = %key_clone.thread_id,
                            error = %err,
                            "remove_unread_mark failed"
                        );
                    }
                    if let Some(ref m) = last_peer_msg {
                        send_thread_seen_receipt(&client, &e2ee_svc, &key_clone, m).await;
                    }
                }
            },
            async {
                if !is_cloud && key_clone.thread_type == ThreadType::User {
                    if should_refresh_user_profile(&db_clone, &key_clone.thread_id) {
                        for attempt in 0..2 {
                            if selection_generation.load(Ordering::Acquire) != request_generation {
                                break;
                            }
                            let updated = fetch_and_upsert_user_profile(
                                &client,
                                &db_clone,
                                &tx_clone,
                                &key_clone.thread_id,
                            )
                            .await;
                            ctx_clone.request_repaint();
                            if updated || attempt == 1 {
                                break;
                            }
                            tokio::time::sleep(Duration::from_millis(300)).await;
                        }
                    }
                }
            },
            async {
                if is_cloud || is_member_group {
                    let options = GetCloudMessageOptions {
                        is_old: false,
                        local_msg_ids: Vec::new(),
                        is_oa: is_cloud,
                    };
                    let mut result = client
                        .get_cloud_message(&key_clone.thread_id, None, &options)
                        .await;
                    if result.is_err()
                        && selection_generation.load(Ordering::Acquire) == request_generation
                    {
                        tokio::time::sleep(Duration::from_millis(300)).await;
                        if selection_generation.load(Ordering::Acquire) != request_generation {
                            return;
                        }
                        result = client
                            .get_cloud_message(&key_clone.thread_id, None, &options)
                            .await;
                    }
                    match result {
                        Ok(mut resp) => {
                            let has_more = resp.has_more != 0;
                            let cursor_key_bg = AppState::thread_map_key(
                                &key_clone.thread_id,
                                key_clone.thread_type,
                            );
                            let existing_cursor =
                                cloud_cursors.lock().await.get(&cursor_key_bg).cloned();
                            let keep_existing = existing_cursor.as_ref().is_some_and(|cur| {
                                !cur.last_msg_id.is_empty()
                                    && cur.last_msg_id != resp.last_msg_id
                                    && !is_numeric_id_newer(
                                        &cur.last_msg_id,
                                        Some(&resp.last_msg_id),
                                    )
                            });
                            if !keep_existing {
                                set_cloud_cursor(
                                    &db_clone,
                                    &cloud_cursors,
                                    &key_clone.thread_id,
                                    key_clone.thread_type,
                                    resp.last_msg_id.clone(),
                                    has_more,
                                )
                                .await;
                            }
                            apply_cloud_undos(
                                &db_clone,
                                &key_clone.thread_id,
                                key_clone.db_type(),
                                &resp.undos,
                            );
                            apply_delete_events(&db_clone, &resp.deletes);
                            persist_thread_messages_and_preview(
                                &db_clone,
                                &client,
                                &key_clone,
                                is_cloud,
                                &mut resp.messages,
                                Some(&pending_seen_bg),
                            )
                            .await;
                            if selection_generation.load(Ordering::Acquire) != request_generation {
                                return;
                            }
                            let (msgs, exact_more) = load_thread_page_accurate(
                                &db_clone,
                                &client,
                                &cloud_cursors,
                                &user_page_limits,
                                &key_clone,
                            )
                            .await;
                            resolve_missing_media_for_messages(
                                &msgs,
                                MediaResolveDeps {
                                    client: client.clone(),
                                    db: db_clone.clone(),
                                    cache: cache_clone.clone(),
                                    sticker_meta: Arc::clone(&sticker_meta_clone),
                                    waveform_requested: Arc::clone(&waveform_clone),
                                    event_tx: tx_clone.clone(),
                                    egui_ctx: ctx_clone.clone(),
                                },
                            );
                            let peer_to_mark_seen = if !is_locked && last_peer_msg.is_none() {
                                msgs.iter()
                                    .rev()
                                    .find(|m| !m.is_self && !m.msg_id.is_empty())
                                    .cloned()
                            } else {
                                None
                            };
                            let final_unread_anchor = unread_anchor.or_else(|| {
                                (prev_unread > 0)
                                    .then(|| compute_unread_anchor_non_self(&msgs, prev_unread))
                                    .flatten()
                            });
                            if selection_generation.load(Ordering::Acquire) != request_generation {
                                return;
                            }
                            let _ = tx_clone.send(AppEvent::ThreadMessagesLoaded {
                                thread: key_clone.clone(),
                                messages: msgs,
                                has_more: exact_more,
                                scroll_to_bottom: final_unread_anchor.is_none(),
                                unread_anchor: final_unread_anchor,
                            });
                            if let Ok(convs) = db_clone.list_conversations() {
                                let _ = tx_clone.send(AppEvent::ConversationsUpdated(convs));
                            }
                            let _ = tx_clone.send(AppEvent::MediaStoreLoaded {
                                thread: key_clone.clone(),
                                items: merge_thread_media_items(&db_clone, &key_clone),
                                has_more: media_more.load(Ordering::Acquire),
                            });
                            ctx_clone.request_repaint();
                            if let Some(m) = peer_to_mark_seen {
                                send_thread_seen_receipt(&client, &e2ee_svc, &key_clone, &m).await;
                            }
                        }
                        Err(err) => {
                            tracing::warn!(
                                thread_id = %key_clone.thread_id,
                                is_cloud,
                                error = %err,
                                "get_cloud_message failed"
                            );
                        }
                    }
                }
            },
            async {
                if !is_cloud && (key_clone.thread_type == ThreadType::User || is_member_group) {
                    refresh_pinned_topics_versioned(
                        &client,
                        &db_clone,
                        Some(&board_versions_select),
                        &tx_clone,
                        &key_clone,
                    )
                    .await;
                    ctx_clone.request_repaint();
                }

                if is_cloud || is_member_group {
                    let mut media_has_more = false;
                    if let Ok(preview_resp) = client
                        .get_media_store_preview(&key_clone.thread_id, is_cloud, 100)
                        .await
                    {
                        media_has_more |= preview_resp.has_more;
                        let db_items: Vec<DbMediaStoreItem> = preview_resp
                            .items
                            .into_iter()
                            .map(|item| proto_media_store_to_db(&key_clone, item))
                            .collect();
                        log_db_err(
                            db_clone.upsert_media_store_items(&db_items),
                            "upsert_media_store_items",
                        );
                    }
                    for media_kind in ["file", "link"] {
                        if let Ok(list_resp) = client
                            .get_media_store_list(
                                &key_clone.thread_id,
                                key_clone.thread_type,
                                is_cloud,
                                media_kind,
                                Some(40),
                                None,
                            )
                            .await
                        {
                            media_has_more |= list_resp.has_more;
                            let db_items: Vec<DbMediaStoreItem> = list_resp
                                .items
                                .into_iter()
                                .map(|item| proto_media_store_to_db(&key_clone, item))
                                .collect();
                            log_db_err(
                                db_clone.upsert_media_store_items(&db_items),
                                "upsert_media_store_list",
                            );
                        }
                    }
                    media_more.store(media_has_more, Ordering::Release);
                    let merged = merge_thread_media_items(&db_clone, &key_clone);
                    let _ = tx_clone.send(AppEvent::MediaStoreLoaded {
                        thread: key_clone.clone(),
                        items: merged,
                        has_more: media_has_more,
                    });

                    if is_member_group {
                        let (cached_topics, cached_reminders) =
                            load_cached_board_from_db(&db_clone, &key_clone);
                        let topics_res = client
                            .list_board_items(&key_clone.thread_id, 0, 1, 50, "", 0)
                            .await;
                        let reminders_res = client
                            .list_reminders(&key_clone.thread_id, ThreadType::Group, 1, 50)
                            .await;
                        if topics_res.is_ok() || reminders_res.is_ok() {
                            let topics = topics_res.unwrap_or(cached_topics);
                            let reminders = reminders_res.unwrap_or(cached_reminders);
                            sync_board_to_db(&db_clone, &key_clone, &topics, &reminders);
                            let _ = tx_clone.send(AppEvent::BoardLoaded {
                                thread: key_clone.clone(),
                                topics,
                                reminders,
                            });
                        }
                    }
                }
                if !is_cloud && key_clone.thread_type == ThreadType::User {
                    if let Ok(reminders) = client
                        .list_reminders(&key_clone.thread_id, ThreadType::User, 1, 50)
                        .await
                    {
                        sync_board_to_db(&db_clone, &key_clone, &[], &reminders);
                        let _ = tx_clone.send(AppEvent::BoardLoaded {
                            thread: key_clone.clone(),
                            topics: Vec::new(),
                            reminders,
                        });
                    }
                    let conv_type = resolve_peer_conv_type(&db_clone, &key_clone.thread_id);
                    match client
                        .last_online_with_conv_type(&key_clone.thread_id, conv_type)
                        .await
                    {
                        Ok(lo) => {
                            let _ = tx_clone.send(AppEvent::LastOnlineUpdated {
                                uid: key_clone.thread_id.clone(),
                                show_online_status: lo.settings.show_online_status,
                                last_online_ms: lo.last_online,
                            });
                            ctx_clone.request_repaint();
                        }
                        Err(err) => {
                            tracing::warn!(
                                uid = %key_clone.thread_id,
                                conv_type,
                                error = %err,
                                "last_online failed"
                            );
                        }
                    }
                }
                if key_clone.thread_type == ThreadType::Group {
                    fetch_and_apply_thread_message_statuses(
                        &StatusFetchCtx {
                            client: &client,
                            ws: &ws,
                            db: &db_clone,
                            active_thread: &active_arc,
                            open_popout_threads: &open_popouts,
                            cloud_cursors: &cloud_cursors,
                            user_page_limits: &user_page_limits,
                            event_tx: &tx_clone,
                            egui_ctx: &ctx_clone,
                        },
                        &key_clone,
                        &[],
                        false,
                    )
                    .await;
                }
            },
        );
    }
}
