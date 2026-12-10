use super::*;

fn widget(h: &Harness, label: &str) -> Rect {
    h.widgets
        .iter()
        .find(|(name, _)| name == label)
        .unwrap_or_else(|| panic!("missing {label}: {:?}", h.widgets))
        .1
}

#[test]
fn messages_reselect_resets_sidebar_filters_search_and_scroll() {
    for compact in [false, true] {
        for filter in [
            ConvFilter::Other,
            ConvFilter::Unread,
            ConvFilter::Groups,
            ConvFilter::Hidden,
        ] {
            let mut h = Harness::new(40);
            h.show_nav = true;
            h.settle();
            h.click(h.title_center("Chat 00"));
            h.frame(vec![Event::Text("Keep draft".into())]);
            if compact {
                h.drag_to(80.0);
            }
            h.scroll_down();
            let tab = h.active_nav_button.unwrap();
            h.state.conv_filter = filter;
            h.state.conv_search = "no match".into();
            h.state.global_search_query = "no match".into();
            h.state.selected_label_filter = Some("work".into());
            h.state.selected_label_ids = vec!["work".into()];
            h.ctx.data_mut(|d| {
                d.insert_temp(conv_extra_filter_id(), ConvExtraFilter::Oa);
                d.insert_temp(
                    search_ui_state_id(),
                    SearchUiState {
                        query: "no match".into(),
                        category: SearchCategoryFilter::Files,
                        ..Default::default()
                    },
                );
                d.insert_temp(
                    search_custom_date_id(),
                    SearchCustomDateRange {
                        enabled: true,
                        from_ms: Some(1),
                        ..Default::default()
                    },
                );
            });
            h.click(tab);
            h.settle();
            assert!(h.state.conv_filter == ConvFilter::Priority);
            assert!(h.state.conv_search.is_empty());
            assert!(h.state.global_search_query.is_empty());
            assert!(h.state.selected_label_filter.is_none());
            assert!(h.state.selected_label_ids.is_empty());
            assert_eq!(active_custom_search_ts(&h.ctx), (None, None));
            assert_eq!(
                h.ctx
                    .data(|d| d.get_temp::<ConvExtraFilter>(conv_extra_filter_id()))
                    .unwrap_or_default(),
                ConvExtraFilter::None
            );
            assert!(h.top_button.is_none());
            assert_eq!(h.state.selected_thread, Some(ThreadKey::user("ui-test-0")));
            assert_eq!(h.state.active_draft().unwrap().text, "Keep draft");
            if !compact {
                h.title_center("Chat 00");
            }
        }
    }
}

#[test]
fn divider_toggle_preserves_draft_and_drag_snapping() {
    let mut h = Harness::new(12);
    h.show_nav = true;
    h.preview = Some(preview::Capture::default());
    h.settle();
    h.click(h.title_center("Chat 00"));
    h.frame(vec![Event::Text("Preserved".into())]);
    for _ in 0..3 {
        let toggle = widget(&h, "Thu gọn danh sách chat");
        assert!((toggle.center().x - h.panel.right()).abs() < 1.0);
        assert!(toggle.bottom() < 32.0);
        h.click(toggle.center());
        h.settle();
        assert!((h.panel.width() - 76.0).abs() < 1.0);
        h.preview
            .as_ref()
            .unwrap()
            .save("responsive-avatar-toggle", h.screen_size);
        h.click(widget(&h, "Mở rộng danh sách chat").center());
        h.settle();
        assert!((h.panel.width() - 320.0).abs() < 1.0);
    }
    h.drag_to(400.0);
    assert!((h.panel.width() - 400.0).abs() < 1.0);
    h.drag_to(300.0);
    assert!((h.panel.width() - 76.0).abs() < 1.0);
    assert_eq!(h.state.active_draft().unwrap().text, "Preserved");
}

