use super::icons::{self, IconKind};
use crate::theme::{self, ZaloPalette};
use egui::{Color32, CursorIcon, RichText, Vec2, containers::menu::SubMenuButton};

const MENU_WIDTH: f32 = 284.0;
const ROW_HEIGHT: f32 = 32.0;

pub(super) fn configure(ui: &mut egui::Ui) {
    let width = MENU_WIDTH.min((ui.ctx().content_rect().width() - 24.0).max(180.0));
    ui.set_width(width);
    ui.spacing_mut().item_spacing = Vec2::new(8.0, 2.0);
    ui.spacing_mut().button_padding = Vec2::new(10.0, 6.0);
    ui.spacing_mut().interact_size.y = ROW_HEIGHT;
}

pub(super) fn item_button(icon: IconKind, label: &str, color: Color32) -> egui::Button<'static> {
    let icon = egui::Atom::paint(Vec2::splat(20.0), move |ui, args| {
        let color = if ui.is_enabled() {
            color
        } else {
            color.gamma_multiply(0.45)
        };
        icons::paint_icon(ui.painter(), args.rect.center(), 19.0, icon, color);
    });
    egui::Button::new((
        icon,
        RichText::new(label)
            .size(theme::scaled_size(13.5))
            .color(color),
    ))
    .gap(12.0)
    .min_size(Vec2::new(0.0, ROW_HEIGHT))
    .corner_radius(5)
    .wrap()
}

pub(super) fn colored_action(
    ui: &mut egui::Ui,
    icon: IconKind,
    label: &str,
    color: Color32,
) -> egui::Response {
    ui.add(item_button(icon, label, color))
        .on_hover_cursor(CursorIcon::PointingHand)
}

pub(super) fn action(
    ui: &mut egui::Ui,
    pal: &ZaloPalette,
    icon: IconKind,
    label: &str,
) -> egui::Response {
    colored_action(ui, icon, label, pal.text_primary)
}

pub(super) fn submenu(
    ui: &mut egui::Ui,
    pal: &ZaloPalette,
    icon: IconKind,
    label: &str,
    contents: impl FnOnce(&mut egui::Ui),
) {
    SubMenuButton::from_button(
        item_button(icon, label, pal.text_primary)
            .right_text(SubMenuButton::arrow_atom(Some(pal.text_secondary))),
    )
    .ui(ui, |ui| {
        configure(ui);
        contents(ui);
    });
}
