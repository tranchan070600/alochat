use super::*;

fn widget(h: &Harness, label: &str) -> Rect {
    h.widgets
        .iter()
        .find(|(name, _)| name == label)
        .unwrap_or_else(|| panic!("missing {label}: {:?}", h.widgets))
        .1
}

fn folder_ui() -> Harness {
    let mut h = Harness::new(8);
    h.show_nav = true;
    h.show_folders = true;
    h.screen_size = vec2(1100.0, 800.0);
    h.preview = Some(preview::Capture::default());
    h.state.mobile_sync_progress = None;
    h.state.settings.sticker_suggestions_enabled = false;
    h.state.settings.archived_chat_status = true;
    h.state.labels = vec![
        ConversationLabel {
            id: "1".into(),
            text: "Công việc".into(),
            color: "#00897B".into(),
            ..Default::default()
        },
        ConversationLabel {
            id: "2".into(),
            text: "Gia đình".into(),
            color: "#E53935".into(),
            ..Default::default()
        },
        ConversationLabel {
            id: "3".into(),
            text: "Dự án có tên rất dài để kiểm tra".into(),
            color: "#8E24AA".into(),
            ..Default::default()
        },
    ];
    for (i, conv) in h.state.conversations.iter_mut().enumerate() {
        conv.labels_json = if i % 2 == 0 { "[\"1\"]" } else { "[\"2\"]" }.into();
    }
    h.state.conversations[2].is_archived = true;
    h.state.conversations[4].is_hidden = true;
    h.state.selected_thread = Some(ThreadKey::user("ui-test-1"));
    h.state.active_draft_mut().unwrap().text = "Preserve folder draft".into();
    h.settle();
    h
}

#[test]
fn folded_navigation_toggles_without_losing_folder_chat_or_draft() {
    let mut h = folder_ui();
    h.preview.as_ref().unwrap().save("navigation-initial",h.screen_size);
    h.click(widget(&h, "Thư mục: Công việc").center());
    h.settle();
    assert_eq!(h.state.selected_label_ids,["1"], "initial folder click");
    let original_left = h.panel.left();
    let selected = h.state.selected_thread.clone();
    h.clear_commands();
    h.click(widget(&h, "Thu gọn thanh bên").center());
    h.settle();
    h.preview.as_ref().unwrap().save("navigation-merged-dark",h.screen_size);
    assert!(h.state.settings.compact_navigation);
    assert!(h.panel.left() < original_left - 40.0);
    assert_eq!(h.state.selected_thread, selected);
    assert_eq!(h.state.selected_label_ids, ["1"]);
    assert_eq!(h.state.active_draft().unwrap().text, "Preserve folder draft");
    assert_eq!(h.widgets.iter().filter(|(name,_)| name == "Tất cả thư mục").count(), 1);
    for hidden in ["Tin nhắn", "Danh bạ", "Công việc", "Cloud", "Công cụ", "Giao diện", "Cài đặt", "Quản lý thư mục"] {
        assert!(!h.widgets.iter().any(|(name,_)| name == hidden), "visible menu in merged rail: {hidden}");
    }
    let avatar = widget(&h,"AloChat");
    let all = widget(&h,"Tất cả thư mục");
    assert!(all.top() > avatar.bottom());
    assert!((all.center().x - avatar.center().x).abs() < 2.0);
    assert!(widget(&h,"Mở rộng thanh bên").bottom() < all.top());
    let commands:Vec<_>=std::iter::from_fn(|| h._commands.try_recv().ok()).collect();
    assert_eq!(commands.iter().filter(|c| matches!(c,UiCommand::UpdateSettings(s) if s.compact_navigation)).count(),1);
    assert!(!commands.iter().any(|c| matches!(c,UiCommand::SendMessage{..})));
    h.click(widget(&h,"Thư mục: Gia đình").center());
    h.settle();
    assert_eq!(h.state.selected_label_ids,["2"]);
    assert!(list_has(&h,"Chat 01"));
    assert!(!list_has(&h,"Chat 00"));
    h.preview.as_ref().unwrap().save("navigation-merged-dark",h.screen_size);
    h.click(widget(&h,"Mở rộng thanh bên").center());
    h.settle();
    assert!(!h.state.settings.compact_navigation);
    assert!((h.panel.left()-original_left).abs()<2.0);
    widget(&h,"Tin nhắn");
    widget(&h,"Quản lý thư mục");
    assert_eq!(h.state.selected_label_ids,["2"]);
    assert_eq!(h.state.selected_thread,selected);
    assert_eq!(h.state.active_draft().unwrap().text,"Preserve folder draft");
    h.preview.as_ref().unwrap().save("navigation-expanded-dark",h.screen_size);
}

