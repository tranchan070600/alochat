use super::*;

impl Harness {
    pub(super) fn right_click(&mut self, pos: Pos2) {
        self.frame(vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            self.frame(vec![Event::PointerButton {
                pos,
                button: PointerButton::Secondary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
        self.settle();
    }

    pub(super) fn menu_label(&self, label: &str) -> Rect {
        self.text
            .iter()
            .rev() // Popups paint after the underlying filter bar (e.g. "Phân loại").
            .find(|(text, _)| text == label)
            .unwrap_or_else(|| {
                panic!(
                    "missing menu item {label}: {:?}",
                    self.text.iter().map(|(s, _)| s).collect::<Vec<_>>()
                )
            })
            .1
    }

    pub(super) fn clear_commands(&mut self) {
        while self._commands.try_recv().is_ok() {}
    }
}

#[test]
fn conversation_menu_keeps_actions_submenus_and_delete_confirmation() {
    let mut h = Harness::new(4);
    h.state.mobile_sync_progress = None;
    h.settle();
    h.right_click(h.title_center("Chat 00"));
    h.clear_commands();
    h.click(h.menu_label("Ghim hội thoại").center());
    assert!(
        matches!(h._commands.try_recv().unwrap(), UiCommand::SetPinned { thread, pinned: true } if thread == ThreadKey::user("ui-test-0"))
    );
    h.settle();
    h.right_click(h.title_center("Chat 00"));
    h.click(h.menu_label("Tắt thông báo").center());
    h.settle();
    h.clear_commands();
    h.click(h.menu_label("Trong 1 giờ").center());
    assert!(
        matches!(h._commands.try_recv().unwrap(), UiCommand::SetMuted { thread, muted: true, duration: MuteDuration::OneHour } if thread == ThreadKey::user("ui-test-0"))
    );
    h.settle();
    h.right_click(h.title_center("Chat 00"));
    h.clear_commands();
    h.click(h.menu_label("Xóa hội thoại").center());
    assert!(
        matches!(&h.state.modal, ModalKind::Confirm(ConfirmAction::DeleteConversation(thread)) if *thread == ThreadKey::user("ui-test-0"))
    );
    assert!(
        h._commands.try_recv().is_err(),
        "delete requires the existing confirmation"
    );
}

#[test]
fn menu_layout_is_readable_in_both_themes_and_compact_lists() {
    for (name, theme_mode, width) in [
        ("context-menu-dark", theme::ThemeMode::Dark, 344.0),
        ("context-menu-light", theme::ThemeMode::Light, 344.0),
        ("context-menu-compact", theme::ThemeMode::Dark, 80.0),
        ("context-menu-narrow", theme::ThemeMode::Dark, 320.0),
    ] {
        let mut h = Harness::new(12);
        h.state.theme = theme_mode;
        theme::apply_theme(&h.ctx, theme_mode);
        h.state.mobile_sync_progress = None;
        h.state.settings.archived_chat_status = true;
        h.preview = Some(preview::Capture::default());
        h.show_nav = true;
        h.settle();
        h.drag_to(width);
        h.preview
            .as_ref()
            .unwrap()
            .save(&name.replace("context-menu", "filter-tabs"), h.screen_size);
        let row = if width < layout::COMPACT_THRESHOLD {
            h.text
                .iter()
                .find(|(s, r)| s == "C0" && h.panel.contains(r.center()))
                .unwrap()
                .1
                .center()
        } else {
            h.title_center("Chat 00")
        };
        h.right_click(row);
        h.preview.as_ref().unwrap().save(name, h.screen_size);
        let labels = [
            "Mở cửa sổ riêng",
            "Ghim hội thoại",
            "Tắt thông báo",
            "Phân loại",
            "Đánh dấu đã đọc",
            "Đổi tên gợi nhớ",
            "Ẩn trò chuyện",
            "Chuyển sang Khác",
            "Tạo nhắc hẹn",
            "Xuất lịch sử trò chuyện",
            "Chặn người này",
            "Xóa lịch sử trò chuyện",
            "Xóa hội thoại",
        ];
        let rects: Vec<_> = labels.iter().map(|label| h.menu_label(label)).collect();
        let left = rects[0].left();
        for rect in &rects {
            assert!((rect.left() - left).abs() < 1.0, "misaligned label");
            assert!(rect.right() <= h.screen_size.x);
        }
        for pair in rects.windows(2) {
            assert!(
                pair[1].center().y - pair[0].center().y >= 30.0,
                "crowded menu rows"
            );
        }
        h.preview.as_ref().unwrap().save(name, h.screen_size);
        h.frame(vec![Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        h.settle();
        assert!(!h.text.iter().any(|(s, _)| s == "Xóa hội thoại"));
    }
}

#[test]
fn short_window_menu_can_scroll_to_destructive_actions() {
    let mut h = Harness::new(4);
    h.screen_size = vec2(720.0, 440.0);
    h.state.mobile_sync_progress = None;
    h.preview = Some(preview::Capture::default());
    h.settle();
    h.right_click(h.title_center("Chat 00"));
    let menu = h.menu_label("Ghim hội thoại").center();
    h.frame(vec![
        Event::PointerMoved(menu),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -1000.0),
            modifiers: Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
        },
    ]);
    h.settle();
    let delete = h.menu_label("Xóa hội thoại");
    assert!(delete.top() >= 0.0 && delete.bottom() <= h.screen_size.y);
    h.preview
        .as_ref()
        .unwrap()
        .save("context-menu-small-window", h.screen_size);
    h.clear_commands();
    h.click(delete.center());
    assert!(matches!(
        h.state.modal,
        ModalKind::Confirm(ConfirmAction::DeleteConversation(_))
    ));
    assert!(h._commands.try_recv().is_err());
}
