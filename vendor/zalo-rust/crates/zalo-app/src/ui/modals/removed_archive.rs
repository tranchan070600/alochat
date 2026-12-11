use super::*;

fn load(state: &mut AppState, runtime: &RuntimeHandle, more: bool) {
    let archive = &mut state.removed_archive;
    archive.request_id = archive.request_id.wrapping_add(1);
    archive.loading = true;
    archive.error = None;
    let before = if more {
        archive.messages.last().map(|m| (m.ts, m.id))
    } else {
        None
    };
    runtime.send(UiCommand::LoadRemovedArchive {
        request_id: archive.request_id,
        before,
    });
}

pub(super) fn draw(
    ui: &mut egui::Ui,
    state: &mut AppState,
    runtime: &RuntimeHandle,
    pal: &ZaloPalette,
) -> bool {
    let lang = state.settings.ui_language.clone();
    if !state.removed_archive.loaded
        && !state.removed_archive.loading
        && !state.removed_archive.erasing
        && state.removed_archive.error.is_none()
    {
        load(state, runtime, false);
    }
    let mut keep = true;
    let response = show_themed_modal(ui.ctx(), egui::Id::unique("removed_archive"), pal, |ui| {
        let (w, h) = modal_bounds(ui.ctx(), 680.0);
        ui.set_width(w);
        if draw_modal_header(ui, pal, &lang, tr(&lang, "Tin đã thu hồi / đã xóa")) {
            keep = false;
        }
        ScrollArea::vertical().id_salt("removed_archive_body").max_height(h).show(ui,|ui| {
            ui.add(Label::new(tr(&lang,"Chỉ hiển thị nội dung còn lưu trên máy; không khôi phục được tin chưa từng nhận hoặc đã xóa hẳn.")).wrap());
            ui.add_space(8.0);
            ui.add(TextEdit::singleline(&mut state.removed_archive.query).hint_text(tr(&lang,"Tìm trong các tin đã tải")).desired_width(f32::INFINITY));
            ui.horizontal_wrapped(|ui| {
                for (kind,title) in [(0,"Tất cả"),(1,"Đã thu hồi"),(2,"Đã xóa cục bộ")] {
                    ui.selectable_value(&mut state.removed_archive.kind,kind,tr(&lang,title));
                }
                if ui.add_enabled(!state.removed_archive.loading && !state.removed_archive.erasing,Button::new(tr(&lang,"Làm mới"))).clicked(){load(state,runtime,false);}
            });
            ui.collapsing(tr(&lang,"Dọn nội dung trong kho"),|ui| {
                ui.add(Label::new(tr(&lang,"Chỉ xóa bản nội dung đã thu hồi/xóa cục bộ trong kho trên máy này. Hội thoại ẩn và tệp đã tải không bị ảnh hưởng.")).wrap());
                let archive=&mut state.removed_archive;
                if archive.erase_days==0 {archive.erase_days=30;}
                ui.add_enabled_ui(!archive.erasing && !archive.loading && !archive.confirming_erase,|ui| {
                    egui::ComboBox::from_id_salt("archive_erase_age")
                        .selected_text(format!("{} {}",tr(&lang,"Cũ hơn"),archive.erase_days))
                        .show_ui(ui,|ui|for days in [30,90,365] {
                            ui.selectable_value(&mut archive.erase_days,days,format!("{days} {}",tr(&lang,"ngày")));
                        });
                    if ui.button(tr(&lang,"Xóa nội dung cũ...")).clicked(){archive.confirming_erase=true;}
                });
                if archive.confirming_erase {
                    ui.colored_label(pal.danger_red,tr(&lang,"Nội dung trong kho đã xóa sẽ không xem lại được. Tiếp tục?"));
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(tr(&lang,"Hủy")).clicked(){archive.confirming_erase=false;}
                        if ui.button(tr(&lang,"Xác nhận xóa nội dung")).clicked(){
                            archive.confirming_erase=false;archive.erasing=true;archive.error=None;archive.notice=None;
                            archive.request_id=archive.request_id.wrapping_add(1);
                            runtime.send(UiCommand::EraseRemovedArchive {request_id:archive.request_id,
                                cutoff_ms:Utc::now().timestamp_millis().saturating_sub(i64::from(archive.erase_days)*86_400_000)});
                        }
                    });
                }
                if archive.erasing {ui.horizontal(|ui|{ui.spinner();ui.label(tr(&lang,"Đang xóa nội dung trong kho..."));});}
            });
            if let Some(notice)=&state.removed_archive.notice {ui.add(Label::new(notice).wrap());}
            let query=fold_vietnamese(state.removed_archive.query.trim());
            let rows:Vec<_>=state.removed_archive.messages.iter().filter(|m| {
                !state.conversations.iter().any(|c|c.is_hidden&&c.thread_id==m.thread_id&&c.thread_type==m.thread_type)
                    && (m.ttl<=0 || m.ts.saturating_add(m.ttl.saturating_mul(1000))>Utc::now().timestamp_millis())
                    && (state.removed_archive.kind==0 || state.removed_archive.kind==1&&m.is_recalled || state.removed_archive.kind==2&&m.is_deleted)
                    && fold_vietnamese(&m.content_text).contains(&query)
            }).cloned().collect();
            if rows.is_empty()&&!state.removed_archive.loading {ui.label(tr(&lang,"Không có kết quả phù hợp"));}
            for message in rows {
                ui.push_id(message.id,|ui|{
                    ui.add_space(8.0);
                    let name=state.user_display_label(&message.uid_from,&message.sender_name);
                    ui.label(theme::semibold(name,13.0,pal.text_primary));
                    let date=chrono::DateTime::from_timestamp_millis(message.ts).map(|t|t.with_timezone(&Local).format("%d/%m/%Y %H:%M").to_string()).unwrap_or_default();
                    ui.label(RichText::new(format!("{date} · {}",tr(&lang,if message.is_recalled {"Đã thu hồi"}else{"Đã xóa cục bộ"}))).color(pal.text_secondary));
                    ui.add(Label::new(if message.content_text.trim().is_empty() {tr(&lang,"Tin đa phương tiện hoặc không còn nội dung văn bản")}else{&message.content_text}).wrap());
                    ui.separator();
                });
            }
            if state.removed_archive.loading {ui.spinner();}
            if let Some(error)=state.removed_archive.error.clone() {
                ui.colored_label(pal.danger_red,error);
                if !state.removed_archive.erasing && ui.button(tr(&lang,"Thử lại")).clicked(){load(state,runtime,false);}
            }else if state.removed_archive.has_more&&!state.removed_archive.loading&&!state.removed_archive.erasing&&ui.button(tr(&lang,"Tải thêm")).clicked(){load(state,runtime,true);}
        });
        ui.add_space(8.0);
        if ui.button(tr(&lang, "Đóng")).clicked() {
            keep = false;
        }
    });
    keep && !response.should_close()
}
