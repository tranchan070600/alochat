use super::*;

fn editor_id(h: &Harness) -> egui::Id {
    let thread = h.state.selected_thread.as_ref().unwrap();
    egui::Id::unique(("composer_text_edit", &thread.thread_id, thread.db_type()))
}

fn history_background(h: &Harness) -> Pos2 {
    pos2(h.screen_size.x - 90.0, 320.0)
}

#[test]
fn clicking_history_background_focuses_composer_for_immediate_typing() {
    for mode in [theme::ThemeMode::Dark, theme::ThemeMode::Light] {
        let mut h = Harness::with_messages(vec![message(1, "Incoming message", false, 0)]);
        h.state.theme = mode;
        theme::apply_theme(&h.ctx, mode);
        h.frame(vec![Event::Text("Saved draft".into())]);
        h.click(h.title_center("Tìm kiếm"));
        h.frame(vec![Event::Text("lookup".into())]);
        assert!(!h.ctx.memory(|m| m.has_focus(editor_id(&h))));
        h.click(history_background(&h));
        assert!(
            h.ctx.memory(|m| m.has_focus(editor_id(&h))),
            "history click did not focus composer"
        );
        h.frame(vec![Event::Text(" continued".into())]);
        assert_eq!(
            h.state.active_draft().unwrap().text,
            "Saved draft continued"
        );
        assert_eq!(h.state.conv_search, "lookup");
        h.preview.as_ref().unwrap().save(
            if mode == theme::ThemeMode::Dark {
                "history-focus-dark"
            } else {
                "history-focus-light"
            },
            h.screen_size,
        );
    }
}

#[test]
fn history_background_does_not_focus_absent_composer_in_multi_select() {
    let mut h = Harness::with_messages(vec![message(1, "Select this message", false, 0)]);
    h.state.multi_select_mode = true;
    h.settle();
    h.click(history_background(&h));
    h.frame(vec![Event::Text("must not enter draft".into())]);
    assert!(!h.ctx.memory(|m| m.has_focus(editor_id(&h))));
    assert!(h.state.active_draft().unwrap().text.is_empty());
}

#[test]
fn selecting_message_text_keeps_copy_working_without_typing_into_draft() {
    let text = "Select this synthetic message text";
    let mut h = Harness::with_messages(vec![message(1, text, false, 0)]);
    h.click(h.title_center("Tìm kiếm"));
    let rect = h.menu_label(text);
    h.drag_row(
        pos2(rect.left() + 1.0, rect.center().y),
        pos2(rect.right() - 1.0, rect.center().y),
    );
    h.frame(vec![Event::Copy]);
    assert!(
        h.platform_commands
            .iter()
            .any(|c| matches!(c, egui::OutputCommand::CopyText(s) if s.contains("synthetic"))),
        "selection must still copy: {:?}",
        h.platform_commands
    );
    assert!(!h.ctx.memory(|m| m.has_focus(editor_id(&h))));
    assert!(h.state.active_draft().unwrap().text.is_empty());
}

#[test]
fn clicking_message_link_keeps_open_url_action() {
    let url = "https://example.invalid/alochat-test";
    let mut h = Harness::with_messages(vec![message(1, url, false, 0)]);
    h.click(h.menu_label(url).center());
    assert!(
        h.platform_commands
            .iter()
            .any(|c| matches!(c, egui::OutputCommand::OpenUrl(open) if open.url == url)),
        "link action was swallowed: {:?}",
        h.platform_commands
    );
    assert!(!h.ctx.memory(|m| m.has_focus(editor_id(&h))));
    assert!(h.state.active_draft().unwrap().text.is_empty());
}

#[test]
fn history_click_focuses_empty_conversations_in_main_and_popout() {
    for popout in [false, true] {
        let mut h = Harness::with_messages(vec![]);
        if popout {
            h.popout_thread = h.state.selected_thread.clone();
        }
        h.ctx.memory_mut(|m| m.surrender_focus(editor_id(&h)));
        h.settle();
        h.click(history_background(&h));
        assert!(h.ctx.memory(|m| m.has_focus(editor_id(&h))));
        h.frame(vec![Event::Text("Empty conversation draft".into())]);
        assert_eq!(
            h.state.active_draft().unwrap().text,
            "Empty conversation draft"
        );
    }
}

#[test]
fn history_click_does_not_focus_a_locked_group_composer() {
    let mut h = Harness::new(1);
    h.state.conversations[0].thread_type = thread_type::GROUP;
    h.state.conversations[0].title = "Locked test group".into();
    h.state.groups.insert(
        "ui-test-0".into(),
        zalo_store::DbGroup {
            group_id: "ui-test-0".into(),
            name: "Locked test group".into(),
            setting_json: r#"{"lockSendMsg":1}"#.into(),
            ..Default::default()
        },
    );
    h.settle();
    h.click(h.title_center("Locked test group"));
    h.settle();
    h.click(history_background(&h));
    h.frame(vec![Event::Text("Must not enter draft".into())]);
    assert!(!h.ctx.memory(|m| m.has_focus(editor_id(&h))));
    assert!(h.state.active_draft().is_none_or(|d| d.text.is_empty()));
}

#[test]
fn scrolling_and_dragging_history_do_not_request_composer_focus() {
    let mut h = Harness::with_messages(
        (1..=40)
            .map(|i| message(i, &format!("Scrollable message {i}"), false, 0))
            .collect(),
    );
    h.click(h.title_center("Tìm kiếm"));
    let message_positions = |h: &Harness| {
        h.text
            .iter()
            .filter(|(text, _)| text.starts_with("Scrollable message"))
            .cloned()
            .collect::<Vec<_>>()
    };
    let before = message_positions(&h);
    assert!(!before.is_empty());
    let point = history_background(&h);
    h.frame(vec![
        Event::PointerMoved(point),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, 350.0),
            modifiers: Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
        },
    ]);
    h.settle();
    assert_ne!(
        message_positions(&h),
        before,
        "history must actually scroll"
    );
    assert!(!h.ctx.memory(|m| m.has_focus(editor_id(&h))));
    h.drag_row(point, point + vec2(0.0, 120.0));
    assert!(!h.ctx.memory(|m| m.has_focus(editor_id(&h))));
    assert!(h.state.active_draft().unwrap().text.is_empty());
}
