use super::*;
use zalo_store::{DbMessage, DbReaction};

#[path = "focus_tests.rs"]
mod focus_tests;
#[path = "reaction_picker_tests.rs"]
mod reaction_picker_tests;

fn message(id: i64, text: &str, is_self: bool, count: i32) -> DbMessage {
    DbMessage {
        id,
        msg_id: id.to_string(),
        cli_msg_id: format!("cli-{id}"),
        thread_id: "ui-test-0".into(),
        uid_from: if is_self { "ui-test-self" } else { "peer" }.into(),
        sender_name: "Test peer".into(),
        content_text: text.into(),
        ts: 1_700_000_000_000 + id * 300_000,
        is_self,
        reactions: if count == 0 {
            vec![]
        } else {
            vec![DbReaction {
                uid: "ui-test-self".into(),
                icon: "/-heart".into(),
                count,
                ..Default::default()
            }]
        },
        ..Default::default()
    }
}

impl Harness {
    fn thread_key(&self) -> String {
        let thread = self.state.selected_thread.as_ref().unwrap();
        AppState::thread_map_key(&thread.thread_id, thread.thread_type)
    }

    fn replace_messages(&mut self, messages: Vec<DbMessage>) {
        let key = self.thread_key();
        self.state.messages_by_thread.insert(key.clone(), messages);
        *self
            .state
            .messages_version_by_thread
            .entry(key)
            .or_default() += 1;
        self.settle();
    }

    fn with_messages(messages: Vec<DbMessage>) -> Self {
        let mut h = Self::new(5);
        h.state.mobile_sync_progress = None;
        h.preview = Some(preview::Capture::default());
        h.settle();
        h.click(h.title_center("Chat 00"));
        h.replace_messages(messages);
        h.clear_commands();
        h
    }

    fn hover_bar(&self) -> Rect {
        self.ctx
            .data(|d| {
                d.get_temp::<Option<Rect>>(egui::Id::unique((
                    "chat_hover_bar_rect",
                    self.thread_key(),
                    false,
                )))
                .flatten()
            })
            .expect("hover toolbar must persist")
    }

    fn hover_owner(&self) -> String {
        self.ctx
            .data(|d| {
                d.get_temp::<Option<String>>(egui::Id::unique((
                    "chat_hover_owner_msg_id",
                    self.thread_key(),
                    false,
                )))
                .flatten()
            })
            .expect("hover owner must persist")
    }

    fn hover_message(&mut self, text: &str) -> Rect {
        self.frame(vec![Event::PointerMoved(self.menu_label(text).center())]);
        self.settle();
        self.hover_bar()
    }

    fn palette(&self) -> theme::ZaloPalette {
        theme::resolve_palette(
            self.state.theme,
            self.state.settings.accent_preset,
            self.state.settings.high_contrast_override,
        )
    }

    fn bubble_for(&self, text: &str, is_self: bool) -> Rect {
        let point = self.menu_label(text).center();
        let pal = self.palette();
        self.rects
            .iter()
            .find(|(r, c)| {
                r.contains(point)
                    && *c
                        == if is_self {
                            pal.bubble_self
                        } else {
                            pal.bubble_peer
                        }
            })
            .unwrap()
            .0
    }

    fn reaction_rects(&self) -> Vec<Rect> {
        let pal = self.palette();
        self.rects
            .iter()
            // Sidebar controls can share reaction colors in the light theme.
            .filter(|(r, c)| {
                r.left() >= self.panel.right()
                    && *c == pal.reaction_bg
                    && r.height() >= 24.0
                    && r.height() < 40.0
            })
            .map(|(r, _)| *r)
            .collect()
    }

