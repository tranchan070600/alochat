use super::*;

/// Reactions belong to the bubble footer, in reading order for both senders.
/// Reserve only the content width so a short message does not become full-width.
pub(super) fn draw_reaction_footer(
    ui: &mut egui::Ui,
    state: &mut AppState,
    runtime: &RuntimeHandle,
    pal: &ZaloPalette,
    thread: &ThreadKey,
    msgs: &[DbMessage],
    show_timestamp: bool,
    ttl_badge: Option<&str>,
    is_starred: bool,
) {
    let Some(last) = msgs.last() else {
        return;
    };
    let reactions: Vec<_> = msgs
        .iter()
        .flat_map(|m| m.reactions.iter().cloned())
        .collect();
    let summary = aggregate_reactions(&reactions);
    if summary.is_empty() {
        return;
    }
    let count_font = FontId::proportional(theme::scaled_size(11.5));
    let pills_width: f32 = summary
        .iter()
        .map(|(_, count)| {
            32.0 + ui
                .painter()
                .layout_no_wrap(count.to_string(), count_font.clone(), pal.text_secondary)
                .size()
                .x
        })
        .sum::<f32>()
        + 4.0 * summary.len().saturating_sub(1) as f32;
    let time = format_clock_time(last.ts);
    let time_width = if show_timestamp {
        ui.painter()
            .layout_no_wrap(
                time.clone(),
                FontId::proportional(theme::scaled_size(11.0)),
                pal.text_muted,
            )
            .size()
            .x
            + 8.0
    } else {
        0.0
    };
    let metadata_width = time_width
        + if is_starred { 18.0 } else { 0.0 }
        + ttl_badge.map_or(0.0, |ttl| {
            ui.painter()
                .layout_no_wrap(
                    ttl.to_owned(),
                    FontId::proportional(theme::scaled_size(10.0)),
                    pal.text_muted,
                )
                .size()
                .x
                + 22.0
        });
    let desired = pills_width + metadata_width;
    let width = ui
        .min_rect()
        .width()
        .max(desired)
        .min(ui.max_rect().width());
    ui.add_space(2.0);
    ui.allocate_ui_with_layout(
        Vec2::new(width, 0.0),
        Layout::left_to_right(Align::Center).with_main_wrap(true),
        |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
            draw_reaction_pills(ui, state, runtime, pal, thread, msgs);
            if show_timestamp || is_starred || ttl_badge.is_some() {
                if width >= desired {
                    ui.add_space((width - desired).max(4.0));
                }
                if show_timestamp {
                    ui.add(
                        Label::new(theme::regular(time, 11.0, pal.text_muted)).selectable(false),
                    );
                }
                if is_starred {
                    draw_starred_badge(ui, pal);
                }
                if let Some(ttl) = ttl_badge {
                    draw_ttl_micro_badge(ui, pal, ttl);
                }
            }
        },
    );
}