#[test]
fn folded_navigation_keeps_reordering_and_short_scaled_folder_scroll() {
    let mut h=folder_ui();
    h.state.settings.compact_navigation=true;
    h.settle();
    let source=widget(&h,"Thư mục: Công việc");
    let target=widget(&h,"Thư mục: Gia đình");
    h.clear_commands();
    h.drag_row(source.center(),pos2(target.center().x,target.bottom()-3.0));
    assert_eq!(folder_order(&h),["2","1","3"]);
    assert!(std::iter::from_fn(||h._commands.try_recv().ok()).any(|c|matches!(c,UiCommand::ReorderConversationLabelsV2(_))));
    h.screen_size=vec2(760.0,420.0);
    theme::apply_theme_with_scale(&h.ctx,theme::ThemeMode::Light,1.5);
    h.state.theme=theme::ThemeMode::Light;
    h.frame(vec![Event::PointerMoved(pos2(750.0,410.0))]);
    h.settle();
    let expand=widget(&h,"Mở rộng thanh bên");
    assert!(expand.top()>=0.0 && expand.bottom()<h.screen_size.y);
    h.preview.as_ref().unwrap().save("navigation-merged-short-scaled",h.screen_size);
    let scroll_point=widget(&h,"Thư mục: Gia đình").center();
    h.frame(vec![Event::PointerMoved(scroll_point),Event::MouseWheel {
        unit:egui::MouseWheelUnit::Point,delta:vec2(0.0,-1000.0),modifiers:Modifiers::NONE,
        phase:egui::TouchPhase::Move,source:egui::MouseWheelSource::Wheel,
    }]);
    h.settle();
    let last=widget(&h,"Thư mục: Dự án có tên rất dài để kiểm tra");
    assert!(last.bottom()<h.screen_size.y);
    h.click(last.center());
    h.settle();
    assert_eq!(h.state.selected_label_ids,["3"]);
    h.click(widget(&h,"Mở rộng thanh bên").center());
    h.settle();
    assert!(!h.state.settings.compact_navigation);
    assert_eq!(h.state.active_draft().unwrap().text,"Preserve folder draft");
}

#[test]
fn folded_navigation_expands_from_the_keyboard() {
    let mut h = folder_ui();
    h.state.settings.compact_navigation = true;
    h.settle();
    h.click(widget(&h,"Tất cả thư mục").center());
    h.settle();
    for pressed in [true,false] {
        h.frame(vec![Event::Key {
            key:egui::Key::Tab, physical_key:None, pressed, repeat:false,
            modifiers:Modifiers { shift:true, ..Modifiers::NONE },
        }]);
    }
    h.settle();
    key(&mut h,egui::Key::Enter);
    assert!(!h.state.settings.compact_navigation);
    assert_eq!(h.state.active_draft().unwrap().text,"Preserve folder draft");
}

fn list_has(h: &Harness, name: &str) -> bool {
    h.text
        .iter()
        .any(|(text, rect)| text == name && h.panel.contains(rect.center()))
}

fn key(h: &mut Harness, key: egui::Key) {
    for pressed in [true, false] {
        h.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
    }
    h.settle();
}

