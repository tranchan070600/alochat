use super::*;

#[path = "folders/layout.rs"]
pub(crate) mod layout;
#[path = "folders/reorder.rs"]
mod reorder;

fn name_galley(ui: &egui::Ui, name: &str, color: Color32) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::simple(
        name.to_owned(),
        FontId::proportional(theme::scaled_size(11.5)),
        color,
        (ui.available_width() - 6.0).max(1.0),
    );
    job.halign = egui::Align::Center;
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

fn button_height(galley: &egui::Galley) -> f32 {
    (34.0 + galley.size().y + 7.0).max(58.0)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Counts {
    total: usize,
    unread: usize,
}

impl Counts {
    fn add(&mut self, conv: &DbConversation) {
        self.total += 1;
        self.unread += usize::from(conv.unread_count > 0 && !conv.is_muted);
    }

    fn tooltip(self, lang: &str, name: &str) -> String {
        format!(
            "{name}\n{} {} · {} {}",
            self.total,
            tr(lang, "cuộc trò chuyện"),
            self.unread,
            tr(lang, "chưa đọc (bật thông báo)")
        )
    }
}

fn counts(state: &mut AppState) -> (Counts, HashMap<String, Counts>) {
    let mut all = Counts::default();
    let mut folders: HashMap<_, _> = state
        .labels
        .iter()
        .map(|label| (label.id.clone(), Counts::default()))
        .collect();
    for conv in &state.conversations {
        // Neither the total nor the badge may reveal a hidden conversation.
        if conv.is_hidden {
            continue;
        }
        all.add(conv);
        let assigned = cached_label_ids_for(&mut state.conv_label_ids_cache, conv);
        for (index, id) in assigned.iter().enumerate() {
            if !assigned[..index].contains(id) {
                if let Some(count) = folders.get_mut(id) {
                    count.add(conv);
                }
            }
        }
    }
    (all, folders)
}

fn select(ctx: &egui::Context, state: &mut AppState, label_id: Option<&str>) {
    reset_to_default(ctx, state);
    // A folder includes both Priority and Other conversations.
    ctx.data_mut(|d| d.insert_temp(conv_extra_filter_id(), ConvExtraFilter::AllCombined));
    if let Some(id) = label_id {
        state.selected_label_ids.push(id.to_owned());
        state.selected_label_filter = Some(id.to_owned());
    }
}

fn manage(state: &mut AppState) {
    state.modal = ModalKind::LabelManager {
        editing_id: None,
        name_input: String::new(),
        emoji_input: String::new(),
        color_idx: 0,
    };
}

#[allow(clippy::too_many_arguments)]
fn folder_button(
    ui: &mut egui::Ui,
    pal: &ZaloPalette,
    name: &str,
    accessible_name: &str,
    icon: IconKind,
    color: Color32,
    active: bool,
    unread: usize,
    reorderable: bool,
) -> egui::Response {
    let text_color = if active {
        pal.accent_blue
    } else {
        pal.text_secondary
    };
    let galley = name_galley(ui, name, text_color);
    let height = button_height(&galley);
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), height),
        if reorderable {
            Sense::click_and_drag()
        } else {
            Sense::click()
        },
    );
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::Button, true, accessible_name);
        info.selected = Some(active);
        info
    });
    if ui.is_rect_visible(rect) {
        let fill = if active {
            pal.selected_bg
        } else if response.hovered() {
            pal.hover_bg
        } else {
            Color32::TRANSPARENT
        };
        ui.painter().rect_filled(rect, 6, fill);
        let icon_center = Pos2::new(rect.center().x, rect.top() + 18.0);
        icons::paint_icon(
            ui.painter(),
            icon_center,
            23.0,
            icon,
            if active { pal.accent_blue } else { color },
        );
        ui.painter().galley(
            Pos2::new(
                rect.center().x - galley.rect.center().x,
                rect.top() + 34.0 - galley.rect.top(),
            ),
            galley,
            text_color,
        );
        if unread > 0 {
            let text = if unread > 99 {
                "99+".to_owned()
            } else {
                unread.to_string()
            };
            let galley =
                ui.painter()
                    .layout_no_wrap(text, FontId::proportional(10.0), Color32::WHITE);
            let size = Vec2::new((galley.size().x + 7.0).max(16.0), 16.0);
            let badge = Rect::from_min_size(
                Pos2::new(rect.right() - size.x - 2.0, rect.top() + 2.0),
                size,
            );
            ui.painter().rect_filled(
                badge.expand(1.0),
                9,
                if active {
                    pal.selected_bg
                } else {
                    pal.sidebar_bg
                },
            );
            ui.painter().rect_filled(badge, 8, pal.accent_blue);
            ui.painter()
                .galley(badge.center() - galley.size() / 2.0, galley, Color32::WHITE);
        }
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect.shrink(1.0),
                6,
                Stroke::new(1.5, pal.accent_blue),
                StrokeKind::Inside,
            );
        }
    }
    if response.clicked() {
        response.request_focus();
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

pub(crate) fn draw(ui: &mut egui::Ui, state: &mut AppState, runtime: &RuntimeHandle) {
    if state.nav_tab != NavTab::Messages || state.settings.compact_navigation {
        return;
    }
    let pal = theme::resolve_palette(
        state.theme,
        state.settings.accent_preset,
        state.settings.high_contrast_override,
    );
    egui::Panel::left("chat_folders")
        .resizable(false)
        .exact_size(76.0)
        .show_separator_line(false)
        .frame(
            Frame::new()
                .fill(pal.sidebar_bg)
                .inner_margin(Margin::symmetric(4, 6)),
        )
        .show(ui, |ui| {
            let rect = ui.max_rect();
            ui.painter().vline(
                rect.right() + 3.0,
                rect.y_range(),
                Stroke::new(1.0, pal.border),
            );
            layout::toggle(ui, state, false);
            draw_contents(ui, state, runtime, false);
        });
}

pub(crate) fn draw_merged(ui: &mut egui::Ui, state: &mut AppState, runtime: &RuntimeHandle) {
    layout::toggle(ui, state, true);
    draw_contents(ui, state, runtime, true);
}

fn draw_contents(ui: &mut egui::Ui, state: &mut AppState, runtime: &RuntimeHandle, merged: bool) {
    if state.nav_tab != NavTab::Messages {
        return;
    }
    // Keep the rail and the existing multi-label popup in sync, also in avatar mode.
    sync_and_prune_selected_labels(state);
    let pal = theme::resolve_palette(
        state.theme,
        state.settings.accent_preset,
        state.settings.high_contrast_override,
    );
    let lang = state.settings.ui_language.clone();
    let (all, totals) = counts(state);
    let labels = state.labels.clone();
    let reorderable = labels.iter().all(|label| label.id.parse::<i64>().is_ok());
    let mut dropped = None;
    ui.spacing_mut().item_spacing.y = 3.0;
    let all_btn = ui
        .push_id("all", |ui| {
            folder_button(
                ui,
                &pal,
                tr(&lang, "Tất cả"),
                tr(&lang, "Tất cả thư mục"),
                IconKind::Chat,
                pal.text_secondary,
                state.selected_label_ids.is_empty(),
                all.unread,
                false,
            )
        })
        .inner
        .on_hover_text(all.tooltip(&lang, tr(&lang, "Tất cả thư mục")));
    if all_btn.clicked() {
        select(ui.ctx(), state, None);
    }

    if merged {
        all_btn.context_menu(|ui| {
            if ui.button(tr(&lang, "Quản lý thư mục")).clicked() {
                manage(state);
                ui.close();
            }
        });
    }

    let footer_h = if merged {
        0.0
    } else {
        button_height(&name_galley(ui, tr(&lang, "Quản lý"), pal.text_secondary))
    };
    let scroll_h = (ui.available_height() - footer_h - 9.0).max(0.0);
    egui::ScrollArea::vertical()
        .id_salt(("chat_folders_scroll", &state.self_uid))
        .max_height(scroll_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            reorder::edge_scroll(ui, &state.self_uid);
            for label in &labels {
                let name = label_display_text(label);
                let tooltip = totals
                    .get(&label.id)
                    .copied()
                    .unwrap_or_default()
                    .tooltip(&lang, &name);
                let accessible = format!("{}: {name}", tr(&lang, "Thư mục"));
                let response = ui
                    .push_id(&label.id, |ui| {
                        folder_button(
                            ui,
                            &pal,
                            &name,
                            &accessible,
                            IconKind::Folder,
                            parse_hex_color(&label.color, pal.text_secondary),
                            state.selected_label_ids.contains(&label.id),
                            totals.get(&label.id).map_or(0, |c| c.unread),
                            reorderable,
                        )
                    })
                    .inner
                    .on_hover_text(tooltip);
                if response.clicked() {
                    select(ui.ctx(), state, Some(&label.id));
                }
                if reorderable {
                    if let Some(action) =
                        reorder::handle_drag(ui, &response, label, &state.self_uid, &pal)
                    {
                        dropped = Some(action);
                    }
                }
            }
        });
    if !merged {
        ui.separator();
        let response = ui
            .push_id("manage", |ui| {
                folder_button(
                    ui,
                    &pal,
                    tr(&lang, "Quản lý"),
                    tr(&lang, "Quản lý thư mục"),
                    IconKind::Edit,
                    pal.text_secondary,
                    false,
                    0,
                    false,
                )
            })
            .inner
            .on_hover_text(tr(&lang, "Tạo, sửa và sắp xếp phân loại"));
        if response.clicked() {
            manage(state);
        }
    }
    if let Some((source, target, before)) = dropped {
        if let Some((labels, order)) = reorder::move_labels(&state.labels, &source, &target, before)
        {
            state.labels = labels;
            runtime.send(UiCommand::ReorderConversationLabelsV2(order));
            ui.ctx().request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_counts_exclude_hidden_deduplicate_and_refresh_membership() {
        let mut state = AppState::new(theme::ThemeMode::Dark);
        state.labels = vec![ConversationLabel {
            id: "work".into(),
            ..Default::default()
        }];
        state.conversations = (0..4)
            .map(|i| DbConversation {
                thread_id: i.to_string(),
                labels_json: "[\"work\",\"work\"]".into(),
                unread_count: 5,
                is_hidden: i == 3,
                is_muted: i == 2,
                is_archived: i == 1,
                ..Default::default()
            })
            .collect();
        let (all, folders) = counts(&mut state);
        assert_eq!(
            all,
            Counts {
                total: 3,
                unread: 2
            }
        );
        assert_eq!(folders["work"], all);
        state.conversations[0].labels_json = "[]".into();
        let (all, folders) = counts(&mut state);
        assert_eq!(
            all,
            Counts {
                total: 3,
                unread: 2
            }
        );
        assert_eq!(
            folders["work"],
            Counts {
                total: 2,
                unread: 1
            }
        );
        state.conversations[1].unread_count = 0;
        assert_eq!(counts(&mut state).1["work"].unread, 0);
    }
}
