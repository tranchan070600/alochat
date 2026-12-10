//! Opaque classification colors, shared by the create and edit form.
use egui::{DragValue, RichText, TextEdit, Ui};

use crate::{
    i18n::tr,
    theme::{self, ZaloPalette},
};

#[derive(Clone)]
pub(super) struct ColorDraft {
    hex: String,
    rgb: [u8; 3],
}

fn parse_hex(raw: &str) -> Option<[u8; 3]> {
    let digits = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some([
        u8::from_str_radix(&digits[0..2], 16).ok()?,
        u8::from_str_radix(&digits[2..4], 16).ok()?,
        u8::from_str_radix(&digits[4..6], 16).ok()?,
    ])
}

fn hex(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}

impl ColorDraft {
    pub(super) fn new(value: &str) -> Self {
        Self {
            hex: value.into(),
            rgb: parse_hex(value).unwrap_or([0, 104, 255]),
        }
    }

    pub(super) fn set_hex(&mut self, value: &str) {
        self.hex = value.into();
        self.refresh_rgb();
    }

    fn refresh_rgb(&mut self) {
        if let Some(rgb) = parse_hex(&self.hex) {
            self.rgb = rgb;
        }
    }

    fn set_rgb(&mut self, rgb: [u8; 3]) {
        self.rgb = rgb;
        self.hex = hex(rgb);
    }

    pub(super) fn normalized(&self) -> Option<String> {
        parse_hex(&self.hex).map(hex)
    }

    pub(super) fn draw(&mut self, ui: &mut Ui, lang: &str, pal: &ZaloPalette) {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr(lang, "Tùy chọn:"));
            let mut picked = self.rgb;
            let picker = egui::color_picker::color_edit_button_srgb(ui, &mut picked);
            let picker_label = tr(lang, "Chọn màu tùy ý");
            picker
                .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, picker_label));
            let picker = picker.on_hover_text(picker_label);
            if picker.changed() {
                self.set_rgb(picked);
            }
            ui.label("HEX");
            let hex_width = 110.0 * theme::current_font_scale();
            let input = ui.add_sized(
                egui::vec2(hex_width, ui.spacing().interact_size.y),
                TextEdit::singleline(&mut self.hex)
                    .id_salt("label_color_hex")
                    .desired_width(hex_width)
                    .min_size(egui::vec2(hex_width, 0.0))
                    .hint_text("#RRGGBB"),
            );
            input.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "HEX"));
            if input.changed() {
                self.refresh_rgb();
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("RGB");
            let mut rgb = self.rgb;
            let mut changed = false;
            for (index, name) in ["R", "G", "B"].iter().enumerate() {
                ui.label(*name);
                let response = ui.add(DragValue::new(&mut rgb[index]).range(0..=255).speed(1.0));
                response
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, *name));
                changed |= response.changed();
            }
            if changed {
                self.set_rgb(rgb);
            }
        });
        if self.normalized().is_none() {
            ui.label(
                RichText::new(tr(lang, "Mã HEX cần 6 ký tự 0–9, A–F, ví dụ #12ABEF."))
                    .size(theme::scaled_size(12.0))
                    .color(pal.danger_red),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_validation_normalization_and_incomplete_edit_preserve_preview() {
        for value in ["#12abef", "12ABEF", "  #12AbEf  "] {
            let draft = ColorDraft::new(value);
            assert_eq!(draft.normalized().as_deref(), Some("#12ABEF"));
            assert_eq!(draft.rgb, [18, 171, 239]);
        }
        let mut draft = ColorDraft::new("#12ABEF");
        for invalid in ["", "#", "#123", "#12345Z", "#12345678", "日本語", "#GGGGGG"] {
            draft.set_hex(invalid);
            assert!(draft.normalized().is_none());
            assert_eq!(draft.rgb, [18, 171, 239]);
        }
        draft.set_rgb([0, 255, 0]);
        assert_eq!(draft.normalized().as_deref(), Some("#00FF00"));
        assert_eq!(
            ColorDraft::new("#000000").normalized().as_deref(),
            Some("#000000")
        );
    }
}