#[test]
fn folders_filter_all_partitions_preserve_chat_and_sync_membership() {
    let mut h = folder_ui();
    h.state.conv_filter = ConvFilter::Other;
    h.state.conv_search = "no results".into();
    h.state.global_search_query = "no results".into();
    h.settle();
    h.click(widget(&h, "Thư mục: Công việc").center());
    h.settle();
    assert!(h.state.conv_search.is_empty() && h.state.global_search_query.is_empty());
    assert_eq!(h.state.selected_label_ids, ["1"]);
    for name in ["Chat 00", "Chat 02", "Chat 06"] {
        assert!(list_has(&h, name), "{name}");
    }
    for name in ["Chat 01", "Chat 04", "Chat 07"] {
        assert!(!list_has(&h, name), "{name}");
    }
    assert_eq!(h.state.selected_thread, Some(ThreadKey::user("ui-test-1")));
    assert_eq!(
        h.state.active_draft().unwrap().text,
        "Preserve folder draft"
    );
    h.preview
        .as_ref()
        .unwrap()
        .save("folders-dark-selected", h.screen_size);

    // A classification assignment update immediately changes the same folder.
    h.state.conversations[3].labels_json = "[\"1\",\"2\"]".into();
    h.settle();
    assert!(list_has(&h, "Chat 03"));
    h.click(widget(&h, "Tất cả thư mục").center());
    h.settle();
    assert!(h.state.selected_label_ids.is_empty());
    assert!(list_has(&h, "Chat 02") && list_has(&h, "Chat 07"));
    assert!(!list_has(&h, "Chat 04"));
}

#[test]
fn folders_reselection_and_keyboard_keep_list_navigation() {
    let mut h = folder_ui();
    for i in 8..40 {
        let mut conv = h.state.conversations[0].clone();
        conv.thread_id = format!("ui-test-{i}");
        conv.title = format!("Chat {i:02}");
        h.state.conversations.push(conv);
    }
    h.settle();
    h.click(widget(&h, "Thư mục: Công việc").center());
    h.settle();
    h.scroll_down();
    h.click(widget(&h, "Thư mục: Công việc").center());
    h.settle();
    assert!(h.top_button.is_none());
    assert!(list_has(&h, "Chat 00"));
    h.clear_commands();
    key(&mut h, egui::Key::Tab);
    key(&mut h, egui::Key::Enter);
    assert_eq!(h.state.selected_label_ids, ["2"]);
    assert!(
        !std::iter::from_fn(|| h._commands.try_recv().ok())
            .any(|cmd| matches!(cmd, UiCommand::SendMessage { .. }))
    );
    assert_eq!(
        h.state.active_draft().unwrap().text,
        "Preserve folder draft"
    );
    h.click(h.active_nav_button.unwrap());
    h.settle();
    assert!(h.state.selected_label_ids.is_empty());
    assert!(h.state.conv_filter == ConvFilter::Priority);
}

#[test]
fn folders_many_labels_scroll_independently_with_fixed_controls() {
    let mut h = folder_ui();
    h.screen_size = vec2(900.0, 520.0);
    h.state.labels = (0..24)
        .map(|i| ConversationLabel {
            id: (i + 10).to_string(),
            text: format!("Folder {i:02}"),
            color: "#00897B".into(),
            ..Default::default()
        })
        .collect();
    h.settle();
    let all = widget(&h, "Tất cả thư mục");
    let manage = widget(&h, "Quản lý thư mục");
    assert!(manage.bottom() <= h.screen_size.y);
    h.frame(vec![
        Event::PointerMoved(pos2(all.center().x, 200.0)),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -1800.0),
            modifiers: Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
        },
    ]);
    h.settle();
    assert_eq!(widget(&h, "Tất cả thư mục"), all);
    assert_eq!(widget(&h, "Quản lý thư mục"), manage);
    assert!(
        h.top_button.is_none(),
        "folder scrolling must not scroll conversations"
    );
    let last = widget(&h, "Thư mục: Folder 23");
    assert!(last.top() >= all.bottom() && last.bottom() <= manage.top());
    h.click(last.center());
    h.settle();
    assert_eq!(h.state.selected_label_ids, ["33"]);
    h.preview
        .as_ref()
        .unwrap()
        .save("folders-many-short", h.screen_size);
}

