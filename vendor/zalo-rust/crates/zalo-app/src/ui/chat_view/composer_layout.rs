//! Bottom-anchored composer sizing from the actual rendered controls.
use egui::{Id, Ui};

const PANEL_MARGIN_Y: f32 = 20.0;
const EDITOR_MIN: f32 = 56.0;

#[derive(Clone, Copy)]
struct Measured {
    required: f32,
    editor: f32,
    toolbar: f32,
}

pub(super) struct Sizing {
    key: Id,
    previous: Measured,
    pub min: f32,
    pub max: f32,
}

impl Sizing {
    pub fn new(ui: &Ui, panel: Id, thread: &str) -> Self {
        let key = Id::unique((
            "composer_measured_size",
            ui.ctx().viewport_id(),
            panel,
            thread,
        ));
        let max = ui.available_height().min(280.0).max(1.0);
        let previous = ui
            .ctx()
            .data(|d| d.get_temp::<Measured>(key))
            .unwrap_or(Measured {
                required: 112.0,
                editor: EDITOR_MIN,
                toolbar: 40.0,
            });
        Self {
            key,
            previous,
            min: previous.required.clamp(1.0, max),
            max,
        }
    }

    pub fn extras_budget(&self) -> f32 {
        // Reserve a usable editor and the toolbar before scrolling optional
        // reply/attachment/suggestion strips in a short window.
        (self.max
            - PANEL_MARGIN_Y
            - self.previous.toolbar
            - self.previous.editor.clamp(EDITOR_MIN, 120.0))
        .max(1.0)
    }

    pub fn record(&self, ui: &Ui, overhead: f32, editor: f32, toolbar: f32) {
        let measured = Measured {
            required: (PANEL_MARGIN_Y
                + overhead
                + editor.max(42.0).min(240.0)
                + ui.spacing().item_spacing.y)
                .min(self.max)
                .ceil(),
            editor,
            toolbar,
        };
        ui.ctx().data_mut(|d| d.insert_temp(self.key, measured));
        if (self.previous.required - measured.required).abs() > 0.5
            || (self.previous.toolbar - toolbar).abs() > 0.5
        {
            // Schedule another frame rather than replaying clicks/typing in a
            // discarded pass, which could dispatch a composer action twice.
            ui.ctx().request_repaint();
        }
    }
}