    fn escape(&mut self) {
        self.frame(vec![Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        self.settle();
    }
}

#[test]
fn message_hover_retains_owner_across_toolbar_popup_and_submenu() {
    let mut h = Harness::with_messages(vec![
        message(1, "Hover target", false, 0),
        message(2, "Another message", true, 0),
    ]);
    let bar = h.hover_message("Hover target");
    let owner = h.hover_owner();
    let first = pos2(bar.left() + 18.0, bar.center().y);
    // The first action is now reaction, and traversing the gap must keep it alive.
    h.frame(vec![Event::PointerMoved(pos2(
        bar.left() - 4.0,
        bar.center().y,
    ))]);
    h.settle();
    h.click(first);
    assert_eq!(h.state.reaction_popover_msg_id.as_deref(), Some("cli-1"));
    h.click(first);
    h.settle();
    let bar = h.hover_bar();
    h.click(pos2(bar.right() - 18.0, bar.center().y));
    h.settle();
    let reply = h.menu_label("Trả lời");
    h.frame(vec![Event::PointerMoved(reply.center())]);
    h.settle();
    assert_eq!(h.hover_owner(), owner);
    h.menu_label("Sao chép văn bản");
    h.frame(vec![Event::PointerMoved(
        h.menu_label("Dịch văn bản").center(),
    )]);
    h.settle();
    assert!(
        h.text.iter().any(|(s, _)| s == "English"),
        "translation submenu must be reachable: {:?}",
        h.text
    );
    h.preview
        .as_ref()
        .unwrap()
        .save("message-submenu-dark", h.screen_size);
    h.frame(vec![Event::PointerMoved(reply.center())]);
    h.settle();
    h.click(h.menu_label("Trả lời").center());
    assert_eq!(
        h.state
            .active_draft()
            .unwrap()
            .reply_to
            .as_ref()
            .unwrap()
            .msg_id,
        "1"
    );
    assert!(
        h._commands.try_recv().is_err(),
        "reply must not send a message"
    );
    h.settle();
    let bar = h.hover_message("Another message");
    h.click(pos2(bar.right() - 18.0, bar.center().y));
    h.settle();
    h.escape();
    assert!(!h.text.iter().any(|(s, _)| s == "Sao chép văn bản"));
}

#[test]
fn message_menu_icons_and_rows_fit_dark_light_and_short_viewports() {
    for (name, mode, size) in [
        (
            "message-menu-dark",
            theme::ThemeMode::Dark,
            vec2(1100.0, 800.0),
        ),
        (
            "message-menu-light",
            theme::ThemeMode::Light,
            vec2(1100.0, 800.0),
        ),
        (
            "message-menu-short",
            theme::ThemeMode::Dark,
            vec2(840.0, 450.0),
        ),
    ] {
        let mut h = Harness::with_messages(vec![message(1, "Menu preview", false, 2)]);
        h.state.theme = mode;
        theme::apply_theme(&h.ctx, mode);
        h.screen_size = size;
        h.settle();
        h.right_click(h.menu_label("Menu preview").center());
        h.preview.as_ref().unwrap().save(name, size);
        let reply = h.menu_label("Trả lời");
        let copy = h.menu_label("Sao chép văn bản");
        assert!((reply.left() - copy.left()).abs() < 1.0);
        assert!(copy.center().y - reply.center().y >= 30.0);
        assert!(reply.left() > 24.0 && copy.right() < size.x);
        if size.y < 500.0 {
            h.frame(vec![
                Event::PointerMoved(copy.center()),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(0.0, -900.0),
                    modifiers: Modifiers::NONE,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                },
            ]);
            h.settle();
            let delete = h.menu_label("Xóa chỉ ở phía tôi");
            assert!(delete.top() >= 0.0 && delete.bottom() < size.y);
            h.preview
                .as_ref()
                .unwrap()
                .save("message-menu-short-scrolled", size);
            h.clear_commands();
            h.click(delete.center());
            assert!(
                matches!(h._commands.try_recv().unwrap(), UiCommand::DeleteMessageForMe { msg, .. } if msg.msg_id == "1")
            );
        }
        h.click(pos2(size.x - 10.0, size.y - 10.0));
        h.settle();
        assert!(!h.text.iter().any(|(s, _)| s == "Sao chép văn bản"));
    }
}

#[test]
fn expanding_list_reflows_both_sides_of_narrow_history() {
    let incoming = "Tin nhắn dài cần xuống dòng để đọc hết nội dung bên phải";
    let outgoing = "Phản hồi cũng phải nằm trọn trong khung tin nhắn";
    for group in [false, true] {
        let mut h = Harness::with_messages(vec![]);
        h.show_nav = true;
        h.show_folders = true;
        h.state.settings.compact_navigation = true;
        h.screen_size = vec2(656.0, 740.0);
        if group {
            h.state.conversations[0].thread_type = thread_type::GROUP;
            h.state.selected_thread = Some(ThreadKey::from_db("ui-test-0", thread_type::GROUP));
        }
        h.replace_messages(vec![
            message(1, incoming, false, 1),
            message(2, outgoing, true, 0),
            message(3, "OK", true, 0),
        ]);
        h.drag_to(76.0);
        let wide_height = h.menu_label(incoming).height();
        h.drag_to(320.0);
        assert!(h.screen_size.x - h.panel.right() < 280.0);
        h.preview.as_ref().unwrap().save("history-expanded-list", h.screen_size);
        for (text, sent) in [(incoming, false), (outgoing, true), ("OK", true)] {
            let bubble = h.bubble_for(text, sent);
            assert!(bubble.left() >= h.panel.right() && bubble.right() <= h.screen_size.x - 8.0,
                "{text}: {bubble:?}, panel {:?}", h.panel);
            assert!(bubble.expand(1.0).contains_rect(h.menu_label(text)));
        }
        assert!(h.menu_label(incoming).height() > wide_height);
        assert!(h.bubble_for(incoming, false).contains_rect(h.reaction_rects()[0]));
    }
}

#[test]
fn reaction_footer_stays_inside_both_bubbles_and_keeps_toggle_and_details() {
    for (name, mode, size) in [
        (
            "message-reactions-dark",
            theme::ThemeMode::Dark,
            vec2(1100.0, 800.0),
        ),
        (
            "message-reactions-light",
            theme::ThemeMode::Light,
            vec2(1100.0, 800.0),
        ),
        (
            "message-reactions-narrow",
            theme::ThemeMode::Dark,
            vec2(740.0, 800.0),
        ),
    ] {
        let mut h = Harness::with_messages(vec![
            message(1, "Incoming hello", false, 2),
            message(2, "OK", true, 3),
        ]);
        h.state.theme = mode;
        theme::apply_theme(&h.ctx, mode);
        h.screen_size = size;
        h.settle();
        let incoming = h.bubble_for("Incoming hello", false);
        let outgoing = h.bubble_for("OK", true);
        let pills = h.reaction_rects();
        assert_eq!(pills.len(), 2);
        for (bubble, pill) in [incoming, outgoing].into_iter().zip(pills.iter()) {
            assert!(
                bubble.contains_rect(*pill),
                "reaction must be inside bubble: {bubble:?}, {pill:?}"
            );
            assert!(pill.left() - bubble.left() <= 14.0);
            assert!(bubble.bottom() - pill.bottom() <= 10.0);
        }
        h.preview.as_ref().unwrap().save(name, size);
        h.clear_commands();
        h.click(pos2(pills[0].left() + 12.0, pills[0].center().y));
        assert!(
            matches!(h._commands.try_recv().unwrap(), UiCommand::AddReaction { msg, icon, .. } if msg.msg_id == "1" && icon.is_empty())
        );
        h.click(pos2(pills[1].right() - 8.0, pills[1].center().y));
        assert!(
            matches!(&h.state.modal, ModalKind::ReactionDetails { msg_id, .. } if msg_id == "2")
        );
    }
}

#[test]
fn outgoing_bubble_remeasures_when_reactions_change() {
    let mut h = Harness::with_messages(vec![message(1, "OK", true, 0)]);
    let old_width = h.bubble_for("OK", true).width();
    let mut msg = message(1, "OK", true, 99);
    for icon in ["/-strong", ":>", ":((", ":o"] {
        msg.reactions.push(DbReaction {
            uid: "peer".into(),
            icon: icon.into(),
            count: 2,
            ..Default::default()
        });
    }
    h.replace_messages(vec![msg]);
    let bubble = h.bubble_for("OK", true);
    assert!(bubble.width() > old_width + 20.0);
    for pill in h.reaction_rects() {
        assert!(bubble.contains_rect(pill));
    }
    h.preview
        .as_ref()
        .unwrap()
        .save("message-reactions-many", h.screen_size);
    h.replace_messages(vec![message(1, "OK", true, 0)]);
    assert!((h.bubble_for("OK", true).width() - old_width).abs() < 1.0);
}

#[test]
fn photo_and_album_reactions_share_the_media_bubble_footer() {
    for (name, is_self, count) in [
        ("message-photo-peer", false, 1),
        ("message-photo-self", true, 1),
        ("message-album-peer", false, 2),
        ("message-album-self", true, 2),
    ] {
        let messages = (1..=count)
            .map(|id| {
                let mut msg = message(id, "", is_self, id as i32);
                msg.msg_type = "chat.photo".into();
                msg.ts = 1_700_000_000_000 + id * 1000;
                msg.content_json = serde_json::json!({
                    "href": format!("https://example.invalid/{id}.jpg"),
                    "width": 180, "height": 120,
                    "params": serde_json::json!({
                        "groupLayoutId": if count > 1 { -42 } else { 0 },
                        "totalImageInGroup": count,
                    }).to_string(),
                })
                .to_string();
                msg
            })
            .collect();
        let h = Harness::with_messages(messages);
        let pal = h.palette();
        let fill = if is_self {
            pal.bubble_self
        } else {
            pal.bubble_peer
        };
        let pills = h.reaction_rects();
        assert_eq!(pills.len(), 1, "album reactions must be aggregated");
        let pill = pills[0];
        let bubble = h
            .rects
            .iter()
            .find(|(r, c)| *c == fill && r.contains_rect(pill))
            .expect("media reaction inside frame")
            .0;
        assert!(pill.left() - bubble.left() <= 14.0);
        assert!(bubble.bottom() - pill.bottom() <= 14.0);
        h.preview.as_ref().unwrap().save(name, h.screen_size);
    }
}

#[test]
fn large_text_and_many_reactions_wrap_without_leaving_the_bubble() {
    let mut msg = message(1, "Text with many reactions", false, 25);
    for icon in ["/-strong", ":>", ":((", ":o", ":-h", "🎉", "🙏"] {
        msg.reactions.push(DbReaction {
            uid: "peer".into(),
            icon: icon.into(),
            count: 12,
            ..Default::default()
        });
    }
    let mut h = Harness::with_messages(vec![msg]);
    h.screen_size = vec2(800.0, 800.0);
    theme::apply_theme_with_scale(&h.ctx, theme::ThemeMode::Dark, theme::FONT_SCALE_MAX);
    h.settle();
    let bubble = h.bubble_for("Text with many reactions", false);
    let pills = h.reaction_rects();
    assert!(pills.len() >= 6);
    for pill in &pills {
        assert!(bubble.contains_rect(*pill));
    }
    assert!(
        pills.last().unwrap().top() > pills[0].top(),
        "many reactions should wrap"
    );
    h.preview
        .as_ref()
        .unwrap()
        .save("message-reactions-large-text", h.screen_size);
    theme::apply_theme(&h.ctx, theme::ThemeMode::Dark);
}