#[test]
fn folders_narrow_and_avatar_modes_keep_targets_separate() {
    for (width, mode, scale) in [
        (680.0, theme::ThemeMode::Dark, 1.0),
        (900.0, theme::ThemeMode::Light, theme::FONT_SCALE_MAX),
        (1200.0, theme::ThemeMode::Light, 1.0),
    ] {
        let mut h = folder_ui();
        h.screen_size = vec2(width, 680.0);
        h.state.theme = mode;
        theme::apply_theme_with_scale(&h.ctx, mode, scale);
        h.settle();
        let folder = widget(&h, "Thư mục: Công việc");
        assert!(folder.right() <= h.panel.left());
        assert!((h.panel.width() - 344.0).abs() < 1.0);
        let mic = widget(&h, "Ghi âm");
        assert!(mic.right() <= width);
        if let Some((_, more)) = h.widgets.iter().find(|(name, _)| name == "Thêm") {
            assert!(!mic.intersects(*more));
            assert!(more.left() >= h.panel.right());
        }
        h.preview
            .as_ref()
            .unwrap()
            .save(&format!("folders-layout-{width}"), h.screen_size);
        h.drag_to(80.0);
        assert!((h.panel.width() - 76.0).abs() < 1.0);
        h.click(widget(&h, "Thư mục: Gia đình").center());
        h.settle();
        assert_eq!(h.state.selected_label_ids, ["2"]);
        assert!((h.panel.width() - 76.0).abs() < 1.0);
        h.preview
            .as_ref()
            .unwrap()
            .save(&format!("folders-avatar-{width}"), h.screen_size);
        // Deleted labels must not leave an invisible filter in avatar mode.
        h.state.labels.retain(|label| label.id != "2");
        h.settle();
        assert!(h.state.selected_label_ids.is_empty());
        assert!(h.state.selected_label_filter.is_none());
        assert_eq!(
            h.state.active_draft().unwrap().text,
            "Preserve folder draft"
        );
        theme::apply_theme(&h.ctx, theme::ThemeMode::Dark);
    }
}

#[test]
fn folders_management_uses_existing_create_and_edit_commands() {
    let mut h = folder_ui();
    h.show_modals = true;
    h.state.labels.clear();
    h.settle();
    h.click(widget(&h, "Quản lý thư mục").center());
    h.settle();
    assert!(matches!(h.state.modal, ModalKind::LabelManager { .. }));
    h.click(h.menu_label("Tên thẻ phân loại...").center());
    h.frame(vec![Event::Text("Khách hàng".into())]);
    h.settle();
    h.clear_commands();
    h.click(widget(&h, "Thêm thẻ").center());
    let commands: Vec<_> = std::iter::from_fn(|| h._commands.try_recv().ok()).collect();
    assert!(
        commands.iter().any(
            |cmd| matches!(cmd, UiCommand::AddConversationLabelV2 { text, add, .. }
        if text == "Khách hàng" && add.is_empty())
        ),
        "{commands:?}"
    );
    // Simulate the existing labels-loaded event following a successful save.
    h.state.labels.push(ConversationLabel {
        id: "123".into(),
        text: "Khách hàng".into(),
        color: "#0068FF".into(),
        ..Default::default()
    });
    h.settle();
    h.click(h.menu_label("Sửa").center());
    h.settle();
    if let ModalKind::LabelManager {
        editing_id,
        name_input,
        ..
    } = &mut h.state.modal
    {
        assert_eq!(editing_id.as_deref(), Some("123"));
        *name_input = "Khách hàng mới".into();
    } else {
        panic!("expected label manager");
    }
    h.settle();
    h.clear_commands();
    h.click(widget(&h, "Cập nhật").center());
    let commands: Vec<_> = std::iter::from_fn(|| h._commands.try_recv().ok()).collect();
    assert!(
        commands.iter().any(
            |cmd| matches!(cmd, UiCommand::UpdateConversationLabelV2 { id, text, add, remove, .. }
        if id == "123" && text == "Khách hàng mới" && add.is_empty() && remove.is_empty())
        ),
        "{commands:?}"
    );
    h.click(widget(&h, "Đóng").center());
    h.settle();
    widget(&h, "Thư mục: Khách hàng");
}

#[test]
fn folders_reflect_multiple_label_selection_order_and_english_controls() {
    let mut h = folder_ui();
    h.state.settings.ui_language = "en".into();
    h.state.selected_label_ids = vec!["1".into(), "2".into()];
    h.state.selected_label_filter = None;
    h.state.labels.swap(0, 1);
    h.settle();
    let work = widget(&h, "Folder: Công việc");
    let family = widget(&h, "Folder: Gia đình");
    assert!(family.top() < work.top());
    let pal = theme::resolve_palette(
        h.state.theme,
        h.state.settings.accent_preset,
        h.state.settings.high_contrast_override,
    );
    for rect in [work, family] {
        assert!(
            h.rects
                .iter()
                .any(|(painted, fill)| *painted == rect && *fill == pal.selected_bg)
        );
    }
    widget(&h, "All folders");
    widget(&h, "Manage folders");
    h.click(work.center());
    h.settle();
    assert_eq!(h.state.selected_label_ids, ["1"]);
    assert_eq!(h.state.selected_label_filter.as_deref(), Some("1"));
    h.preview
        .as_ref()
        .unwrap()
        .save("folders-english", h.screen_size);
}

