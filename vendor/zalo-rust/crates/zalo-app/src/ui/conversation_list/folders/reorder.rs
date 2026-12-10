use super::*;

#[derive(Clone)]
struct FolderDrag {
    account: String,
    source: String,
}

/// Return a complete, valid order only when the drop actually changes it.
pub(super) fn move_labels(
    labels: &[ConversationLabel],
    source: &str,
    target: &str,
    before: bool,
) -> Option<(Vec<ConversationLabel>, Vec<(i64, i32)>)> {
    let source_idx = labels.iter().position(|label| label.id == source)?;
    let target_idx = labels.iter().position(|label| label.id == target)?;
    let slot = target_idx + usize::from(!before);
    let destination = slot - usize::from(source_idx < slot);
    if destination == source_idx || source == target {
        return None;
    }
    let mut reordered = labels.to_vec();
    let moved = reordered.remove(source_idx);
    reordered.insert(destination, moved);
    let mut seen = std::collections::HashSet::new();
    let mut order = Vec::with_capacity(reordered.len());
    for (index, label) in reordered.iter_mut().enumerate() {
        let id = label.id.parse::<i64>().ok()?;
        if !seen.insert(id) {
            return None;
        }
        label.offset = i32::try_from(index).ok()?;
        order.push((id, label.offset));
    }
    Some((reordered, order))
}

pub(super) fn handle_drag(
    ui: &egui::Ui,
    response: &egui::Response,
    label: &ConversationLabel,
    account: &str,
    pal: &ZaloPalette,
) -> Option<(String, String, bool)> {
    if ui.input(|input| !input.raw.hovered_files.is_empty()) {
        return None;
    }
    if response.drag_started_by(egui::PointerButton::Primary) {
        egui::DragAndDrop::set_payload(
            ui.ctx(),
            FolderDrag {
                account: account.to_owned(),
                source: label.id.clone(),
            },
        );
    }
    if response.dragged_by(egui::PointerButton::Primary) {
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        ui.painter().rect_stroke(
            response.rect.shrink(1.0),
            6,
            Stroke::new(1.0, pal.accent_blue),
            StrokeKind::Inside,
        );
    }
    let before = ui.input(|input| {
        input
            .pointer
            .latest_pos()
            .is_some_and(|point| point.y < response.rect.center().y)
    });
    if let Some(payload) = response.dnd_hover_payload::<FolderDrag>() {
        if payload.account == account && payload.source != label.id {
            let y = if before {
                response.rect.top() + 1.0
            } else {
                response.rect.bottom() - 1.0
            };
            ui.painter().hline(
                response.rect.x_range().shrink(6.0),
                y,
                Stroke::new(2.0, pal.accent_blue),
            );
        }
    }
    if !ui.input(|input| input.pointer.button_released(egui::PointerButton::Primary)) {
        return None;
    }
    let payload = response.dnd_release_payload::<FolderDrag>()?;
    (payload.account == account && payload.source != label.id)
        .then(|| (payload.source.clone(), label.id.clone(), before))
}

pub(super) fn edge_scroll(ui: &egui::Ui, account: &str) {
    let Some(payload) = egui::DragAndDrop::payload::<FolderDrag>(ui.ctx()) else {
        return;
    };
    if payload.account != account {
        return;
    }
    let viewport = ui.clip_rect();
    let delta = ui
        .input(|input| {
            let point = input.pointer.latest_pos()?;
            if !input.pointer.primary_down() || !viewport.contains(point) {
                return None;
            }
            let edge = 28.0_f32.min(viewport.height() / 3.0);
            let direction = if point.y < viewport.top() + edge {
                1.0 - (point.y - viewport.top()) / edge
            } else if point.y > viewport.bottom() - edge {
                -1.0 + (viewport.bottom() - point.y) / edge
            } else {
                0.0
            };
            Some(direction * 420.0 * input.stable_dt.min(0.05))
        })
        .unwrap_or(0.0);
    if delta.abs() > 0.0 {
        ui.scroll_with_delta(Vec2::new(0.0, delta));
        ui.ctx().request_repaint();
    }
}
