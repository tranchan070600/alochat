use super::*;
use crate::ui::action_menu::{action, colored_action, configure, item_button, submenu};

pub(super) fn draw_conv_action_menu(
    ui: &mut egui::Ui,
    state: &mut AppState,
    runtime: &RuntimeHandle,
    pal: &ZaloPalette,
    conv: &DbConversation,
    key: &ThreadKey,
) {
    configure(ui);
    let max_height = (ui.ctx().content_rect().height() - 32.0).max(120.0);
    // Measure against the viewport, not just the space below the click. The popup
    // can then move upward to fit before scrolling is needed on short windows.
    ui.set_max_height(max_height);
    egui::ScrollArea::vertical()
        .id_salt(("conversation_action_menu", &key.thread_id, key.db_type()))
        .max_height(max_height)
        .auto_shrink([false, true])
        .show(ui, |ui| draw_contents(ui, state, runtime, pal, conv, key));
}

fn draw_contents(
    ui: &mut egui::Ui,
    state: &mut AppState,
    runtime: &RuntimeHandle,
    pal: &ZaloPalette,
    conv: &DbConversation,
    key: &ThreadKey,
) {
    let lang = state.settings.ui_language.clone();
    if action(ui, pal, IconKind::PopOut, tr(&lang, "Mở cửa sổ riêng")).clicked() {
        runtime.send(UiCommand::OpenPopoutThread(key.clone()));
        ui.close();
    }
    ui.separator();
    let pin_label = if conv.is_pinned {
        tr(&lang, "Bỏ ghim hội thoại")
    } else {
        tr(&lang, "Ghim hội thoại")
    };
    if action(ui, pal, IconKind::Pin, pin_label).clicked() {
        runtime.send(UiCommand::SetPinned {
            thread: key.clone(),
            pinned: !conv.is_pinned,
        });
        ui.close();
    }

    if conv.is_muted {
        if action(ui, pal, IconKind::VolumeOn, tr(&lang, "Bật thông báo")).clicked() {
            runtime.send(UiCommand::SetMuted {
                thread: key.clone(),
                muted: false,
                duration: MuteDuration::Forever,
            });
            ui.close();
        }
    } else {
        submenu(
            ui,
            pal,
            IconKind::BellOff,
            tr(&lang, "Tắt thông báo"),
            |ui| {
                for (label, duration) in [
                    ("Trong 1 giờ", MuteDuration::OneHour),
                    ("Trong 4 giờ", MuteDuration::FourHours),
                    ("Cho đến 8:00 sáng", MuteDuration::Until8Am),
                    ("Cho đến khi mở lại", MuteDuration::Forever),
                ] {
                    if action(ui, pal, IconKind::Timer, tr(&lang, label)).clicked() {
                        runtime.send(UiCommand::SetMuted {
                            thread: key.clone(),
                            muted: true,
                            duration,
                        });
                        ui.close();
                    }
                }
            },
        );
    }

    SubMenuButton::from_button(
        item_button(IconKind::Tag, tr(&lang, "Phân loại"), pal.text_primary)
            .right_text(SubMenuButton::arrow_atom(Some(pal.text_secondary))),
    )
    .config(MenuConfig::new().close_behavior(PopupCloseBehavior::CloseOnClickOutside))
    .ui(ui, |ui| {
        configure(ui);
        if state.labels.is_empty() {
            ui.label(theme::regular(
                tr(&lang, "Chưa có thẻ phân loại"),
                12.5,
                pal.text_muted,
            ));
        } else {
            let assigned =
                if let Some(idx) = state.conversations.iter().position(|c| {
                    c.thread_id == conv.thread_id && c.thread_type == conv.thread_type
                }) {
                    let c = &state.conversations[idx];
                    cached_label_ids_for(&mut state.conv_label_ids_cache, c).to_vec()
                } else {
                    state.cached_conv_label_ids(conv).to_vec()
                };
            let labels = state.labels.clone();
            for lbl in &labels {
                let has_lbl = assigned.iter().any(|id| id == &lbl.id);
                let swatch = parse_hex_color(&lbl.color, pal.accent_blue);
                let display_lbl = label_display_text(lbl);
                if label_menu_row(ui, pal, Some(swatch), &display_lbl, has_lbl).clicked() {
                    let mut next = assigned.clone();
                    if has_lbl {
                        next.retain(|id| id != &lbl.id);
                    } else {
                        next.push(lbl.id.clone());
                    }
                    if let Some(c) = state.conversations.iter_mut().find(|c| {
                        c.thread_id == conv.thread_id && c.thread_type == conv.thread_type
                    }) {
                        c.labels_json =
                            serde_json::to_string(&next).unwrap_or_else(|_| "[]".to_string());
                    }
                    runtime.send(UiCommand::SetConversationLabels {
                        thread: key.clone(),
                        label_ids: next,
                    });
                }
            }
        }
        ui.separator();
        if colored_action(
            ui,
            IconKind::Settings,
            tr(&lang, "+ Quản lý nhãn phân loại").trim_start_matches("+ "),
            pal.accent_blue,
        )
        .clicked()
        {
            state.modal = ModalKind::LabelManager {
                editing_id: None,
                name_input: String::new(),
                emoji_input: String::new(),
                color_idx: 0,
            };
            ui.close();
        }
    });

    let unread_label = if conv.unread_count > 0 {
        tr(&lang, "Đánh dấu đã đọc")
    } else {
        tr(&lang, "Đánh dấu chưa đọc")
    };
    if action(
        ui,
        pal,
        if conv.unread_count > 0 {
            IconKind::DoubleCheck
        } else {
            IconKind::Chat
        },
        unread_label,
    )
    .clicked()
    {
        runtime.send(UiCommand::MarkUnread {
            thread: key.clone(),
            unread: conv.unread_count == 0,
        });
        ui.close();
    }

    ui.separator();

    if conv.thread_type == thread_type::USER
        && !conv.is_cloud
        && action(ui, pal, IconKind::Edit, tr(&lang, "Đổi tên gợi nhớ")).clicked()
    {
        let existing_alias = state
            .users
            .get(&conv.thread_id)
            .map(|u| u.alias.clone())
            .unwrap_or_default();
        let current_name = state.resolve_sender_real_name(&conv.thread_id, &conv.title);
        state.modal = ModalKind::AliasEdit {
            uid: conv.thread_id.clone(),
            current_name,
            alias_input: existing_alias,
        };
        ui.close();
    }

    if conv.thread_type == thread_type::GROUP {
        if action(ui, pal, IconKind::InfoPanel, tr(&lang, "Xem thông tin")).clicked() {
            select_thread(ui.ctx(), state, runtime, key.clone());
            state.right_drawer_open = true;
            ui.close();
        }
        if action(ui, pal, IconKind::Settings, tr(&lang, "Quản lý nhóm")).clicked() {
            if state.groups.contains_key(&conv.thread_id) {
                right_drawer::open_group_management(
                    state,
                    runtime,
                    &conv.thread_id,
                    GroupMgmtTab::Settings,
                );
            } else {
                select_thread(ui.ctx(), state, runtime, key.clone());
                state.right_drawer_open = true;
                runtime.send(UiCommand::RefreshGroupInfo(conv.thread_id.clone()));
            }
            ui.close();
        }
    }

    if !conv.is_cloud {
        submenu(
            ui,
            pal,
            IconKind::Timer,
            &format!(
                "{} ({})",
                tr(&lang, "Tin nhắn tự xóa"),
                tr(&lang, format_ttl_label(conv.auto_delete_ttl))
            ),
            |ui| {
                for &(ttl_ms, label) in TTL_OPTIONS {
                    let selected = conv.auto_delete_ttl == ttl_ms
                        || (ttl_ms == 0 && conv.auto_delete_ttl <= 0);
                    if label_menu_row(ui, pal, None, tr(&lang, label), selected).clicked() {
                        runtime.send(UiCommand::SetAutoDeleteTtl {
                            thread: key.clone(),
                            ttl_ms,
                        });
                        ui.close();
                    }
                }
            },
        );

        let hide_label = if conv.is_hidden {
            tr(&lang, "Hiện trò chuyện")
        } else {
            tr(&lang, "Ẩn trò chuyện")
        };
        if action(
            ui,
            pal,
            if conv.is_hidden {
                IconKind::Eye
            } else {
                IconKind::EyeOff
            },
            hide_label,
        )
        .clicked()
        {
            if !conv.is_hidden && state.hidden_pin_md5.is_none() {
                state.modal = ModalKind::HiddenPinSetup {
                    target_thread: Some(key.clone()),
                    pin_input: String::new(),
                    confirm_pin: String::new(),
                    is_reset: false,
                };
            } else {
                runtime.send(UiCommand::SetConversationHidden {
                    thread: key.clone(),
                    hidden: !conv.is_hidden,
                });
            }
            ui.close();
        }

        if conv.is_archived || state.settings.archived_chat_status {
            let archive_label = if conv.is_archived {
                tr(&lang, "Chuyển về Ưu tiên")
            } else {
                tr(&lang, "Chuyển sang Khác")
            };
            if action(ui, pal, IconKind::Folder, archive_label).clicked() {
                runtime.send(UiCommand::SetConversationArchived {
                    thread: key.clone(),
                    archived: !conv.is_archived,
                });
                ui.close();
            }
        }

        let is_share_blocked = state.block_sharing_threads.contains(&conv.thread_id)
            || conv
                .thread_id
                .strip_prefix('g')
                .is_some_and(|stripped| state.block_sharing_threads.contains(stripped));
        let share_label = if is_share_blocked {
            tr(&lang, "Bỏ chặn chia sẻ")
        } else {
            tr(&lang, "Chặn chia sẻ")
        };
        if action(ui, pal, IconKind::Lock, share_label).clicked() {
            runtime.send(UiCommand::SetBlockSharing {
                thread: key.clone(),
                blocked: !is_share_blocked,
            });
            ui.close();
        }

        if action(ui, pal, IconKind::Reminder, tr(&lang, "Tạo nhắc hẹn")).clicked() {
            let default_dt = Local::now() + Duration::hours(1);
            state.modal = ModalKind::CreateBoardItem {
                thread: key.clone(),
                is_reminder: true,
                title: String::new(),
                hours_from_now: 1,
                repeat: 0,
                pin: false,
                edit_topic_id: None,
                date_str: default_dt.format("%d/%m/%Y").to_string(),
                time_str: default_dt.format("%H:%M").to_string(),
            };
            ui.close();
        }
    }

    if action(
        ui,
        pal,
        IconKind::ArrowDown,
        tr(&lang, "Xuất lịch sử trò chuyện"),
    )
    .clicked()
    {
        runtime.send(UiCommand::ExportThreadMessagesJson {
            thread: key.clone(),
        });
        ui.close();
    }

    if !conv.is_cloud {
        ui.separator();

        if conv.thread_type == thread_type::USER {
            let is_blocked = state
                .users
                .get(&conv.thread_id)
                .is_some_and(|u| u.is_blocked)
                || state.blocked_users.iter().any(|u| u.uid == conv.thread_id);
            let block_label = if is_blocked {
                tr(&lang, "Bỏ chặn người này")
            } else {
                tr(&lang, "Chặn người này")
            };
            if colored_action(
                ui,
                IconKind::Ban,
                block_label,
                if is_blocked {
                    pal.accent_blue
                } else {
                    pal.danger_red
                },
            )
            .clicked()
            {
                if is_blocked {
                    runtime.send(UiCommand::UnblockUser(conv.thread_id.clone()));
                } else {
                    let name = state.user_display_label(&conv.thread_id, &conv.title);
                    state.modal = ModalKind::Confirm(ConfirmAction::BlockUser {
                        uid: conv.thread_id.clone(),
                        name,
                    });
                }
                ui.close();
            }
        } else if conv.thread_type == thread_type::GROUP {
            let owner_must_transfer = state.groups.get(&conv.thread_id).is_some_and(|g| {
                let is_owner = !state.self_uid.is_empty() && g.creator_id == state.self_uid;
                let member_count = g
                    .total_member
                    .max(g.member_ids.len() as i32)
                    .max(g.members.len() as i32);
                is_owner && member_count > 1
            });
            if colored_action(ui, IconKind::Forward, tr(&lang, "Rời nhóm"), pal.danger_red)
                .clicked()
            {
                if owner_must_transfer {
                    state.show_toast(
                        tr(
                            &lang,
                            "Bạn đang là trưởng nhóm. Vui lòng chuyển quyền trưởng nhóm trước khi rời nhóm.",
                        ),
                        true,
                    );
                    right_drawer::open_group_management(
                        state,
                        runtime,
                        &conv.thread_id,
                        GroupMgmtTab::Members,
                    );
                } else {
                    state.modal = ModalKind::Confirm(ConfirmAction::LeaveGroup {
                        group_id: conv.thread_id.clone(),
                        silent: false,
                    });
                }
                ui.close();
            }
        }

        if action(
            ui,
            pal,
            IconKind::ClearHistory,
            tr(&lang, "Xóa lịch sử trò chuyện"),
        )
        .clicked()
        {
            state.modal = ModalKind::Confirm(ConfirmAction::ClearHistory(key.clone()));
            ui.close();
        }

        if colored_action(
            ui,
            IconKind::Trash,
            tr(&lang, "Xóa hội thoại"),
            pal.danger_red,
        )
        .clicked()
        {
            state.modal = ModalKind::Confirm(ConfirmAction::DeleteConversation(key.clone()));
            ui.close();
        }
    }
}
