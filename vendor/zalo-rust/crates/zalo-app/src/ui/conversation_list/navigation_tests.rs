use super::*;

fn assert_only_draft_persistence(h: &mut Harness, expected_text: &str) {
    while let Ok(command) = h._commands.try_recv() {
        match command {
            UiCommand::PersistDraftRich { thread, text, .. } => {
                assert_eq!(thread, ThreadKey::user("ui-test-0"));
                assert_eq!(text, expected_text);
            }
            command => panic!("reselection must not reload or send a chat: {command:?}"),
        }
    }
}

#[test]
fn reselecting_messages_tab_returns_to_top_and_preserves_chat_in_both_layouts() {
    for compact in [false, true] {
        let mut h = Harness::new(40);
        h.show_nav = true;
        h.state.settings.sticker_suggestions_enabled = false;
        h.settle();
        h.click(h.title_center("Chat 00"));
        h.frame(vec![Event::Text("preserved draft".into())]);
        h.state.previous_messages_thread = Some(ThreadKey::user("ui-test-1"));
        if compact {
            h.drag_to(80.0);
        }
        h.scroll_down();
        let tab = h.active_nav_button.expect("active Messages tab");
        while h._commands.try_recv().is_ok() {}
        h.click(tab);
        h.settle();
        assert!(h.top_button.is_none());
        assert_eq!(h.state.selected_thread, Some(ThreadKey::user("ui-test-0")));
        assert_eq!(
            h.state.previous_messages_thread,
            Some(ThreadKey::user("ui-test-1"))
        );
        assert_eq!(
            h.state.active_draft().map(|d| d.text.as_str()),
            Some("preserved draft")
        );
        assert_only_draft_persistence(&mut h, "preserved draft");
    }
}

#[test]
fn reselecting_each_primary_filter_returns_to_top_without_resetting_draft() {
    for (label, filter, extra, archived) in [
        (
            "Ưu tiên",
            ConvFilter::Priority,
            ConvExtraFilter::None,
            false,
        ),
        ("Khác", ConvFilter::Other, ConvExtraFilter::None, true),
        (
            "Tất cả",
            ConvFilter::Priority,
            ConvExtraFilter::AllCombined,
            false,
        ),
        ("Chưa đọc", ConvFilter::Unread, ConvExtraFilter::None, false),
    ] {
        let mut h = Harness::new(40);
        h.state.settings.sticker_suggestions_enabled = false;
        h.state.settings.archived_chat_status = true;
        h.preview = Some(preview::Capture::default());
        h.state.conv_filter = filter;
        for (index, conversation) in h.state.conversations.iter_mut().enumerate() {
            conversation.unread_count = if archived {
                i32::from(index < 2) * 2
            } else if filter == ConvFilter::Unread {
                3
            } else {
                1
            };
            conversation.is_archived = archived;
        }
        h.ctx
            .data_mut(|d| d.insert_temp(conv_extra_filter_id(), extra));
        h.settle();
        h.click(h.title_center("Chat 00"));
        h.frame(vec![Event::Text("keep this draft".into())]);
        h.scroll_down();
        let tab = h
            .text
            .iter()
            .find(|(text, rect)| text.starts_with(label) && h.panel.contains(rect.center()))
            .expect("filter label")
            .1
            .center();
        while h._commands.try_recv().is_ok() {}
        h.click(tab);
        h.settle();
        assert!(h.top_button.is_none(), "{label} did not scroll to top");
        h.preview
            .as_ref()
            .unwrap()
            .save(&format!("unread-tab-{label}"), h.screen_size);
        h.title_center("Chat 00");
        assert!(h.state.conv_filter == filter);
        assert!(
            h.ctx
                .data(|d| d.get_temp::<ConvExtraFilter>(conv_extra_filter_id()))
                .unwrap_or_default()
                == extra
        );
        assert_eq!(
            h.state.active_draft().map(|d| d.text.as_str()),
            Some("keep this draft")
        );
        assert_eq!(h.state.selected_thread, Some(ThreadKey::user("ui-test-0")));
        assert_only_draft_persistence(&mut h, "keep this draft");
    }
}

#[test]
fn switching_from_cloud_restores_the_previous_chat_instead_of_scrolling_to_top() {
    let mut h = Harness::new(40);
    h.show_nav = true;
    h.settle();
    let messages_tab = h.active_nav_button.expect("Messages tab");
    h.state.nav_tab = NavTab::Cloud;
    h.state.selected_thread = Some(ThreadKey::user(&h.state.self_uid));
    h.state.previous_messages_thread = Some(ThreadKey::user("ui-test-20"));
    h.settle();
    while h._commands.try_recv().is_ok() {}
    h.click(messages_tab);
    h.settle();
    assert!(h.state.nav_tab == NavTab::Messages);
    assert_eq!(h.state.selected_thread, Some(ThreadKey::user("ui-test-20")));
    assert!(h.state.previous_messages_thread.is_none());
    let mut selected = vec![];
    while let Ok(command) = h._commands.try_recv() {
        if let UiCommand::SelectConversation(thread) = command {
            selected.push(thread);
        }
    }
    assert_eq!(selected, vec![ThreadKey::user("ui-test-20")]);
    assert!(
        h.top_button.is_some(),
        "restored chat should remain visible below the top"
    );
    h.title_center("Chat 20");
}