fn narrow_group(width: f32, theme_mode: theme::ThemeMode) -> Harness {
    let mut h = Harness::new(12);
    h.show_nav = true;
    h.screen_size = vec2(width, 640.0);
    h.preview = Some(preview::Capture::default());
    h.state.theme = theme_mode;
    theme::apply_theme(&h.ctx, theme_mode);
    h.state.mobile_sync_progress = None;
    h.state.conversations[0].title =
        "Đá banh - T6 - 18h30 - Sân Hiệp Phát - Nhóm công việc rất dài".into();
    h.state.conversations[0].thread_type = thread_type::GROUP;
    h.state.conversations[0].is_pinned = true;
    h.state.conversations[0].is_muted = true;
    h.state.labels = vec![ConversationLabel {
        id: "work".into(),
        text: "Công việc".into(),
        color: "#E53935".into(),
        ..Default::default()
    }];
    h.state.conversations[0].labels_json = "[\"work\"]".into();
    h.state.selected_thread = Some(ThreadKey::from_db("ui-test-0", thread_type::GROUP));
    h.state.messages_by_thread.insert(
        AppState::thread_map_key("ui-test-0", ThreadType::Group),
        vec![DbMessage {
            id: 1,
            msg_id: "test-message".into(),
            cli_msg_id: "test-cli".into(),
            thread_id: "ui-test-0".into(),
            uid_from: "synthetic-peer".into(),
            sender_name: "Người dùng thử".into(),
            content_text: "Kiểm tra giao diện cửa sổ hẹp".into(),
            ts: 1_700_000_000_000,
            ..Default::default()
        }],
    );
    h.settle();
    h
}

#[test]
fn narrow_overflow_keeps_picker_and_timer_submenu_usable() {
    let mut h = narrow_group(680.0, theme::ThemeMode::Dark);
    h.state.settings.ai_translate_suggest_enabled = true;
    h.state.active_draft_mut().unwrap().text = "Draft for translation".into();
    h.settle();
    let mic = widget(&h, "Ghi âm");
    let more = widget(&h, "Thêm");
    let suggest = widget(&h, "Gợi ý dịch");
    assert!(!more.intersects(mic) && !more.intersects(suggest));
    h.click(more.center());
    h.settle();
    h.preview
        .as_ref()
        .unwrap()
        .save("responsive-composer-overflow", h.screen_size);
    h.click(h.menu_label("GIF").center());
    h.settle();
    assert!(h.state.composer_tab == crate::state::ComposerTab::Gif);
    assert!(h.state.emoji_picker_open || h.state.sticker_picker.open);
    h.state.emoji_picker_open = false;
    h.state.sticker_picker.open = false;
    h.click(pos2(650.0, 300.0));
    h.settle();
    h.click(widget(&h, "Tùy chọn hội thoại").center());
    h.settle();
    let timer = h
        .text
        .iter()
        .find(|(s, _)| s.starts_with("Tự động xóa tin nhắn:"))
        .unwrap()
        .1
        .center();
    h.click(timer);
    h.settle();
    h.preview
        .as_ref()
        .unwrap()
        .save("responsive-header-timer", h.screen_size);
    assert!(h.text.iter().any(|(s, _)| s == "1 ngày"));
    h.clear_commands();
    h.click(h.menu_label("1 ngày").center());
    assert!(
        std::iter::from_fn(|| h._commands.try_recv().ok())
            .any(|cmd| matches!(cmd, UiCommand::SetAutoDeleteTtl { .. }))
    );
    assert_eq!(
        h.state.active_draft().unwrap().text,
        "Draft for translation"
    );
}

#[test]
fn long_conversation_names_stop_before_time_and_more_button() {
    let mut h = narrow_group(820.0, theme::ThemeMode::Dark);
    h.drag_to(320.0);
    let short = h.text.iter().find(|(s, _)| s == "Chat 01").unwrap().1;
    let long = h
        .text
        .iter()
        .find(|(s, r)| s.starts_with("Đá banh") && r.left() < h.panel.right())
        .unwrap()
        .1;
    assert!(
        (short.left() - long.left()).abs() < 1.0,
        "short and long names must share their left edge"
    );
    for hover in [false, true] {
        if hover {
            h.frame(vec![Event::PointerMoved(pos2(
                h.panel.right() - 20.0,
                170.0,
            ))]);
            h.settle();
        }
        let title = h
            .text
            .iter()
            .find(|(text, rect)| text.starts_with("Đá banh") && rect.left() < h.panel.right())
            .unwrap()
            .1;
        let right = if hover {
            h.widgets
                .iter()
                .find(|(label, rect)| label == "Thêm" && rect.left() < h.panel.right())
                .unwrap()
                .1
        } else {
            h.text
                .iter()
                .find(|(text, rect)| {
                    text == "15/11/23"
                        && rect.center().y > title.top()
                        && rect.center().y < title.bottom()
                })
                .unwrap()
                .1
        };
        assert!(title.right() + 2.0 <= right.left());
    }
}

