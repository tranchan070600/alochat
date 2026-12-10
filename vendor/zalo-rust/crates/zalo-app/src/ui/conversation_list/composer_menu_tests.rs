use super::*;

fn composer(mode: theme::ThemeMode, height: f32) -> Harness {
    let mut h = Harness::new(4);
    h.screen_size = vec2(900.0, height);
    h.preview = Some(preview::Capture::default());
    h.state.theme = mode;
    theme::apply_theme(&h.ctx, mode);
    h.state.mobile_sync_progress = None;
    h.state.settings.sticker_suggestions_enabled = false;
    h.state.selected_thread = Some(ThreadKey::user("ui-test-0"));
    h.state.active_draft_mut().unwrap().text = "Keep this draft".into();
    h.settle();
    h
}

fn open(h: &mut Harness) {
    h.settle();
    let more = h
        .widgets
        .iter()
        .find(|(name, rect)| name == "Thêm" && rect.left() > h.panel.right() && rect.top() > 100.0)
        .expect("composer More button")
        .1;
    h.click(more.center());
    h.settle();
}

fn scroll_menu(h: &mut Harness, point: Pos2) {
    h.frame(vec![
        Event::PointerMoved(point),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -1200.0),
            modifiers: Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
        },
    ]);
    h.settle();
}

// Draft persistence is debounced on wall time and may fire while a menu is open.
// Keep it separate from commands caused by the action under test.
fn action_commands(h: &mut Harness) -> Vec<UiCommand> {
    std::iter::from_fn(|| h._commands.try_recv().ok())
        .filter(|cmd| {
            if let UiCommand::PersistDraftRich { thread, text, .. } = cmd {
                assert_eq!(*thread, ThreadKey::user("ui-test-0"));
                assert_eq!(text, "Keep this draft");
                false
            } else {
                true
            }
        })
        .collect()
}

#[test]
fn composer_menu_keeps_direct_action_toggles_and_draft() {
    let mut h = composer(theme::ThemeMode::Dark, 800.0);
    open(&mut h);
    h.preview
        .as_ref()
        .unwrap()
        .save("composer-menu-dark", h.screen_size);
    h.clear_commands();
    h.click(h.menu_label("Đính kèm thư mục").center());
    let commands = action_commands(&mut h);
    assert!(
        matches!(&commands[..], [UiCommand::PickFolderForComposer(thread)]
        if *thread == ThreadKey::user("ui-test-0")),
        "{commands:?}"
    );
    h.settle();
    assert!(!h.text.iter().any(|(s, _)| s == "Đính kèm thư mục"));

    for (label, enabled) in [("Định dạng văn bản", true), ("Ẩn thanh định dạng", false)]
    {
        open(&mut h);
        h.click(h.menu_label(label).center());
        assert_eq!(h.state.show_format_bar, enabled);
    }
    for (label, level) in [
        ("Đánh dấu ưu tiên", 1),
        ("Ưu tiên: Quan trọng", 2),
        ("Ưu tiên: Khẩn cấp", 0),
    ] {
        open(&mut h);
        h.click(h.menu_label(label).center());
        assert_eq!(h.state.active_draft().unwrap().urgency, level);
    }
    assert_eq!(h.state.active_draft().unwrap().text, "Keep this draft");
    let commands = action_commands(&mut h);
    assert!(
        commands.is_empty(),
        "unexpected toggle command: {commands:?}"
    );
}

#[test]
fn composer_menu_recent_files_submenu_retains_refresh() {
    let mut h = composer(theme::ThemeMode::Light, 800.0);
    open(&mut h);
    h.preview
        .as_ref()
        .unwrap()
        .save("composer-menu-light", h.screen_size);
    h.clear_commands();
    h.click(h.menu_label("Tệp gần đây").center());
    h.settle();
    let commands = action_commands(&mut h);
    assert!(
        matches!(&commands[..], [UiCommand::LoadWindowsRecentFiles]),
        "{commands:?}"
    );
    h.menu_label("Không có tệp gần đây.");
    h.preview
        .as_ref()
        .unwrap()
        .save("composer-menu-recent-files", h.screen_size);
    h.click(h.menu_label("Làm mới").center());
    let commands = action_commands(&mut h);
    assert!(
        matches!(&commands[..], [UiCommand::LoadWindowsRecentFiles]),
        "{commands:?}"
    );
    assert_eq!(h.state.active_draft().unwrap().text, "Keep this draft");
}

#[test]
fn composer_menu_disabled_actions_do_not_modify_encrypted_draft() {
    for label in [
        "Tạo nhắc hẹn",
        "Gửi sản phẩm từ danh mục",
        "Thẻ ngân hàng",
        "Định dạng văn bản",
        "Đánh dấu ưu tiên",
    ] {
        let mut h = composer(theme::ThemeMode::Dark, 800.0);
        h.state.e2ee.enabled_thread_uids.insert("ui-test-0".into());
        open(&mut h);
        h.clear_commands();
        h.click(h.menu_label(label).center());
        h.settle();
        assert!(matches!(h.state.modal, ModalKind::None));
        assert!(!h.state.show_format_bar);
        assert_eq!(h.state.active_draft().unwrap().urgency, 0);
        assert_eq!(h.state.active_draft().unwrap().text, "Keep this draft");
        let commands = action_commands(&mut h);
        assert!(
            commands.is_empty(),
            "disabled {label} dispatched: {commands:?}"
        );
    }
}

#[test]
fn composer_menu_short_window_scroll_reaches_last_action() {
    for (name, mode) in [
        ("dark", theme::ThemeMode::Dark),
        ("light", theme::ThemeMode::Light),
    ] {
        let mut h = composer(mode, 420.0);
        open(&mut h);
        let folder = h.menu_label("Đính kèm thư mục");
        assert!(folder.top() >= 0.0);
        h.preview
            .as_ref()
            .unwrap()
            .save(&format!("composer-menu-short-{name}-top"), h.screen_size);
        scroll_menu(&mut h, folder.center());
        let priority = h.menu_label("Đánh dấu ưu tiên");
        assert!(priority.top() >= 0.0 && priority.bottom() < h.screen_size.y);
        h.preview
            .as_ref()
            .unwrap()
            .save(&format!("composer-menu-short-{name}-bottom"), h.screen_size);
        h.click(priority.center());
        assert_eq!(h.state.active_draft().unwrap().urgency, 1);
        assert_eq!(h.state.active_draft().unwrap().text, "Keep this draft");
    }
}