fn folder_order(h: &Harness) -> Vec<&str> {
    h.state
        .labels
        .iter()
        .map(|label| label.id.as_str())
        .collect()
}

fn reorder_commands(h: &mut Harness) -> Vec<Vec<(i64, i32)>> {
    std::iter::from_fn(|| h._commands.try_recv().ok())
        .filter_map(|command| match command {
            UiCommand::ReorderConversationLabelsV2(order) => Some(order),
            other => {
                assert!(!matches!(other, UiCommand::SendMessage { .. }));
                None
            }
        })
        .collect()
}

#[test]
fn folders_drag_both_directions_saves_order_without_changing_selection() {
    for width in [680.0, 1100.0] {
        let mut h = folder_ui();
        h.screen_size.x = width;
        h.click(widget(&h, "Thư mục: Gia đình").center());
        h.settle();
        h.clear_commands();
        let first = widget(&h, "Thư mục: Công việc");
        let last = widget(&h, "Thư mục: Dự án có tên rất dài để kiểm tra");
        h.drag_row(first.center(), pos2(last.center().x, last.bottom() - 5.0));
        assert_eq!(folder_order(&h), ["2", "3", "1"]);
        assert_eq!(reorder_commands(&mut h), [vec![(2, 0), (3, 1), (1, 2)]]);
        assert_eq!(
            h.state
                .labels
                .iter()
                .map(|label| label.offset)
                .collect::<Vec<_>>(),
            [0, 1, 2]
        );
        let work = widget(&h, "Thư mục: Công việc");
        let family = widget(&h, "Thư mục: Gia đình");
        h.drag_row(work.center(), pos2(family.center().x, family.top() + 5.0));
        assert_eq!(folder_order(&h), ["1", "2", "3"]);
        assert_eq!(reorder_commands(&mut h), [vec![(1, 0), (2, 1), (3, 2)]]);
        assert_eq!(h.state.selected_label_ids, ["2"]);
        assert_eq!(h.state.selected_thread, Some(ThreadKey::user("ui-test-1")));
        assert_eq!(
            h.state.active_draft().unwrap().text,
            "Preserve folder draft"
        );
        h.preview
            .as_ref()
            .unwrap()
            .save(&format!("folders-reordered-{width}"), h.screen_size);
    }
}

#[test]
fn folders_drag_cancel_fixed_controls_and_noop_do_not_save() {
    let mut h = folder_ui();
    let first = widget(&h, "Thư mục: Công việc");
    let second = widget(&h, "Thư mục: Gia đình");
    for end in [
        pos2(first.center().x, first.bottom() - 3.0),
        pos2(second.center().x, second.top() + 3.0),
        widget(&h, "Tất cả thư mục").center(),
        widget(&h, "Quản lý thư mục").center(),
        pos2(h.screen_size.x - 10.0, 300.0),
    ] {
        h.clear_commands();
        h.drag_row(first.center(), end);
        assert_eq!(folder_order(&h), ["1", "2", "3"]);
        assert!(reorder_commands(&mut h).is_empty());
        assert!(h.state.selected_label_ids.is_empty());
    }
    h.frame(vec![Event::PointerMoved(first.center())]);
    h.frame(vec![Event::PointerButton {
        pos: first.center(),
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    }]);
    h.frame(vec![Event::PointerMoved(second.center())]);
    key(&mut h, egui::Key::Escape);
    h.frame(vec![Event::PointerButton {
        pos: second.center(),
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }]);
    h.settle();
    assert_eq!(folder_order(&h), ["1", "2", "3"]);
    assert!(reorder_commands(&mut h).is_empty());

    // Right-button dragging must not reorder a folder.
    h.frame(vec![Event::PointerMoved(first.center())]);
    h.frame(vec![Event::PointerButton {
        pos: first.center(),
        button: PointerButton::Secondary,
        pressed: true,
        modifiers: Modifiers::NONE,
    }]);
    h.frame(vec![Event::PointerMoved(second.center())]);
    h.frame(vec![Event::PointerButton {
        pos: second.center(),
        button: PointerButton::Secondary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }]);
    h.settle();
    assert_eq!(folder_order(&h), ["1", "2", "3"]);
    assert!(reorder_commands(&mut h).is_empty());
}