#[test]
fn narrow_popout_large_text_keeps_header_and_toolbar_separate() {
    let mut h = narrow_group(820.0, theme::ThemeMode::Light);
    h.popout_thread = h.state.selected_thread.clone();
    h.screen_size = vec2(360.0, 640.0);
    theme::apply_theme_with_scale(&h.ctx, theme::ThemeMode::Light, theme::FONT_SCALE_MAX);
    h.settle();
    let more = widget(&h, "Tùy chọn hội thoại");
    assert!(more.right() <= h.screen_size.x);
    let title = h
        .text
        .iter()
        .find(|(text, _)| text.starts_with("Đá banh"))
        .unwrap()
        .1;
    assert!(title.right() < more.left());
    let mic = widget(&h, "Ghi âm");
    let extra = widget(&h, "Thêm");
    assert!(extra.right() < mic.left());
    h.preview
        .as_ref()
        .unwrap()
        .save("responsive-popout-large-text", h.screen_size);
    h.click(more.center());
    h.settle();
    h.click(h.menu_label("Luôn hiển thị cửa sổ này trên cùng").center());
    assert!(
        h.state
            .popout_always_on_top
            .contains(h.popout_thread.as_ref().unwrap())
    );
    theme::apply_theme(&h.ctx, theme::ThemeMode::Dark);
}

#[test]
fn narrow_header_and_composer_targets_do_not_overlap_and_actions_work() {
    for (width, mode) in [
        (680.0, theme::ThemeMode::Dark),
        (760.0, theme::ThemeMode::Light),
        (960.0, theme::ThemeMode::Dark),
        (1400.0, theme::ThemeMode::Dark),
    ] {
        let mut h = narrow_group(width, mode);
        let mic = widget(&h, "Ghi âm");
        let emoji = widget(&h, "Biểu cảm");
        let mut toolbar = vec![mic, emoji];
        for name in [
            "Nhãn dán",
            "GIF",
            "Gửi ảnh",
            "Gửi tệp",
            "Chụp màn hình",
            "Thêm",
        ] {
            if let Some((_, rect)) = h
                .widgets
                .iter()
                .find(|(label, rect)| label == name && rect.top() > 100.0)
            {
                toolbar.push(*rect);
            }
        }
        for (i, rect) in toolbar.iter().enumerate() {
            assert!(
                rect.left() >= h.panel.right() && rect.right() <= width,
                "toolbar outside chat: {rect:?}"
            );
            for other in &toolbar[i + 1..] {
                assert!(
                    !rect.shrink(0.1).intersects(*other),
                    "overlapping toolbar: {rect:?} {other:?}"
                );
            }
        }
        if width <= 960.0 {
            let more = widget(&h, "Tùy chọn hội thoại");
            let profile = widget(&h, "Thông tin nhóm");
            assert!(!profile.intersects(more));
            let header_title = h
                .text
                .iter()
                .find(|(text, rect)| text.starts_with("Đá banh") && rect.left() > h.panel.right())
                .unwrap()
                .1;
            assert!(header_title.right() < more.left());
            h.click(more.center());
            h.settle();
            h.preview
                .as_ref()
                .unwrap()
                .save(&format!("responsive-header-menu-{width}"), h.screen_size);
            let open = h
                .text
                .iter()
                .find(|(text, _)| text == "Mở cửa sổ riêng")
                .unwrap()
                .1
                .center();
            while h._commands.try_recv().is_ok() {}
            h.click(open);
            assert!(
                std::iter::from_fn(|| h._commands.try_recv().ok())
                    .any(|cmd| matches!(cmd, UiCommand::OpenPopoutThread(_)))
            );
            h.click(pos2(width - 25.0, 300.0));
            h.settle();
        }
        h.preview
            .as_ref()
            .unwrap()
            .save(&format!("responsive-layout-{width}"), h.screen_size);
        h.click(widget(&h, "Biểu cảm").center());
        assert!(h.state.emoji_picker_open || h.state.sticker_picker.open);
        assert!(
            !std::iter::from_fn(|| h._commands.try_recv().ok())
                .any(|cmd| matches!(cmd, UiCommand::StartVoiceRecord(_)))
        );
    }
}
