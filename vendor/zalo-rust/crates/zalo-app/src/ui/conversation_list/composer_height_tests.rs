use super::*;

fn composer(width: f32, height: f32, scale: f32) -> Harness {
    let mut h = Harness::new(2);
    h.show_nav = true;
    h.show_folders = true;
    h.screen_size = vec2(width, height);
    h.preview = Some(preview::Capture::default());
    h.state.settings.sticker_suggestions_enabled = false;
    h.state.conversations[0].title = "Đá banh-T6-18h30-Sân Hiệp Phát 18 Nguyễn Sáng".into();
    h.state.selected_thread = Some(ThreadKey::user("ui-test-0"));
    h.state.composer_panel_height = 64.0;
    theme::apply_theme_with_scale(&h.ctx, theme::ThemeMode::Dark, scale);
    h.settle();
    h
}

fn editor(h: &Harness) -> Rect {
    h.widgets
        .iter()
        .find(|(name, _)| name.starts_with("Nhập tin nhắn tới "))
        .expect("composer input")
        .1
}

#[test]
fn wrapped_placeholder_and_short_saved_panel_keep_editor_inside_window() {
    for (width, height, scale) in [
        (1024.0, 740.0, 1.25),
        (850.0, 420.0, 1.0),
        (1100.0, 680.0, theme::FONT_SCALE_MAX),
    ] {
        let h = composer(width, height, scale);
        let input = editor(&h);
        let clip = h
            .ctx
            .data(|d| d.get_temp::<Rect>(egui::Id::unique("test_composer_editor_clip")))
            .unwrap();
        assert!(
            clip.bottom() + 1.0 >= input.bottom(),
            "editor clipped: {input:?}, clip {clip:?}"
        );
        h.preview
            .as_ref()
            .unwrap()
            .save(&format!("composer-placeholder-{width}"), h.screen_size);
        assert!(
            input.bottom() <= height - 8.0,
            "editor cut off: {input:?} in {height}"
        );
        let hint = h
            .text
            .iter()
            .find(|(name, _)| name.starts_with("Nhập tin nhắn tới "))
            .expect("visible placeholder")
            .1;
        assert!(
            hint.bottom() <= height - 8.0,
            "placeholder cut off: {hint:?}"
        );
        let like = h
            .widgets
            .iter()
            .find(|(name, _)| name == "Gửi nhanh Thích")
            .unwrap()
            .1;
        assert!(like.bottom() <= height - 8.0);
        theme::apply_theme(&h.ctx, theme::ThemeMode::Dark);
    }
}

#[test]
fn multiline_draft_expands_upward_and_send_remains_visible() {
    let mut h = composer(1024.0, 740.0, 1.0);
    let before = editor(&h).top();
    h.click(editor(&h).center());
    h.frame(vec![Event::Text(
        "Dòng một\nDòng hai\nDòng ba\nDòng bốn\nDòng năm".into(),
    )]);
    h.settle();
    let input = editor(&h);
    assert!(
        input.top() < before - 10.0,
        "composer should grow upward: {input:?}"
    );
    assert!(
        input.bottom() <= h.screen_size.y - 8.0,
        "draft editor cut off: {input:?}"
    );
    let send = h.widgets.iter().find(|(name, _)| name == "Gửi").unwrap().1;
    assert!(send.bottom() <= h.screen_size.y - 8.0);
    assert!(h.state.active_draft().unwrap().text.contains("Dòng năm"));
    h.preview
        .as_ref()
        .unwrap()
        .save("composer-multiline", h.screen_size);
}

#[test]
fn resizing_with_reply_and_formatting_preserves_input_and_one_send() {
    let mut h = composer(1100.0, 740.0, 1.0);
    h.state.active_draft_mut().unwrap().text = "Dòng một\nDòng hai\nDòng ba".into();
    h.state.active_draft_mut().unwrap().reply_to = Some(zalo_store::DbMessage {
        msg_id: "test-reply".into(),
        content_text: "Nội dung trích dẫn dài để thử cửa sổ hẹp".into(),
        ..Default::default()
    });
    h.state.show_format_bar = true;
    for (width, height) in [(850.0, 420.0), (1100.0, 740.0), (900.0, 500.0)] {
        h.screen_size = vec2(width, height);
        h.settle();
        let input = editor(&h);
        assert!(input.bottom() <= height - 8.0, "{input:?}");
        assert!(input.top() > 80.0);
        assert_eq!(
            h.state.active_draft().unwrap().text,
            "Dòng một\nDòng hai\nDòng ba"
        );
    }
    h.preview
        .as_ref()
        .unwrap()
        .save("composer-reply-format-short", h.screen_size);
    h.clear_commands();
    let send = h.widgets.iter().find(|(s, _)| s == "Gửi").unwrap().1;
    h.click(send.center());
    h.settle();
    let commands: Vec<_> = std::iter::from_fn(|| h._commands.try_recv().ok()).collect();
    let sent = commands
        .iter()
        .filter(|cmd| matches!(cmd, UiCommand::SendMessage { .. }))
        .count();
    assert_eq!(sent, 1, "{commands:?}");
}

#[test]
fn long_draft_stays_scrollable_in_popout_after_resize() {
    let mut h = composer(850.0, 600.0, 1.0);
    h.popout_thread = Some(ThreadKey::user("ui-test-0"));
    let text = (0..40)
        .map(|i| format!("Nội dung dòng {i}\n"))
        .collect::<String>();
    h.state.active_draft_mut().unwrap().text = text.clone();
    h.screen_size = vec2(460.0, 420.0);
    h.settle();
    let send = h.widgets.iter().find(|(s, _)| s == "Gửi").unwrap().1;
    assert!(send.top() >= 80.0 && send.bottom() <= 412.0, "{send:?}");
    h.click(pos2(editor(&h).left() + 30.0, send.top() + 15.0));
    h.frame(vec![Event::Key {
        key: egui::Key::End,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers {
            ctrl: true,
            command: true,
            ..Modifiers::NONE
        },
    }]);
    h.settle();
    assert_eq!(h.state.active_draft().unwrap().text, text);
    h.preview
        .as_ref()
        .unwrap()
        .save("composer-popout-long-draft", h.screen_size);
}