fn draw_reaction_pills(
    ui: &mut egui::Ui,
    state: &mut AppState,
    runtime: &RuntimeHandle,
    pal: &ZaloPalette,
    thread: &ThreadKey,
    msgs: &[DbMessage],
) {
    let Some(primary) = msgs.first() else {
        return;
    };
    let combined_msg;
    let summary_msg: &DbMessage = if msgs.len() == 1 {
        primary
    } else {
        let mut merged = primary.clone();
        merged.reactions = msgs
            .iter()
            .flat_map(|m| m.reactions.iter().cloned())
            .collect();
        combined_msg = merged;
        &combined_msg
    };

    let summary = aggregate_reactions(&summary_msg.reactions);
    let mut open_details = false;
    let multi_select = state.multi_select_mode;
    let draw_pills_content = |ui: &mut egui::Ui, state: &mut AppState, open_details: &mut bool| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        for (display_emoji, count) in summary {
            let (wire_icon, self_reacted) =
                resolve_wire_reaction_icon(summary_msg, &state.self_uid, &display_emoji);
            let kind = ReactionKind::from_icon(&wire_icon);
            let stroke = if self_reacted {
                Stroke::new(1.0, pal.accent_blue)
            } else {
                Stroke::NONE
            };
            let text_color = if self_reacted {
                pal.accent_blue
            } else {
                pal.text_secondary
            };

            let count_text = count.to_string();
            let font = FontId::proportional(theme::scaled_size(11.5));
            let galley = ui.painter().layout_no_wrap(count_text, font, text_color);
            let icon_zone_w = 24.0;
            let count_zone_w = galley.size().x + 8.0;
            let pill_w = icon_zone_w + count_zone_w;
            let pill_h = (22.0 * theme::current_font_scale().max(1.0))
                .round()
                .max(24.0);
            let (pill_rect, _) = ui.allocate_exact_size(Vec2::new(pill_w, pill_h), Sense::hover());

            let icon_rect = Rect::from_min_max(
                pill_rect.min,
                pos2(pill_rect.left() + icon_zone_w, pill_rect.bottom()),
            );
            let count_rect = Rect::from_min_max(
                pos2(pill_rect.left() + icon_zone_w, pill_rect.top()),
                pill_rect.max,
            );

            if ui.is_rect_visible(pill_rect) {
                ui.painter()
                    .rect_filled(pill_rect, CornerRadius::same(12), pal.reaction_bg);
                if !multi_select && ui.rect_contains_pointer(icon_rect) {
                    ui.painter().rect_filled(
                        icon_rect,
                        CornerRadius {
                            nw: 12,
                            sw: 12,
                            ne: 0,
                            se: 0,
                        },
                        pal.hover_bg,
                    );
                } else if !multi_select && ui.rect_contains_pointer(count_rect) {
                    ui.painter().rect_filled(
                        count_rect,
                        CornerRadius {
                            nw: 0,
                            sw: 0,
                            ne: 12,
                            se: 12,
                        },
                        pal.hover_bg,
                    );
                }
                ui.painter().rect_stroke(
                    pill_rect,
                    CornerRadius::same(12),
                    stroke,
                    StrokeKind::Inside,
                );
                let icon_center = pos2(pill_rect.left() + icon_zone_w * 0.5, pill_rect.center().y);
                if is_vector_reaction_kind(&kind) {
                    icons::paint_reaction_icon(ui.painter(), icon_center, 7.0, kind);
                } else if !icons::paint_extended_reaction_icon(
                    ui.painter(),
                    icon_center,
                    7.5,
                    &wire_icon,
                ) && !icons::paint_extended_reaction_icon(
                    ui.painter(),
                    icon_center,
                    7.5,
                    &display_emoji,
                ) {
                    paint_emoji_texture_or_text(
                        ui,
                        state,
                        icon_center,
                        13.0,
                        &display_emoji,
                        pal.text_primary,
                    );
                }
                let text_pos = pos2(
                    count_rect.center().x - galley.size().x * 0.5,
                    pill_rect.center().y - galley.size().y * 0.5,
                );
                ui.painter().galley(text_pos, galley, text_color);
            }

            if multi_select {
                continue;
            }

            let lang = state.settings.ui_language.clone();
            let reactors = state.reaction_reactor_names(summary_msg, &display_emoji);
            let tip = reactors.join(", ");
            let toggle_hint = if self_reacted {
                crate::i18n::tr(&lang, "Nhấn để bỏ cảm xúc")
            } else {
                crate::i18n::tr(&lang, "Nhấn để thả cảm xúc")
            };
            let icon_tip = if tip.is_empty() {
                toggle_hint.to_string()
            } else {
                format!("{toggle_hint}\n{tip}")
            };
            let count_tip = if tip.is_empty() {
                crate::i18n::tr(&lang, "Xem chi tiết cảm xúc").to_string()
            } else {
                format!(
                    "{} ({count})\n{tip}",
                    crate::i18n::tr(&lang, "Xem chi tiết")
                )
            };

            let e2ee_active = is_e2ee_thread_active(state, thread);
            let icon_resp = if e2ee_active {
                ui.interact(
                    icon_rect,
                    ui.scope_id()
                        .with(("react_icon", primary.id, &display_emoji)),
                    Sense::hover(),
                )
                .on_hover_text(crate::i18n::tr(
                    &state.settings.ui_language,
                    "Chưa hỗ trợ trong hội thoại mã hóa đầu cuối",
                ))
            } else {
                ui.interact(
                    icon_rect,
                    ui.scope_id()
                        .with(("react_icon", primary.id, &display_emoji)),
                    Sense::click(),
                )
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(icon_tip)
            };
            if !e2ee_active && icon_resp.clicked() {
                let target_msg = msgs
                    .iter()
                    .find(|m| {
                        m.reactions.iter().any(|r| {
                            r.uid == state.self_uid
                                && crate::state::reaction_display_emoji(&r.icon) == display_emoji
                        })
                    })
                    .unwrap_or(primary);
                runtime.send(UiCommand::AddReaction {
                    thread: thread.clone(),
                    msg: target_msg.clone(),
                    icon: if self_reacted {
                        String::new()
                    } else {
                        wire_icon
                    },
                });
            }

            let count_resp = ui
                .interact(
                    count_rect,
                    ui.scope_id()
                        .with(("react_cnt", primary.id, &display_emoji)),
                    Sense::click(),
                )
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(count_tip);
            if count_resp.clicked() {
                *open_details = true;
            }
        }
    };
    draw_pills_content(ui, state, &mut open_details);

    if open_details {
        let lang = state.settings.ui_language.clone();
        let total_reactions: usize = summary_msg
            .reactions
            .iter()
            .map(|r| usize::try_from(r.count.max(1)).unwrap_or(1))
            .sum();
        let entries = summary_msg
            .reactions
            .iter()
            .map(|r| {
                let base_name = if r.uid == state.self_uid {
                    crate::i18n::tr(&lang, "Bạn").to_string()
                } else {
                    state.user_display_label(&r.uid, "")
                };
                let display_name = if r.count > 1 {
                    format!("{base_name} (×{})", r.count)
                } else {
                    base_name
                };
                ReactionDetailEntry {
                    emoji: crate::state::reaction_display_emoji(&r.icon).to_string(),
                    wire_icon: r.icon.clone(),
                    uid: r.uid.clone(),
                    display_name,
                }
            })
            .collect();
        state.modal = ModalKind::ReactionDetails {
            title: format!("{} ({total_reactions})", crate::i18n::tr(&lang, "Cảm xúc")),
            thread: thread.clone(),
            msg_id: summary_msg.msg_id.clone(),
            cli_msg_id: summary_msg.cli_msg_id.clone(),
            entries,
        };
    }
}
