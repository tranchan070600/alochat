use super::*;

#[test]
fn toolbar_and_chat_rows_stay_dense_at_different_widths() {
    for (name, mode, width) in [
        ("density-wide-dark", theme::ThemeMode::Dark, 440.0),
        ("density-wide-light", theme::ThemeMode::Light, 440.0),
        ("density-default", theme::ThemeMode::Dark, 344.0),
        ("density-narrow", theme::ThemeMode::Dark, 320.0),
    ] {
        let mut h = Harness::new(12);
        h.state.theme = mode;
        theme::apply_theme(&h.ctx, mode);
        h.state.mobile_sync_progress = None;
        h.state.settings.archived_chat_status = true;
        h.state.conversations[0].is_pinned = true;
        h.state.conversations[1].is_pinned = true;
        h.show_nav = true;
        h.preview = Some(preview::Capture::default());
        h.settle();
        h.drag_to(width);
        h.frame(vec![Event::PointerMoved(pos2(1000.0, 700.0))]);
        h.settle();
        h.preview.as_ref().unwrap().save(name, h.screen_size);
        let priority = h.text.iter().find(|(s, _)| s == "Ưu tiên").unwrap().1;
        let unread = h
            .text
            .iter()
            .find(|(s, _)| s.starts_with("Chưa đọc"))
            .unwrap()
            .1;
        assert!(
            (priority.center().y - unread.center().y).abs() < 2.0,
            "tabs wrapped"
        );
        if width >= 390.0 {
            let classify = h.text.iter().find(|(s, _)| s == "Phân loại").unwrap().1;
            assert!(
                (priority.center().y - classify.center().y).abs() < 2.0,
                "classification moved to another row"
            );
        }
        assert!(
            h.title_center("Chat 00").y < 190.0,
            "toolbar remains too tall"
        );
        let stride = h.title_center("Chat 01").y - h.title_center("Chat 00").y;
        assert!(
            (60.0..=64.0).contains(&stride),
            "excessive row spacing: {stride}"
        );
        assert!(
            (h.panel.width() - width).abs() < 2.0,
            "contents expanded the panel"
        );
    }
}

#[test]
fn largest_text_keeps_chat_titles_and_previews_separate() {
    let mut h = Harness::new(12);
    theme::apply_theme_with_scale(&h.ctx, theme::ThemeMode::Dark, theme::FONT_SCALE_MAX);
    h.state.mobile_sync_progress = None;
    h.state.settings.archived_chat_status = true;
    h.state.conversations[0].is_pinned = true;
    h.state.conversations[1].is_pinned = true;
    h.show_nav = true;
    h.preview = Some(preview::Capture::default());
    h.settle();
    h.drag_to(440.0);
    h.preview
        .as_ref()
        .unwrap()
        .save("density-large-text", h.screen_size);
    let title = h.text.iter().find(|(s, _)| s == "Chat 00").unwrap().1;
    let next_title = h.text.iter().find(|(s, _)| s == "Chat 01").unwrap().1;
    let preview = h
        .text
        .iter()
        .find(|(s, _)| s == "Synthetic preview")
        .unwrap()
        .1;
    assert!(title.bottom() <= preview.top(), "title overlaps preview");
    assert!(
        preview.bottom() + 6.0 <= next_title.top(),
        "adjacent chat text collides"
    );
    theme::apply_theme(&h.ctx, theme::ThemeMode::Dark);
}

#[test]
fn narrow_toolbar_keeps_classification_and_overflow_tabs_usable() {
    let mut h = Harness::new(12);
    h.state.mobile_sync_progress = None;
    h.state.settings.archived_chat_status = true;
    h.show_nav = true;
    h.settle();
    h.drag_to(320.0);
    let tab_y = h
        .text
        .iter()
        .find(|(s, _)| s == "Ưu tiên")
        .unwrap()
        .1
        .center()
        .y;
    h.click(pos2(h.panel.right() - 51.0, tab_y));
    h.settle();
    assert!(h.text.iter().any(|(s, _)| s == "Tất cả phân loại"));
    h.frame(vec![Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    h.settle();
    h.frame(vec![
        Event::PointerMoved(pos2(h.panel.left() + 70.0, tab_y)),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(-500.0, 0.0),
            modifiers: Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
        },
    ]);
    h.settle();
    let unread = h
        .text
        .iter()
        .find(|(s, _)| s.starts_with("Chưa đọc"))
        .unwrap()
        .1
        .center();
    assert!(
        unread.x < h.panel.right() - 65.0,
        "overflow tab did not scroll into view"
    );
    h.click(unread);
    assert!(h.state.conv_filter == ConvFilter::Unread);
}
