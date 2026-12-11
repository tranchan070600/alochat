use crate::i18n::tr;
use crate::runtime::RuntimeHandle;
use crate::state::{AppState, UiCommand};
use crate::theme;
use crate::ui::icons::{self, IconKind};

fn pending_id(state: &AppState) -> egui::Id {
    egui::Id::new(("compact_navigation_next", &state.self_uid))
}

pub(crate) fn apply_pending(ctx: &egui::Context, state: &mut AppState, runtime: &RuntimeHandle) {
    // Apply before laying out either rail, never halfway through a rendered frame.
    if let Some(compact) = ctx.data_mut(|d| d.remove_temp::<bool>(pending_id(state))) {
        state.settings.compact_navigation = compact;
        runtime.send(UiCommand::UpdateSettings(state.settings.clone()));
    }
}

pub(crate) fn toggle(ui: &mut egui::Ui, state: &AppState, compact: bool) {
    let pal = theme::resolve_palette(
        state.theme,
        state.settings.accent_preset,
        state.settings.high_contrast_override,
    );
    let label = tr(
        &state.settings.ui_language,
        if compact {
            "Mở rộng thanh bên"
        } else {
            "Thu gọn thanh bên"
        },
    );
    ui.horizontal(|ui| ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let response = icons::icon_button(
            ui,
            egui::vec2(28.0, 26.0),
            17.0,
            if compact {
                IconKind::ChevronRight
            } else {
                IconKind::ChevronLeft
            },
            pal.text_secondary,
            egui::Color32::TRANSPARENT,
            pal.hover_bg,
            pal.selected_bg,
            false,
            5.0,
            label,
        );
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
        if response.clicked() {
            ui.ctx()
                .data_mut(|d| d.insert_temp(pending_id(state), !compact));
            ui.ctx().request_repaint();
        }
    }));
}

#[cfg(test)]
mod tests {
    use crate::state::AppSettings;

    #[test]
    fn compact_navigation_defaults_to_expanded_and_roundtrips() {
        let old: AppSettings = serde_json::from_str("{}").unwrap();
        assert!(!old.compact_navigation);
        let compact = AppSettings {
            compact_navigation: true,
            ..old
        };
        let restored: AppSettings =
            serde_json::from_str(&serde_json::to_string(&compact).unwrap()).unwrap();
        assert!(restored.compact_navigation);
    }
}
