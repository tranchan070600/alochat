use super::*;
use crate::contact_activity::{self, ActivityFilter, ActivityRow, ActivitySort};
use egui::{pos2, vec2};

fn refresh(state: &mut AppState, runtime: &RuntimeHandle) {
    let manager = &mut state.contact_activity;
    if manager.busy() {
        return;
    }
    manager.request_id = manager.request_id.wrapping_add(1);
    manager.loading = true;
    manager.error = None;
    manager.selected.clear();
    manager.confirming = false;
    runtime.send(UiCommand::LoadContactActivity {
        request_id: manager.request_id,
    });
}

fn draw_filters(ui: &mut egui::Ui, state: &mut AppState, runtime: &RuntimeHandle, lang: &str) {
    let manager = &state.contact_activity;
    let previous = (
        manager.groups,
        manager.filter,
        manager.sort,
        manager.query.clone(),
        manager.label.clone(),
    );
    ui.add_enabled_ui(!manager.busy(), |ui| {
        ui.horizontal_wrapped(|ui| {
            let manager = &mut state.contact_activity;
            ui.selectable_value(&mut manager.groups, false, tr(lang, "Bạn bè"));
            ui.selectable_value(&mut manager.groups, true, tr(lang, "Nhóm"));
            if ui
                .add_enabled(!manager.loading, Button::new(tr(lang, "Làm mới")))
                .clicked()
            {
                refresh(state, runtime);
            }
        });
        ui.add_space(6.0);
        let manager = &mut state.contact_activity;
        ui.add(
            TextEdit::singleline(&mut manager.query)
                .hint_text(tr(lang, "Tìm theo tên"))
                .desired_width(f32::INFINITY),
        );
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("activity_filter")
                .selected_text(tr(lang, manager.filter.label()))
                .show_ui(ui, |ui| {
                    for filter in [
                        ActivityFilter::All,
                        ActivityFilter::NoHistory,
                        ActivityFilter::UnderTen,
                        ActivityFilter::Inactive90,
                        ActivityFilter::Inactive180,
                        ActivityFilter::Inactive365,
                    ] {
                        ui.selectable_value(&mut manager.filter, filter, tr(lang, filter.label()));
                    }
                });
            egui::ComboBox::from_id_salt("activity_sort")
                .selected_text(tr(lang, manager.sort.label()))
                .show_ui(ui, |ui| {
                    for sort in [
                        ActivitySort::Name,
                        ActivitySort::Least,
                        ActivitySort::Most,
                        ActivitySort::Oldest,
                        ActivitySort::Newest,
                    ] {
                        ui.selectable_value(&mut manager.sort, sort, tr(lang, sort.label()));
                    }
                });
            let name = manager
                .label
                .as_ref()
                .and_then(|id| state.labels.iter().find(|l| &l.id == id))
                .map(|l| l.text.as_str())
                .unwrap_or(tr(lang, "Mọi phân loại"));
            egui::ComboBox::from_id_salt("activity_label")
                .selected_text(name)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut manager.label, None, tr(lang, "Mọi phân loại"));
                    for label in &state.labels {
                        ui.selectable_value(
                            &mut manager.label,
                            Some(label.id.clone()),
                            &label.text,
                        );
                    }
                });
        });
    });
    let manager = &mut state.contact_activity;
    if previous
        != (
            manager.groups,
            manager.filter,
            manager.sort,
            manager.query.clone(),
            manager.label.clone(),
        )
    {
        manager.confirming = false;
        if previous.0 != manager.groups {
            manager.selected.clear();
        }
    }
}

fn row_label(ui: &mut egui::Ui, rect: Rect, label: Label) -> egui::Response {
    // `place` centers the widget within the rect, even for left-aligned text.
    // An independent child keeps text anchored to the row's leading edge
    // without extending the parent layout or the virtual row height.
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.add(label.truncate())
}