#[test]
fn folders_names_wrap_and_remain_visible_at_every_width() {
    for (width, mode, scale) in [
        (680.0, theme::ThemeMode::Dark, 1.0),
        (850.0, theme::ThemeMode::Light, 1.0),
        (1100.0, theme::ThemeMode::Dark, theme::FONT_SCALE_MAX),
    ] {
        let mut h = folder_ui();
        h.screen_size = vec2(width, 800.0);
        h.state.theme = mode;
        h.state.labels[0].text = "Heineken3333".into();
        h.state.labels[1].text = "CÔNG TY CỔ PHẦN".into();
        theme::apply_theme_with_scale(&h.ctx, mode, scale);
        h.settle();
        let all = widget(&h, "Tất cả thư mục");
        let manage = widget(&h, "Quản lý thư mục");
        let send = widget(&h, "Gửi");
        let editor = h
            .widgets
            .iter()
            .find(|(name, _)| name.starts_with("Nhập tin nhắn tới "))
            .unwrap()
            .1;
        assert!(
            send.right() <= width && send.left() >= editor.right(),
            "send target clipped or overlapping at {width}: {send:?}, editor={editor:?}"
        );
        let mut previous_bottom = all.bottom();
        for name in [
            "Heineken3333",
            "CÔNG TY CỔ PHẦN",
            "Dự án có tên rất dài để kiểm tra",
        ] {
            let row = widget(&h, &format!("Thư mục: {name}"));
            let text = h
                .text
                .iter()
                .find(|(painted, rect)| painted == name && row.intersects(*rect))
                .expect("visible folder name")
                .1;
            assert!(row.contains_rect(text), "{width}: {name} {row:?} {text:?}");
            assert!(
                text.height() > theme::scaled_size(11.5) * 1.5,
                "long name must wrap: {name}"
            );
            assert!((text.center().x - row.center().x).abs() < 1.0);
            assert!(row.top() >= previous_bottom && row.bottom() < manage.top());
            assert!(text.top() >= row.top() + 33.0);
            previous_bottom = row.bottom();
        }
        h.preview
            .as_ref()
            .unwrap()
            .save(&format!("folders-wrapped-{width}"), h.screen_size);
        theme::apply_theme(&h.ctx, theme::ThemeMode::Dark);
    }
}

#[test]
fn folders_drag_edge_scrolls_without_scrolling_chats() {
    let mut h = folder_ui();
    h.screen_size = vec2(850.0, 520.0);
    h.state.labels = (0..24)
        .map(|i| ConversationLabel {
            id: (i + 10).to_string(),
            text: format!("Folder {i:02}"),
            ..Default::default()
        })
        .collect();
    h.settle();
    h.clear_commands();
    let all = widget(&h, "Tất cả thư mục");
    let manage = widget(&h, "Quản lý thư mục");
    let first = widget(&h, "Thư mục: Folder 00");
    let edge = pos2(first.center().x, manage.top() - 12.0);
    h.frame(vec![Event::PointerMoved(first.center())]);
    h.frame(vec![Event::PointerButton {
        pos: first.center(),
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    }]);
    h.frame(vec![Event::PointerMoved(edge)]);
    for _ in 0..200 {
        h.frame(vec![Event::PointerMoved(edge)]);
    }
    let last = widget(&h, "Thư mục: Folder 23");
    assert!(
        last.bottom() <= manage.top() && last.top() >= all.bottom(),
        "last folder visible after drag autoscroll: {last:?}"
    );
    h.preview
        .as_ref()
        .unwrap()
        .save("folders-drag-insertion", h.screen_size);
    let end = pos2(last.center().x, last.bottom() - 4.0);
    h.frame(vec![Event::PointerMoved(end)]);
    h.frame(vec![Event::PointerButton {
        pos: end,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }]);
    h.settle();
    assert_eq!(h.state.labels.last().unwrap().id, "10");
    assert_eq!(reorder_commands(&mut h).len(), 1);
    assert_eq!(widget(&h, "Tất cả thư mục"), all);
    assert_eq!(widget(&h, "Quản lý thư mục"), manage);
    assert!(h.top_button.is_none());
}
