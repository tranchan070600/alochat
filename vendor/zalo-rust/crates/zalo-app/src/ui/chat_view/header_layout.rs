use super::*;

// Share permission checks, commands and popup handlers between the full header
// and its narrow-window action menu.
#[allow(clippy::too_many_arguments)]
pub(super) fn action_button(
    as_menu: bool,
    ui: &mut egui::Ui,
    size: Vec2,
    icon_size: f32,
    kind: IconKind,
    color: Color32,
    normal: Color32,
    hover: Color32,
    active_bg: Color32,
    active: bool,
    radius: f32,
    label: &str,
) -> egui::Response {
    if as_menu {
        let mut button = crate::ui::action_menu::item_button(kind, label, color).selected(active);
        if matches!(kind, IconKind::Translate | IconKind::Timer) {
            button = button.right_text(egui::containers::menu::SubMenuButton::arrow_atom(Some(
                color,
            )));
        }
        ui.add(button)
    } else {
        icons::icon_button(
            ui, size, icon_size, kind, color, normal, hover, active_bg, active, radius, label,
        )
    }
}

pub(super) fn toggle_search(state: &mut AppState, thread: &ThreadKey, popout: bool) {
    let open = if popout {
        if state.popout_search_open.remove(thread) {
            false
        } else {
            state.popout_search_open.insert(thread.clone());
            true
        }
    } else {
        state.in_chat_search_open = !state.in_chat_search_open;
        state.in_chat_search_open
    };
    if !open {
        state.in_chat_search_query.clear();
        state.in_chat_search_results.clear();
        state.in_chat_search_loading = false;
        state.in_chat_search_sender_filter = None;
    }
}

pub(super) fn submenu(
    ui: &mut egui::Ui,
    response: &egui::Response,
    as_menu: bool,
    contents: impl FnOnce(&mut egui::Ui),
) {
    if as_menu {
        egui::containers::menu::SubMenu::new().show(ui, response, contents);
    } else {
        egui::Popup::menu(response).show(contents);
    }
}