fn draw_row(
    ui: &mut egui::Ui,
    row: &ActivityRow,
    state: &mut AppState,
    runtime: &RuntimeHandle,
    pal: &ZaloPalette,
    lang: &str,
    height: f32,
) -> bool {
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), height),
        egui::Sense::hover(),
    );
    let button_w = 86.0 * theme::current_font_scale();
    let check_w = theme::scaled_size(24.0);
    let text_left = rect.left() + check_w + 8.0;
    let text_right = (rect.right() - button_w - 8.0).max(text_left);
    let enabled = !state.contact_activity.busy();
    let mut selected = state.contact_activity.selected.contains(&row.thread);
    let check_rect = Rect::from_center_size(
        pos2(rect.left() + check_w / 2.0, rect.center().y),
        Vec2::splat(check_w),
    );
    let response = ui
        .add_enabled_ui(enabled, |ui| {
            ui.place(check_rect, egui::Checkbox::without_text(&mut selected))
        })
        .inner;
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, selected, &row.name)
    });
    if response.changed() {
        state.contact_activity.confirming = false;
        if selected {
            state.contact_activity.selected.insert(row.thread.clone());
        } else {
            state.contact_activity.selected.remove(&row.thread);
        }
    }
    let line_h = theme::scaled_size(22.0);
    let title = Rect::from_min_max(
        pos2(text_left, rect.top() + 4.0),
        pos2(text_right, rect.top() + 4.0 + line_h),
    );
    row_label(
        ui,
        title,
        Label::new(theme::semibold(&row.name, 14.0, pal.text_primary))
            .truncate()
            .halign(egui::Align::Min),
    )
    .on_hover_text(&row.name);
    let date = chrono::DateTime::from_timestamp_millis(row.stats.last_message_ts)
        .filter(|_| row.stats.total > 0)
        .map(|t| t.with_timezone(&Local).format("%d/%m/%Y").to_string())
        .unwrap_or_else(|| tr(lang, "Chưa có tin trên máy").into());
    let summary = format!(
        "{} {} · {} {} · {} {} · {}",
        row.stats.total,
        tr(lang, "tin"),
        row.stats.outgoing,
        tr(lang, "đã gửi"),
        row.stats.incoming,
        tr(lang, "đã nhận"),
        date
    );
    row_label(
        ui,
        title.translate(vec2(0.0, line_h)),
        Label::new(
            RichText::new(&summary)
                .size(theme::scaled_size(12.0))
                .color(pal.text_secondary),
        )
        .truncate()
        .halign(egui::Align::Min),
    )
    .on_hover_text(summary);
    let button = Rect::from_center_size(
        pos2(rect.right() - button_w / 2.0, rect.center().y),
        vec2(button_w, theme::scaled_size(30.0)),
    );
    if ui
        .place(
            button,
            Button::new(tr(lang, "Mở chat")).wrap_mode(egui::TextWrapMode::Extend),
        )
        .clicked()
    {
        contacts_view::open_thread(state, runtime, row.thread.clone(), false);
        return true;
    }
    ui.painter().hline(
        rect.x_range(),
        rect.bottom() - 1.0,
        egui::Stroke::new(1.0, pal.border),
    );
    false
}

