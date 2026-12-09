use super::*;
use crate::ui::action_menu::{configure, item_button, submenu};

pub(super) fn draw_message_context_menu(
    ui: &mut egui::Ui,
    state: &mut AppState,
    runtime: &RuntimeHandle,
    item: &BubbleItemContext<'_>,
    batch_msgs: &[DbMessage],
) {
    configure(ui);
    let height = (ui.ctx().content_rect().height() - 32.0).max(120.0);
    ui.set_max_height(height);
    ScrollArea::vertical()
        .id_salt(("message_action_menu", db_msg_key(item.msg)))
        .max_height(height)
        .auto_shrink([false, true])
        .show(ui, |ui| draw_contents(ui, state, runtime, item, batch_msgs));
}

fn draw_contents(
    ui: &mut egui::Ui,
    state: &mut AppState,
    runtime: &RuntimeHandle,
    item: &BubbleItemContext<'_>,
    batch_msgs: &[DbMessage],
) {
    let pal = theme::resolve_palette(
        state.theme,
        state.settings.accent_preset,
        state.settings.high_contrast_override,
    );
    let thread = item.thread;
    let msg = item.msg;
    let att = item.att;
    let now_ms = item.now_ms;
    let batch: &[DbMessage] = if batch_msgs.is_empty() {
        std::slice::from_ref(msg)
    } else {
        batch_msgs
    };
    let active_batch: Vec<DbMessage> = batch
        .iter()
        .filter(|m| !m.is_recalled && m.msg_type != "chat.undo")
        .cloned()
        .collect();
    let is_recalled = msg.is_recalled || msg.msg_type == "chat.undo";
    let is_poll = att.kind == AttachmentRenderKind::Poll
        || msg.msg_type == "group.poll"
        || msg.msg_type == "chat.poll";
    let is_share_blocked = is_thread_share_blocked(state, thread);

    let ui_lang = state.settings.ui_language.clone();
    let e2ee_active = is_e2ee_thread_active(state, thread);
    let e2ee_unsupported_tip =
        crate::i18n::tr(&ui_lang, "Chưa hỗ trợ trong hội thoại mã hóa đầu cuối");
    if !is_recalled
        && !is_poll
        && ui
            .add(item_button(
                IconKind::Reply,
                crate::i18n::tr(&ui_lang, "Trả lời"),
                pal.text_primary,
            ))
            .clicked()
    {
        if let Some(draft) = state.active_draft_mut() {
            draft.reply_to = Some(msg.clone());
        }
        let editor_id = composer_editor_id(thread);
        ui.ctx().memory_mut(|m| m.request_focus(editor_id));
        ui.close();
    }

    let text_payload = (!is_recalled
        && !msg.content_text.trim().is_empty()
        && !is_bubble_placeholder_text(&msg.content_text))
    .then(|| msg.content_text.clone());
    if ui
        .add_enabled(
            !is_share_blocked && text_payload.is_some(),
            item_button(
                IconKind::Copy,
                crate::i18n::tr(&ui_lang, "Sao chép văn bản"),
                pal.text_primary,
            ),
        )
        .clicked()
        && text_payload.is_some()
    {
        copy_styled_message_to_clipboard(ui.ctx(), msg);
        ui.close();
    }
    if text_payload.is_some() {
        let tr_key = db_msg_key(msg);
        if !tr_key.is_empty()
            && state.translated_messages.contains_key(&tr_key)
            && ui
                .add(item_button(
                    IconKind::Translate,
                    crate::i18n::tr(&ui_lang, "Ẩn bản dịch"),
                    pal.text_primary,
                ))
                .clicked()
        {
            state.translated_messages.remove(&tr_key);
            runtime.send(UiCommand::HideMessageTranslation(tr_key));
            ui.close();
        }
        if e2ee_active {
            ui.add_enabled(
                false,
                item_button(
                    IconKind::Translate,
                    crate::i18n::tr(&ui_lang, "Dịch văn bản"),
                    pal.text_primary,
                ),
            )
            .on_disabled_hover_text(e2ee_unsupported_tip);
        } else {
            submenu(
                ui,
                &pal,
                IconKind::Translate,
                crate::i18n::tr(&ui_lang, "Dịch văn bản"),
                |ui| {
                    for &(code, label) in zalo_proto::SUPPORTED_TRANSLATE_LANGS {
                        if ui
                            .add(item_button(IconKind::Translate, label, pal.text_primary))
                            .clicked()
                        {
                            trigger_translate_message(state, runtime, thread, msg, code);
                            ui.close();
                        }
                    }
                },
            );
        }
    }

    if !is_recalled
        && matches!(
            att.kind,
            AttachmentRenderKind::File | AttachmentRenderKind::Video | AttachmentRenderKind::Voice
        )
        && let Some(copy_file_cmd) = copy_file_command_for_att(att, Some(best_msg_jump_id(msg)))
        && ui
            .add_enabled(
                !is_share_blocked,
                item_button(
                    IconKind::Copy,
                    crate::i18n::tr(&ui_lang, "Sao chép tệp"),
                    pal.text_primary,
                ),
            )
            .clicked()
    {
        emit_sync_media_download_if_incoming(runtime, thread, msg);
        runtime.send(copy_file_cmd);
        ui.close();
    }

    if !is_recalled
        && att.kind == AttachmentRenderKind::File
        && !att.title.trim().is_empty()
        && ui
            .add(item_button(
                IconKind::FileDoc,
                crate::i18n::tr(&ui_lang, "Sao chép tên tệp"),
                pal.text_primary,
            ))
            .clicked()
    {
        ui.ctx().copy_text(att.title.trim().to_string());
        state.show_toast(crate::i18n::tr(&ui_lang, "Đã sao chép tên tệp"), false);
        ui.close();
    }

    let is_video_msg = !is_recalled
        && !att.url.trim().is_empty()
        && (att.kind == AttachmentRenderKind::Video
            || (att.kind == AttachmentRenderKind::File && has_video_extension(&att.title)));
    if is_video_msg {
        let vid_name = resolve_video_filename(msg, att);
        if ui
            .add(item_button(
                IconKind::VideoPlay,
                crate::i18n::tr(&ui_lang, "Phát video"),
                pal.text_primary,
            ))
            .clicked()
        {
            emit_sync_media_download_if_incoming(runtime, thread, msg);
            open_in_app_video_player(
                state,
                runtime,
                best_msg_jump_id(msg),
                att.url.clone(),
                vid_name.clone(),
            );
            ui.close();
        }
        if ui
            .add(item_button(
                IconKind::PopOut,
                crate::i18n::tr(&ui_lang, "Mở bằng ứng dụng ngoài"),
                pal.text_primary,
            ))
            .clicked()
        {
            emit_sync_media_download_if_incoming(runtime, thread, msg);
            runtime.send(UiCommand::DownloadAndOpenFile {
                url: att.url.clone(),
                filename: vid_name,
            });
            ui.close();
        }
    }

    if !is_recalled
        && att.kind == AttachmentRenderKind::File
        && !is_video_msg
        && !att.url.trim().is_empty()
    {
        let fname = if !att.title.trim().is_empty() {
            att.title.trim().to_string()
        } else {
            crate::i18n::tr(&ui_lang, "Tệp đính kèm").to_string()
        };
        if ui
            .add(item_button(
                IconKind::FileDoc,
                crate::i18n::tr(&ui_lang, "Xem trước tệp"),
                pal.text_primary,
            ))
            .clicked()
        {
            emit_sync_media_download_if_incoming(runtime, thread, msg);
            runtime.send(UiCommand::OpenDocumentPreview {
                url: att.url.clone(),
                filename: fname.clone(),
                title: fname.clone(),
            });
            ui.close();
        }
        if is_editable_text_filename(&fname)
            && ui
                .add(item_button(
                    IconKind::Edit,
                    crate::i18n::tr(&ui_lang, "Mở trong trình soạn thảo"),
                    pal.text_primary,
                ))
                .clicked()
        {
            if let Some(local_path) = resolve_cached_media_path(state, &att.url) {
                match std::fs::read(&local_path) {
                    Ok(bytes) if bytes.len() <= 2_000_000 => {
                        let content = String::from_utf8_lossy(&bytes).into_owned();
                        state.text_file_editor = Some(TextFileEditorState {
                            filename: fname,
                            content,
                            target_thread: Some(thread.clone()),
                            source_path: Some(local_path),
                        });
                        state.modal = ModalKind::TextFileEditor;
                    }
                    Ok(_) => {
                        state.show_toast(
                            crate::i18n::tr(&ui_lang, "Tệp quá lớn để mở trong trình soạn thảo."),
                            true,
                        );
                    }
                    Err(_) => {
                        state.show_toast(
                            crate::i18n::tr(&ui_lang, "Không đọc được nội dung tệp văn bản."),
                            true,
                        );
                    }
                }
            } else {
                runtime.send(UiCommand::OpenTextFileAttachmentInEditor {
                    url: att.url.clone(),
                    msg_id: best_msg_jump_id(msg),
                    thread: thread.clone(),
                    filename: fname,
                });
            }
            ui.close();
        }
    }

    if !is_recalled && att.kind == AttachmentRenderKind::Voice && !att.url.trim().is_empty() {
        let v2t_btn = ui
            .add_enabled(
                !e2ee_active,
                item_button(
                    IconKind::FormatText,
                    crate::i18n::tr(&ui_lang, "Chuyển văn bản"),
                    pal.text_primary,
                ),
            )
            .on_disabled_hover_text(e2ee_unsupported_tip);
        if !e2ee_active && v2t_btn.clicked() {
            runtime.send(UiCommand::RequestVoiceToText {
                thread: thread.clone(),
                msg_id: best_msg_jump_id(msg),
                url: att.url.clone(),
            });
            ui.close();
        }
    }

    let first_url = if !is_recalled {
        extract_first_inline_url(&msg.content_text).or_else(|| {
            let u = att.url.trim();
            (!u.is_empty()
                && matches!(
                    att.kind,
                    AttachmentRenderKind::Link | AttachmentRenderKind::GroupInviteCard
                ))
            .then(|| normalize_url_scheme(u))
        })
    } else {
        None
    };
    if let Some(link_url) = first_url.as_ref() {
        if ui
            .add(item_button(
                IconKind::Link,
                crate::i18n::tr(&ui_lang, "Sao chép liên kết"),
                pal.text_primary,
            ))
            .clicked()
        {
            ui.ctx().copy_text(link_url.clone());
            ui.close();
        }
        if ui
            .add(item_button(
                IconKind::Shield,
                crate::i18n::tr(&ui_lang, "Kiểm tra độ an toàn liên kết"),
                pal.text_primary,
            ))
            .clicked()
        {
            runtime.send(UiCommand::ScanUrlSafety(link_url.clone()));
            ui.close();
        }
    }

    if !is_recalled && is_poll {
        let pid = if att.poll_id > 0 {
            att.poll_id
        } else {
            extract_poll_id_from_content(&msg.content_json)
        };
        if pid > 0
            && state
                .poll_details
                .get(&pid)
                .is_none_or(|p| can_view_poll_voters(p, &state.self_uid, item.now_ms))
            && ui
                .add(item_button(
                    IconKind::Poll,
                    crate::i18n::tr(&ui_lang, "Xem người bình chọn"),
                    pal.text_primary,
                ))
                .clicked()
        {
            state.modal = ModalKind::PollVoters {
                group_id: thread.thread_id.clone(),
                poll_id: pid,
            };
            ui.close();
        }
    }

    if !is_recalled
        && matches!(
            att.kind,
            AttachmentRenderKind::Image | AttachmentRenderKind::Gif
        )
    {
        if let Some(copy_img_cmd) = copy_image_command_for_att(att, Some(best_msg_jump_id(msg)))
            && ui
                .add_enabled(
                    !is_share_blocked,
                    item_button(
                        IconKind::Image,
                        crate::i18n::tr(&ui_lang, "Sao chép hình ảnh"),
                        pal.text_primary,
                    ),
                )
                .clicked()
        {
            emit_sync_media_download_if_incoming(runtime, thread, msg);
            runtime.send(copy_img_cmd);
            ui.close();
        }
        if att.kind == AttachmentRenderKind::Gif
            && let Some(copy_file_cmd) = copy_file_command_for_att(att, Some(best_msg_jump_id(msg)))
            && ui
                .add_enabled(
                    !is_share_blocked,
                    item_button(
                        IconKind::Copy,
                        crate::i18n::tr(&ui_lang, "Sao chép tệp"),
                        pal.text_primary,
                    ),
                )
                .clicked()
        {
            emit_sync_media_download_if_incoming(runtime, thread, msg);
            runtime.send(copy_file_cmd);
            ui.close();
        }
        if text_payload.is_some()
            && ui
                .add_enabled(
                    !is_share_blocked,
                    item_button(
                        IconKind::Copy,
                        crate::i18n::tr(&ui_lang, "Sao chép chú thích"),
                        pal.text_primary,
                    ),
                )
                .clicked()
        {
            copy_styled_message_to_clipboard(ui.ctx(), msg);
            state.show_toast(crate::i18n::tr(&ui_lang, "Đã sao chép văn bản"), false);
            ui.close();
        }
    }

    if !is_recalled && att.kind == AttachmentRenderKind::Image {
        let ocr_path = resolve_cached_media_path(state, preferred_full_url(att))
            .or_else(|| resolve_cached_media_path(state, preferred_thumb_url(att)));
        let fallback_url = {
            let full = preferred_full_url(att).trim();
            if !full.is_empty() {
                full.to_string()
            } else {
                preferred_thumb_url(att).trim().to_string()
            }
        };
        if (ocr_path.is_some() || !fallback_url.is_empty())
            && ui
                .add(item_button(
                    IconKind::FormatText,
                    crate::i18n::tr(&ui_lang, "Nhận diện chữ"),
                    pal.text_primary,
                ))
                .clicked()
        {
            let label = if !att.title.trim().is_empty() {
                att.title.trim().to_string()
            } else {
                crate::i18n::tr(&ui_lang, "Hình ảnh").to_string()
            };
            state.ocr_state = OcrResultState {
                loading: true,
                text: String::new(),
                error: None,
                source_label: label.clone(),
                target_thread: Some(thread.clone()),
            };
            state.modal = ModalKind::OcrResult;
            if let Some(path) = ocr_path {
                runtime.send(UiCommand::RunImageOcrFromPath { path, label });
            } else {
                runtime.send(UiCommand::RunImageOcrFromUrl {
                    url: fallback_url,
                    msg_id: best_msg_jump_id(msg),
                    thread: thread.clone(),
                    label,
                });
            }
            ui.close();
        }
    }

    let save_url = if !is_recalled
        && matches!(
            att.kind,
            AttachmentRenderKind::Image
                | AttachmentRenderKind::Gif
                | AttachmentRenderKind::Video
                | AttachmentRenderKind::File
                | AttachmentRenderKind::Voice
                | AttachmentRenderKind::Sticker
        ) {
        let u = preferred_full_url(att);
        if !u.is_empty() {
            Some(u.to_string())
        } else if att.kind == AttachmentRenderKind::Sticker && att.sticker_id > 0 {
            state
                .resolve_sticker_detail(att.sticker_id)
                .map(crate::state::best_sticker_detail_url)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        } else {
            None
        }
    } else {
        None
    };
    if let Some(url) = save_url
        && ui
            .add_enabled(
                !is_share_blocked,
                item_button(
                    IconKind::ArrowDown,
                    crate::i18n::tr(&ui_lang, "Lưu về máy..."),
                    pal.text_primary,
                ),
            )
            .clicked()
    {
        if matches!(
            att.kind,
            AttachmentRenderKind::Image | AttachmentRenderKind::Video | AttachmentRenderKind::File
        ) {
            emit_sync_media_download_if_incoming(runtime, thread, msg);
        }
        let default_filename = if att.kind == AttachmentRenderKind::Video {
            resolve_video_filename(msg, att)
        } else if !att.title.trim().is_empty() {
            att.title.trim().to_string()
        } else {
            url.split('?')
                .next()
                .and_then(|p| p.rsplit('/').next())
                .filter(|s| !s.is_empty())
                .unwrap_or("tep_dinh_kem")
                .to_string()
        };
        runtime.send(UiCommand::PickAndSaveMedia {
            url,
            default_filename,
        });
        ui.close();
    }

    if ui
        .add_enabled(
            !is_share_blocked && !active_batch.is_empty(),
            item_button(
                IconKind::Forward,
                crate::i18n::tr(&ui_lang, "Chuyển tiếp"),
                pal.text_primary,
            ),
        )
        .clicked()
    {
        if active_batch.len() > 1 {
            state.modal = ModalKind::ForwardMessages {
                msgs: active_batch.clone(),
                search: String::new(),
                selected_targets: Vec::new(),
                comment: String::new(),
            };
        } else {
            state.modal = ModalKind::ForwardMessage {
                msg: msg.clone(),
                search: String::new(),
                selected_targets: Vec::new(),
                comment: String::new(),
            };
        }
        ui.close();
    }

    if !is_share_blocked && !is_recalled && !matches!(att.kind, AttachmentRenderKind::Deleted) {
        submenu(
            ui,
            &pal,
            IconKind::Reply,
            crate::i18n::tr(&ui_lang, "Chuyển tiếp kèm trích dẫn"),
            |ui| {
                let pal = theme::resolve_palette(
                    state.theme,
                    state.settings.accent_preset,
                    state.settings.high_contrast_override,
                );
                let comment_id = Id::unique(("fwd_quote_comment", &msg.msg_id, &msg.cli_msg_id));
                let urgent_id = Id::unique(("fwd_quote_urgent", &msg.msg_id, &msg.cli_msg_id));
                let mut comment = ui
                    .ctx()
                    .data(|d| d.get_temp::<String>(comment_id).unwrap_or_default());
                let mut urgent = ui
                    .ctx()
                    .data(|d| d.get_temp::<bool>(urgent_id).unwrap_or(false));
                ui.set_min_width(240.0);
                ui.add(
                    TextEdit::singleline(&mut comment)
                        .hint_text(crate::i18n::tr(&ui_lang, "Lời nhắn kèm (tùy chọn)..."))
                        .desired_width(220.0),
                );
                ui.checkbox(&mut urgent, crate::i18n::tr(&ui_lang, "Gửi khẩn cấp"));
                ui.ctx().data_mut(|d| {
                    d.insert_temp(comment_id, comment.clone());
                    d.insert_temp(urgent_id, urgent);
                });
                ui.separator();
                let targets = collect_forward_target_conversations(state, thread);
                if targets.is_empty() {
                    ui.label(theme::regular(
                        crate::i18n::tr(&ui_lang, "Không có hội thoại khả dụng"),
                        12.0,
                        pal.text_muted,
                    ));
                } else {
                    ScrollArea::vertical()
                        .id_salt(("fwd_quote_targets", &msg.msg_id, &msg.cli_msg_id))
                        .max_height(210.0)
                        .show(ui, |ui| {
                            for (tgt, label) in targets.into_iter().take(25) {
                                if ui
                                    .add(item_button(IconKind::Forward, &label, pal.text_primary))
                                    .clicked()
                                {
                                    let clean_comment = (!comment.trim().is_empty())
                                        .then(|| comment.trim().to_string());
                                    runtime.send(UiCommand::ForwardMessageWithQuote {
                                        target_threads: vec![tgt],
                                        msg: Box::new(msg.clone()),
                                        comment: clean_comment,
                                        urgent,
                                    });
                                    ui.ctx().data_mut(|d| {
                                        d.remove_temp::<String>(comment_id);
                                        d.remove_temp::<bool>(urgent_id);
                                    });
                                    ui.close();
                                }
                            }
                        });
                }
            },
        );
    }

    if !is_share_blocked && !is_recalled && att.kind == AttachmentRenderKind::Location {
        submenu(
            ui,
            &pal,
            IconKind::Forward,
            crate::i18n::tr(&ui_lang, "Chuyển tiếp vị trí nhanh"),
            |ui| {
                let pal = theme::resolve_palette(
                    state.theme,
                    state.settings.accent_preset,
                    state.settings.high_contrast_override,
                );
                let loc_info = extract_forward_location_info(msg, att);
                let coords_valid = att.lat.is_some()
                    && att.lon.is_some()
                    && loc_info.lat.is_finite()
                    && loc_info.lon.is_finite()
                    && (-90.0..=90.0).contains(&loc_info.lat)
                    && (-180.0..=180.0).contains(&loc_info.lon);
                if !coords_valid {
                    ui.label(theme::regular(
                        crate::i18n::tr(&ui_lang, "Tọa độ vị trí không hợp lệ"),
                        12.0,
                        pal.danger_red,
                    ));
                } else {
                    let targets = collect_forward_target_conversations(state, thread);
                    if targets.is_empty() {
                        ui.label(theme::regular(
                            crate::i18n::tr(&ui_lang, "Không có hội thoại khả dụng"),
                            12.0,
                            pal.text_muted,
                        ));
                    } else {
                        ScrollArea::vertical()
                            .id_salt(("fwd_location_targets", &msg.msg_id, &msg.cli_msg_id))
                            .max_height(220.0)
                            .show(ui, |ui| {
                                for (tgt, label) in targets.into_iter().take(25) {
                                    if ui
                                        .add(item_button(
                                            IconKind::Forward,
                                            &label,
                                            pal.text_primary,
                                        ))
                                        .clicked()
                                    {
                                        runtime.send(UiCommand::ForwardLocationMessage {
                                            target_threads: vec![tgt],
                                            info: loc_info.clone(),
                                            comment: None,
                                        });
                                        ui.close();
                                    }
                                }
                            });
                    }
                }
            },
        );
    }

    ui.separator();
    let can_save_cloud = !is_share_blocked
        && !active_batch.is_empty()
        && !state.send2me_id.is_empty()
        && thread.thread_id != state.send2me_id;
    if can_save_cloud
        && ui
            .add(item_button(
                IconKind::Cloud,
                crate::i18n::tr(&ui_lang, "Lưu vào Cloud"),
                pal.text_primary,
            ))
            .clicked()
    {
        runtime.send(UiCommand::ForwardMessagesBatch {
            msgs: active_batch.clone(),
            targets: vec![ThreadKey {
                thread_id: state.send2me_id.clone(),
                thread_type: ThreadType::User,
            }],
            comment: String::new(),
        });
        ui.close();
    }

    if !is_recalled
        && !msg.is_deleted
        && matches!(
            att.kind,
            AttachmentRenderKind::Image
                | AttachmentRenderKind::Gif
                | AttachmentRenderKind::Video
                | AttachmentRenderKind::File
                | AttachmentRenderKind::Voice
        )
        && ui
            .add(item_button(
                IconKind::CloudUpload,
                crate::i18n::tr(&ui_lang, "Lưu lên zCloud"),
                pal.text_primary,
            ))
            .clicked()
    {
        runtime.send(UiCommand::MigrateMessageToZCloud {
            thread: thread.clone(),
            msg: Box::new(msg.clone()),
        });
        ui.close();
    }

    if !is_recalled
        && (text_payload.is_some() || att.kind == AttachmentRenderKind::Image)
        && ui
            .add(item_button(
                IconKind::Tag,
                crate::i18n::tr(&ui_lang, "Tạo sản phẩm từ tin nhắn"),
                pal.text_primary,
            ))
            .clicked()
    {
        state.catalog_mgr.edit_product_id = None;
        state.catalog_mgr.form_name = text_payload
            .as_deref()
            .and_then(|t| t.lines().next())
            .map(|l| l.trim().chars().take(60).collect())
            .filter(|s: &String| !s.is_empty())
            .unwrap_or_else(|| crate::i18n::tr(&ui_lang, "Sản phẩm mới").to_string());
        state.catalog_mgr.form_price.clear();
        state.catalog_mgr.form_desc = text_payload.clone().unwrap_or_default();
        state.catalog_mgr.form_photo_paths.clear();
        state.catalog_mgr.form_existing_photos.clear();
        if att.kind == AttachmentRenderKind::Image {
            let img_url = preferred_full_url(att);
            if let Some(local_p) = resolve_cached_media_path(state, img_url) {
                state.catalog_mgr.form_photo_paths.push(local_p);
            } else if !img_url.trim().is_empty() {
                state
                    .catalog_mgr
                    .form_existing_photos
                    .push(img_url.to_string());
            }
        }
        state.catalog_mgr.loading = true;
        state.catalog_mgr.error = None;
        runtime.send(UiCommand::LoadCatalogs);
        state.modal = ModalKind::CatalogManager;
        ui.close();
    }

    if !is_recalled
        && ui
            .add(item_button(
                IconKind::InfoPanel,
                crate::i18n::tr(&ui_lang, "Thông tin tin nhắn"),
                pal.text_primary,
            ))
            .clicked()
    {
        open_message_info_modal(state, runtime, thread, msg);
        ui.close();
    }

    let menu_perms = resolve_group_permissions(state, thread);
    if !active_batch.is_empty() && menu_perms.can_pin {
        let map_key = AppState::thread_map_key(&thread.thread_id, thread.thread_type);
        let matching_pinned: Vec<PinnedTopicItem> = state
            .pinned_topics_by_thread
            .get(&map_key)
            .map(|topics| {
                topics
                    .iter()
                    .filter(|topic| {
                        let (_, t_msg_id, _) = parse_pinned_topic_preview(topic);
                        t_msg_id.as_deref().is_some_and(|tid| {
                            active_batch.iter().any(|m| {
                                (!m.msg_id.is_empty() && m.msg_id == tid)
                                    || (!m.cli_msg_id.is_empty() && m.cli_msg_id == tid)
                            })
                        })
                    })
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();

        if !matching_pinned.is_empty() {
            if ui
                .add(item_button(
                    IconKind::Pin,
                    crate::i18n::tr(&ui_lang, "Bỏ ghim tin nhắn"),
                    pal.text_primary,
                ))
                .clicked()
            {
                for t in matching_pinned {
                    runtime.send(UiCommand::UnpinTopic {
                        thread: thread.clone(),
                        topic_id: t.id,
                        topic_type: t.topic_type,
                    });
                }
                ui.close();
            }
        } else {
            let pin_btn = ui
                .add_enabled(
                    !e2ee_active,
                    item_button(
                        IconKind::Pin,
                        crate::i18n::tr(&ui_lang, "Ghim tin nhắn"),
                        pal.text_primary,
                    ),
                )
                .on_disabled_hover_text(e2ee_unsupported_tip);
            if !e2ee_active && pin_btn.clicked() {
                for m in &active_batch {
                    runtime.send(UiCommand::PinMessage {
                        thread: thread.clone(),
                        msg: m.clone(),
                    });
                }
                ui.close();
            }
        }
    }

    if !active_batch.is_empty() {
        let all_starred = active_batch.iter().all(|m| m.is_starred);
        let star_label = if all_starred {
            crate::i18n::tr(&ui_lang, "Bỏ đánh dấu quan trọng")
        } else {
            crate::i18n::tr(&ui_lang, "Đánh dấu tin quan trọng")
        };
        if ui
            .add(item_button(IconKind::Star, star_label, pal.text_primary))
            .clicked()
        {
            for m in &active_batch {
                runtime.send(UiCommand::ToggleMessageStar {
                    thread: thread.clone(),
                    msg: m.clone(),
                    starred: !all_starred,
                });
            }
            ui.close();
        }
    }

    if !is_recalled && menu_perms.can_create_post {
        let rem_btn = ui
            .add_enabled(
                !e2ee_active,
                item_button(
                    IconKind::Reminder,
                    crate::i18n::tr(&ui_lang, "Tạo nhắc hẹn"),
                    pal.text_primary,
                ),
            )
            .on_disabled_hover_text(e2ee_unsupported_tip);
        if !e2ee_active && rem_btn.clicked() {
            let seed = if !msg.content_text.trim().is_empty() {
                msg.content_text.replace(['\r', '\n'], " ")
            } else if !att.title.trim().is_empty() {
                att.title.trim().to_string()
            } else {
                crate::i18n::tr(&ui_lang, "Nhắc hẹn").to_string()
            };
            let title: String = seed.trim().chars().take(96).collect();
            state.modal = ModalKind::CreateBoardItem {
                thread: thread.clone(),
                is_reminder: true,
                title,
                hours_from_now: 1,
                repeat: 0,
                pin: false,
                edit_topic_id: None,
                date_str: Local::now().format("%d/%m/%Y").to_string(),
                time_str: "09:00".to_string(),
            };
            ui.close();
        }
    }

    if !is_recalled {
        let todo_btn = ui
            .add_enabled(
                !e2ee_active,
                item_button(
                    IconKind::Todo,
                    crate::i18n::tr(&ui_lang, "Tạo công việc"),
                    pal.text_primary,
                ),
            )
            .on_disabled_hover_text(e2ee_unsupported_tip);
        if !e2ee_active && todo_btn.clicked() {
            let summary = if !msg.content_text.trim().is_empty() {
                msg.content_text.trim().to_string()
            } else if !att.title.trim().is_empty() {
                att.title.trim().to_string()
            } else {
                attachment_fallback_label(&msg.msg_type).to_string()
            };
            let preview: String = summary
                .replace(['\r', '\n'], " ")
                .chars()
                .take(120)
                .collect();
            let content: String = summary.chars().take(500).collect();
            let tomorrow = Local::now() + chrono::Duration::days(1);
            state.modal = ModalKind::CreateTodoFromMessage {
                thread: thread.clone(),
                msg_id: best_msg_jump_id(msg),
                preview,
                content,
                assignee_uids: Vec::new(),
                due_date_str: tomorrow.format("%d/%m/%Y").to_string(),
                due_time_str: "09:00".to_string(),
            };
            ui.close();
        }
    }

    if !item.is_popout
        && !active_batch.is_empty()
        && ui
            .add(item_button(
                IconKind::CheckBox,
                crate::i18n::tr(&ui_lang, "Chọn nhiều tin nhắn"),
                pal.text_primary,
            ))
            .clicked()
    {
        state.multi_select_mode = true;
        state.selected_msg_ids.clear();
        for m in &active_batch {
            state.selected_msg_ids.insert(db_msg_key(m));
        }
        if let Some(last) = active_batch.last() {
            ui.ctx().data_mut(|d| {
                d.insert_temp(
                    Id::unique(("multi_select_anchor", &thread.thread_id, thread.db_type())),
                    Some(db_msg_key(last)),
                );
            });
        }
        ui.close();
    }

    ui.separator();

    let recallable_batch: Vec<DbMessage> = active_batch
        .iter()
        .filter(|m| m.is_self && !m.msg_id.trim().is_empty() && (now_ms - m.ts) < RECALL_LIMIT_MS)
        .cloned()
        .collect();
    if !recallable_batch.is_empty()
        && ui
            .add(item_button(
                IconKind::Undo,
                crate::i18n::tr(&ui_lang, "Thu hồi"),
                pal.danger_red,
            ))
            .clicked()
    {
        if recallable_batch.len() > 1 {
            runtime.send(UiCommand::UndoMessagesBatch {
                thread: thread.clone(),
                msgs: recallable_batch,
            });
        } else {
            runtime.send(UiCommand::RecallMessage {
                thread: thread.clone(),
                msg: recallable_batch[0].clone(),
            });
        }
        ui.close();
    }

    if ui
        .add(item_button(
            IconKind::Trash,
            crate::i18n::tr(&ui_lang, "Xóa chỉ ở phía tôi"),
            pal.danger_red,
        ))
        .clicked()
    {
        if batch.len() > 1 {
            runtime.send(UiCommand::DeleteMessagesBatch {
                thread: thread.clone(),
                msgs: batch.to_vec(),
                only_me: true,
            });
        } else {
            runtime.send(UiCommand::DeleteMessageForMe {
                thread: thread.clone(),
                msg: msg.clone(),
            });
        }
        ui.close();
    }

    let is_group_owner_or_admin = thread.thread_type == ThreadType::Group
        && state.groups.get(&thread.thread_id).is_some_and(|g| {
            g.creator_id == state.self_uid || g.admin_ids.contains(&state.self_uid)
        });
    let non_self_active: Vec<DbMessage> = active_batch
        .iter()
        .filter(|m| !m.is_self)
        .cloned()
        .collect();
    if is_group_owner_or_admin
        && !non_self_active.is_empty()
        && ui
            .add(item_button(
                IconKind::Trash,
                crate::i18n::tr(&ui_lang, "Xóa ở phía mọi người"),
                pal.danger_red,
            ))
            .clicked()
    {
        runtime.send(UiCommand::DeleteMessagesBatch {
            thread: thread.clone(),
            msgs: non_self_active,
            only_me: false,
        });
        ui.close();
    }

    if !is_recalled && !msg.is_self {
        let target_uid = if !msg.uid_from.trim().is_empty() {
            msg.uid_from.clone()
        } else if thread.thread_type == ThreadType::User {
            thread.thread_id.clone()
        } else {
            String::new()
        };
        if !target_uid.is_empty()
            && target_uid != state.self_uid
            && target_uid != state.send2me_id
            && ui
                .add(item_button(
                    IconKind::Ban,
                    crate::i18n::tr(&ui_lang, "Báo xấu"),
                    pal.danger_red,
                ))
                .clicked()
        {
            let display_name = state.user_display_label(&target_uid, &msg.sender_name);
            state.modal = ModalKind::ReportAbuse {
                target_uid,
                display_name,
            };
            ui.close();
        }
    }
}
