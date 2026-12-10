use super::*;

const PRESETS: [&str; 8] = [
    "#0068FF", "#10B981", "#F59E0B", "#EF4444", "#8B5CF6", "#EC4899", "#06B6D4", "#64748B",
];

fn manager() -> Harness {
    let mut h = Harness::new(2);
    h.show_modals = true;
    h.preview = Some(preview::Capture::default());
    open(&mut h);
    h
}

fn open(h: &mut Harness) {
    h.state.modal = ModalKind::LabelManager {
        editing_id: None,
        name_input: "Khách hàng".into(),
        emoji_input: String::new(),
        color_idx: 0,
    };
    h.settle();
}

fn widget(h: &Harness, label: &str) -> Rect {
    h.widgets
        .iter()
        .find(|(s, _)| s == label)
        .unwrap_or_else(|| panic!("missing {label}: {:?}", h.widgets))
        .1
}

fn replace(h: &mut Harness, label: &str, text: &str) {
    h.click(widget(h, label).center());
    h.frame(vec![Event::Key {
        key: egui::Key::A,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers {
            ctrl: true,
            command: true,
            ..Modifiers::NONE
        },
    }]);
    h.frame(vec![Event::Text(text.into())]);
    h.settle();
}

fn added_color(h: &mut Harness) -> String {
    h.clear_commands();
    h.click(widget(h, "Thêm thẻ").center());
    let commands: Vec<_> = std::iter::from_fn(|| h._commands.try_recv().ok()).collect();
    let colors: Vec<_> = commands
        .iter()
        .filter_map(|cmd| match cmd {
            UiCommand::AddConversationLabelV2 { color, .. } => Some(color.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(colors.len(), 1, "one save action: {commands:?}");
    colors[0].clone()
}

#[test]
fn label_color_keeps_all_eight_presets_and_creates_custom_hex() {
    let mut h = manager();
    assert!(
        widget(&h, "HEX").width() >= 110.0,
        "{:?}",
        widget(&h, "HEX")
    );
    let positions: Vec<_> = PRESETS
        .iter()
        .map(|hex| widget(&h, &format!("Màu có sẵn {hex}")))
        .collect();
    assert!(positions.windows(2).all(|r| r[0].right() <= r[1].left()));
    h.preview
        .as_ref()
        .unwrap()
        .save("label-colors-presets-dark", h.screen_size);
    for hex in PRESETS {
        if let ModalKind::LabelManager { name_input, .. } = &mut h.state.modal {
            *name_input = "Khách hàng".into();
        }
        h.settle();
        h.click(widget(&h, &format!("Màu có sẵn {hex}")).center());
        assert_eq!(added_color(&mut h), hex);
    }
    if let ModalKind::LabelManager { name_input, .. } = &mut h.state.modal {
        *name_input = "Màu riêng".into();
    }
    h.settle();
    replace(&mut h, "HEX", "12abef");
    assert_eq!(added_color(&mut h), "#12ABEF");
}

#[test]
fn label_color_invalid_hex_blocks_save_and_edit_cancel_close_reset() {
    let mut h = manager();
    replace(&mut h, "HEX", "#12XY");
    h.clear_commands();
    h.click(widget(&h, "Thêm thẻ").center());
    assert!(h._commands.try_recv().is_err());
    assert!(h.text.iter().any(|(s, _)| s.contains("Mã HEX cần 6")));
    h.preview
        .as_ref()
        .unwrap()
        .save("label-colors-invalid", h.screen_size);
    h.click(widget(&h, "Đóng").center());
    open(&mut h);
    assert_eq!(added_color(&mut h), PRESETS[0]);
    h.state.labels.push(ConversationLabel {
        id: "123".into(),
        text: "Màu đã lưu".into(),
        color: "#1379aB".into(),
        ..Default::default()
    });
    h.settle();
    h.click(h.menu_label("Sửa").center());
    h.settle();
    h.clear_commands();
    h.click(widget(&h, "Cập nhật").center());
    assert!(
        matches!(h._commands.try_recv().unwrap(), UiCommand::UpdateConversationLabelV2 { color, .. } if color == "#1379AB")
    );
    h.settle();
    h.click(h.menu_label("Sửa").center());
    h.settle();
    replace(&mut h, "HEX", "#FEDCBA");
    h.click(h.menu_label("Hủy sửa").center());
    h.settle();
    if let ModalKind::LabelManager { name_input, .. } = &mut h.state.modal {
        *name_input = "Màu mặc định".into();
    }
    h.settle();
    assert_eq!(added_color(&mut h), PRESETS[0]);
}

#[test]
fn label_color_rgb_input_and_picker_are_interactive() {
    let mut h = manager();
    for (channel, value) in [("R", "18"), ("G", "171"), ("B", "239")] {
        replace(&mut h, channel, value);
        h.frame(vec![Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        h.settle();
    }
    assert!(h.text.iter().any(|(s, _)| s == "#12ABEF"), "{:?}", h.text);
    h.click(widget(&h, "Chọn màu tùy ý").center());
    h.settle();
    assert!(egui::Popup::is_any_open(&h.ctx));
    h.preview
        .as_ref()
        .unwrap()
        .save("label-colors-picker", h.screen_size);
    // Select a point inside the native picker's saturation/value square.
    let picker_header = h.menu_label("U8");
    h.click(picker_header.center() + vec2(110.0, 120.0));
    h.settle();
    let title = h.menu_label("Quản lý thẻ phân loại");
    h.click(pos2(title.left() + 2.0, title.center().y));
    h.settle();
    assert!(matches!(h.state.modal, ModalKind::LabelManager { .. }));
    assert_ne!(added_color(&mut h), "#12ABEF");
}

#[test]
fn label_color_short_light_and_scaled_dialog_keeps_save_reachable() {
    for (mode, height, scale, name) in [
        (
            theme::ThemeMode::Light,
            500.0,
            1.0,
            "label-colors-light-short",
        ),
        (
            theme::ThemeMode::Dark,
            680.0,
            theme::FONT_SCALE_MAX,
            "label-colors-scaled",
        ),
    ] {
        let mut h = manager();
        h.screen_size = vec2(850.0, height);
        h.state.theme = mode;
        theme::apply_theme_with_scale(&h.ctx, mode, scale);
        h.settle();
        for label in ["Thêm thẻ", "Đóng"] {
            let r = widget(&h, label);
            assert!(
                r.top() >= 0.0 && r.bottom() <= height && r.right() <= h.screen_size.x,
                "{label}: {r:?}"
            );
        }
        h.preview.as_ref().unwrap().save(name, h.screen_size);
        assert_eq!(added_color(&mut h), PRESETS[0]);
        theme::apply_theme(&h.ctx, theme::ThemeMode::Dark);
    }
}
