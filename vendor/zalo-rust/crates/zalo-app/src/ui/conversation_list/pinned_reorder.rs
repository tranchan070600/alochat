use super::*;

#[derive(Clone)]
struct PinnedConversationDrag(ThreadKey);

pub(super) fn handle_drag(
    ui: &egui::Ui,
    response: &egui::Response,
    conv: &DbConversation,
    runtime: &RuntimeHandle,
    pal: &ZaloPalette,
) {
    if !conv.is_pinned || ui.input(|i| !i.raw.hovered_files.is_empty()) {
        return;
    }
    let key = ThreadKey::from_db(&conv.thread_id, conv.thread_type);
    response.dnd_set_drag_payload(PinnedConversationDrag(key.clone()));
    if response.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    }
    let before = ui.input(|i| {
        i.pointer
            .latest_pos()
            .is_some_and(|p| p.y < response.rect.center().y)
    });
    if let Some(payload) = response.dnd_hover_payload::<PinnedConversationDrag>() {
        if payload.0 != key {
            let y = if before {
                response.rect.top() + 1.0
            } else {
                response.rect.bottom() - 1.0
            };
            ui.painter().hline(
                response.rect.left() + 8.0..=response.rect.right() - 8.0,
                y,
                Stroke::new(2.0, pal.accent_blue),
            );
            ui.painter().circle_filled(
                Pos2::new(response.rect.left() + 8.0, y),
                3.0,
                pal.accent_blue,
            );
        }
    }
    if let Some(payload) = response.dnd_release_payload::<PinnedConversationDrag>() {
        if payload.0 != key {
            runtime.send(UiCommand::MovePinnedConversation {
                source: payload.0.clone(),
                target: key,
                before,
            });
            ui.ctx().request_repaint();
        }
    }
}