pub(super) fn draw(
    ui: &mut egui::Ui,
    state: &mut AppState,
    runtime: &RuntimeHandle,
    pal: &ZaloPalette,
) -> bool {
    let lang = state.settings.ui_language.clone();
    if !state.contact_activity.loaded
        && !state.contact_activity.loading
        && state.contact_activity.error.is_none()
    {
        refresh(state, runtime);
    }
    let mut keep_open = true;
    let response = show_themed_modal(
        ui.ctx(),
        egui::Id::unique("contact_activity_manager"),
        pal,
        |ui| {
            let (width, _) = modal_bounds(ui.ctx(), 720.0);
            let height = (ui.ctx().content_rect().height() - 180.0).max(220.0);
            ui.set_width(width);
            if draw_modal_header(ui, pal, &lang, tr(&lang, "Quản lý tương tác")) {
                keep_open = false;
            }
            let reserve = if state.contact_activity.confirming {
                130.0 * theme::current_font_scale()
            } else {
                58.0 * theme::current_font_scale()
            };
            ScrollArea::vertical().id_salt("activity_manager_body").max_height((height-reserve).max(100.0))
            .auto_shrink([false,true]).show(ui,|ui| {
                ui.set_width(width-12.0);
                ui.add(Label::new(RichText::new(tr(&lang,"Chỉ tính lịch sử đã lưu trên máy. Chưa đồng bộ đủ không có nghĩa là chưa từng trò chuyện."))
                    .color(pal.text_secondary).size(theme::scaled_size(12.0))).wrap());
                ui.add_space(8.0);
                draw_filters(ui,state,runtime,&lang);
                ui.add_space(8.0);
                if state.contact_activity.loading {
                    ui.horizontal(|ui|{ui.spinner();ui.label(tr(&lang,"Đang đọc lịch sử trên máy..."));});
                } else if let Some(error)=state.contact_activity.error.clone() {
                    ui.colored_label(pal.danger_red,tr(&lang,"Không đọc được thống kê tương tác"));
                    ui.add(Label::new(error).wrap());
                    if ui.button(tr(&lang,"Thử lại")).clicked(){refresh(state,runtime);}
                } else {
                    let rows=contact_activity::rows(state,Utc::now().timestamp_millis());
                    let visible:HashSet<_>=rows.iter().map(|r|r.thread.clone()).collect();
                    if !state.contact_activity.busy(){state.contact_activity.selected.retain(|key|visible.contains(key));}
                    ui.add_enabled_ui(!state.contact_activity.busy(),|ui| ui.horizontal_wrapped(|ui| {
                        if ui.button(tr(&lang,"Chọn các mục đang hiện")).clicked(){state.contact_activity.selected=visible;state.contact_activity.confirming=false;}
                        if ui.button(tr(&lang,"Bỏ chọn")).clicked(){state.contact_activity.selected.clear();state.contact_activity.confirming=false;}
                    }));
                    ui.label(format!("{} {}",rows.len(),tr(&lang,"kết quả")));
                    if rows.is_empty(){ui.label(tr(&lang,"Không có kết quả phù hợp"));}
                    let row_h=56.0 * theme::current_font_scale();
                    ScrollArea::vertical().id_salt("activity_rows").max_height(168.0 * theme::current_font_scale())
                        .auto_shrink([false,true]).show_rows(ui,row_h,rows.len(),|ui,range| {
                            for row in &rows[range] {
                                ui.push_id((&row.thread.thread_id,row.thread.db_type()),|ui| {
                                    if draw_row(ui,row,state,runtime,pal,&lang,row_h){keep_open=false;}
                                });
                            }
                        });
                }
            });
            ui.add_space(8.0);
            ui.separator();
            let busy = state.contact_activity.busy();
            if busy {
                ui.label(tr(&lang, "Đang xử lý từng mục..."));
                if ui.button(tr(&lang, "Dừng các mục còn lại")).clicked() {
                    state.contact_activity.stop_batch();
                }
            } else if state.contact_activity.confirming {
                let names: Vec<_> = contact_activity::rows(state, Utc::now().timestamp_millis())
                    .into_iter()
                    .filter(|r| state.contact_activity.selected.contains(&r.thread))
                    .map(|r| r.name)
                    .collect();
                ui.colored_label(
                    pal.danger_red,
                    tr(
                        &lang,
                        if state.contact_activity.groups {
                            "Xác nhận rời các nhóm đã chọn?"
                        } else {
                            "Xác nhận xóa bạn bè đã chọn?"
                        },
                    ),
                );
                ScrollArea::vertical()
                    .id_salt("activity_confirmation_names")
                    .max_height(theme::scaled_size(48.0))
                    .show(ui, |ui| {
                        for name in names {
                            ui.add(Label::new(name).truncate());
                        }
                    });
                ui.horizontal_wrapped(|ui| {
                    if ui.button(tr(&lang, "Hủy")).clicked() {
                        state.contact_activity.confirming = false;
                    }
                    if ui
                        .add_enabled(
                            !state.contact_activity.selected.is_empty(),
                            Button::new(tr(&lang, "Xác nhận thực hiện")),
                        )
                        .clicked()
                    {
                        let manager = &mut state.contact_activity;
                        manager.request_id = manager.request_id.wrapping_add(1);
                        let mut keys: Vec<_> = manager.selected.iter().cloned().collect();
                        keys.sort_by(|a, b| a.thread_id.cmp(&b.thread_id));
                        manager.batch = Some(crate::contact_activity::ActivityBatch {
                            pending: keys.into(),
                            ..Default::default()
                        });
                        manager.confirming = false;
                        if let Some(command) = manager.next_action() {
                            runtime.send(command);
                        }
                    }
                });
            } else if ui
                .add_enabled(
                    !state.contact_activity.selected.is_empty(),
                    Button::new(tr(
                        &lang,
                        if state.contact_activity.groups {
                            "Rời nhóm đã chọn..."
                        } else {
                            "Xóa bạn đã chọn..."
                        },
                    )),
                )
                .clicked()
            {
                state.contact_activity.confirming = true;
            }
            if let Some(batch) = &state.contact_activity.batch {
                ui.label(format!(
                    "{} {} · {} {}",
                    batch.completed,
                    tr(&lang, "thành công"),
                    batch.failures.len(),
                    tr(&lang, "thất bại")
                ));
                if !batch.failures.is_empty() {
                    ui.collapsing(tr(&lang, "Chi tiết lỗi"), |ui| {
                        ScrollArea::vertical().max_height(60.0).show(ui, |ui| {
                            for error in &batch.failures {
                                ui.add(Label::new(error).wrap());
                            }
                        });
                    });
                }
            }
            if ui.button(tr(&lang, "Đóng")).clicked() {
                keep_open = false;
            }
        },
    );
    if !keep_open || response.should_close() {
        state.contact_activity.stop_batch();
        return false;
    }
    true
}
