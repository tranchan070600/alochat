use super::*;
use egui::{Event, Modifiers, PointerButton, pos2, vec2};

#[path = "menu_tests.rs"]
mod menu_tests;
#[path = "density_tests.rs"]
mod density_tests;
#[path = "navigation_tests.rs"]
mod navigation_tests;
#[path = "message_tests.rs"]
mod message_tests;
#[path = "panel_snap_tests.rs"]
mod panel_snap_tests;
#[path = "responsive_tests.rs"]
mod responsive_tests;
#[path = "composer_menu_tests.rs"]
mod composer_menu_tests;
#[path = "composer_height_tests.rs"]
mod composer_height_tests;
#[path = "label_color_tests.rs"]
mod label_color_tests;
#[path = "gif_picker_tests.rs"]
mod gif_picker_tests;
#[path = "sticker_tests.rs"]
mod sticker_tests;
#[path = "folder_tests.rs"]
mod folder_tests;
#[path = "preview.rs"]
mod preview;
#[path = "parity_tests.rs"]
mod parity_tests;

struct Harness {
    ctx: egui::Context,
    state: AppState,
    runtime: RuntimeHandle,
    _commands: tokio::sync::mpsc::UnboundedReceiver<UiCommand>,
    time: f64,
    panel: Rect,
    text: Vec<(String, Rect)>,
    rects: Vec<(Rect, Color32)>,
    top_button: Option<Pos2>,
    show_nav: bool,
    show_folders: bool,
    show_modals: bool,
    active_nav_button: Option<Pos2>,
    screen_size: Vec2,
    preview: Option<preview::Capture>,
    platform_commands: Vec<egui::OutputCommand>,
    popout_thread: Option<ThreadKey>,
    force_second_pass: bool,
    widgets: Vec<(String, Rect)>,
}

impl Harness {
    fn drag_row(&mut self, start: Pos2, end: Pos2) {
        self.frame(vec![Event::PointerMoved(start)]);
        self.frame(vec![Event::PointerButton {
            pos: start,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]);
        for step in 1..=7 {
            self.frame(vec![Event::PointerMoved(
                start.lerp(end, step as f32 / 7.0),
            )]);
        }
        self.frame(vec![Event::PointerButton {
            pos: end,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]);
        self.settle();
    }

    fn new(count: usize) -> Self {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        theme::apply_theme(&ctx, theme::ThemeMode::Dark);
        let mut fonts = egui::FontDefinitions::default();
        let proportional = fonts.families[&FontFamily::Proportional].clone();
        for name in [FONT_BOLD, FONT_SEMIBOLD] {
            fonts
                .families
                .insert(FontFamily::Name(name.into()), proportional.clone());
        }
        ctx.set_fonts(fonts);
        #[cfg(windows)]
        crate::platform::load_vietnamese_fonts(&ctx).expect("native Vietnamese UI fonts");
        let mut state = AppState::new(theme::ThemeMode::Dark);
        state.self_uid = "ui-test-self".into();
        state.auth_phase = AuthPhase::Authenticated;
        state.ws_status = WsConnectionStatus::Connected;
        state.mobile_sync_progress = Some(crate::message_sync::SyncProgress {
            phase: crate::message_sync::SyncPhase::Failed,
            messages: 0,
            conversations: 0,
            detail: "Synthetic long sync status: open the phone application and try synchronization again.".into(),
        });
        state.conversations = (0..count)
            .map(|i| DbConversation {
                thread_id: format!("ui-test-{i}"),
                thread_type: thread_type::USER,
                title: format!("Chat {i:02}"),
                last_msg_preview: "Synthetic preview".into(),
                unread_count: if i == 0 { 7 } else { 0 },
                last_msg_ts: 1_700_000_000_000,
                ..Default::default()
            })
            .collect();
        let (runtime, commands) = RuntimeHandle::for_ui_test();
        Self {
            ctx,
            state,
            runtime,
            _commands: commands,
            time: 0.0,
            panel: Rect::NOTHING,
            text: vec![],
            rects: vec![],
            top_button: None,
            show_nav: false,
            show_folders: false,
            show_modals: false,
            active_nav_button: None,
            screen_size: vec2(1100.0, 800.0),
            preview: None,
            platform_commands: Vec::new(),
            popout_thread: None,
            force_second_pass: false,
            widgets: vec![],
        }
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.05;
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.screen_size)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let mut panel = Rect::NOTHING;
        let mut discarded = false;
        let mut output = self.ctx.run_ui(raw, |ui| {
            if let Some(thread) = &self.popout_thread {
                crate::ui::chat_view::draw_popout_thread(
                    ui,
                    &mut self.state,
                    &self.runtime,
                    thread,
                );
                return;
            }
            if self.show_nav {
                crate::ui::nav_rail::draw(ui, &mut self.state, &self.runtime);
            }
            if self.show_folders {
                folders::draw(ui, &mut self.state, &self.runtime);
            }
            let available = ui.available_rect_before_wrap();
            draw(ui, &mut self.state, &self.runtime);
            // PanelState may intentionally retain the pre-drag size. Measure
            // the space allocated this frame, including while a drag is held.
            panel = Rect::from_min_max(
                available.min,
                pos2(ui.available_rect_before_wrap().left(), available.bottom()),
            );
            crate::ui::chat_view::draw(ui, &mut self.state, &self.runtime);
            if self.show_modals {
                crate::ui::modals::draw(ui, &mut self.state, &self.runtime);
            }
            if self.force_second_pass && !discarded {
                ui.ctx()
                    .request_discard("exercise panel snapping across layout passes");
                discarded = true;
            }
        });
        if self.force_second_pass {
            assert_eq!(output.platform_output.num_completed_passes, 2);
        }
        self.panel = panel;
        self.widgets.clear();
        if let Some(update) = &output.platform_output.accesskit_update {
            for (_, node) in &update.nodes {
                if let (Some(label), Some(bounds)) = (node.label(), node.bounds()) {
                    self.widgets.push((label.to_owned(), Rect::from_min_max(
                        pos2(bounds.x0 as f32, bounds.y0 as f32),
                        pos2(bounds.x1 as f32, bounds.y1 as f32),
                    )));
                }
            }
        }
        self.platform_commands = output.platform_output.commands.clone();
        self.text.clear();
        self.rects.clear();
        self.top_button = None;
        self.active_nav_button = None;
        let pal = theme::resolve_palette(
            self.state.theme,
            self.state.settings.accent_preset,
            self.state.settings.high_contrast_override,
        );
        fn collect(shape: &Shape, text: &mut Vec<(String, Rect)>) {
            match shape {
                Shape::Text(s) => text.push((
                    s.galley.job.text.clone(),
                    s.galley.rect.translate(s.pos.to_vec2()),
                )),
                Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, text)),
                _ => {}
            }
        }
        fn collect_rects(shape: &Shape, rects: &mut Vec<(Rect, Color32)>) {
            match shape {
                Shape::Rect(r) => rects.push((r.rect, r.fill)),
                Shape::Vec(shapes) => shapes.iter().for_each(|s| collect_rects(s, rects)),
                _ => {}
            }
        }
        for shape in &output.shapes {
            collect_rects(&shape.shape, &mut self.rects);
            collect(&shape.shape, &mut self.text);
            if let Shape::Rect(rect) = &shape.shape {
                if self.show_nav
                    && rect.rect.right() <= panel.left()
                    && (rect.rect.width() - 44.0).abs() < 0.1
                    && rect.fill == pal.nav_rail_active
                {
                    self.active_nav_button = Some(rect.rect.center());
                }
            }
            if let Shape::Circle(circle) = &shape.shape {
                if (circle.radius - 18.0).abs() < 0.1
                    && panel.contains(circle.center)
                    && circle.center.y > panel.bottom() - 60.0
                {
                    self.top_button = Some(circle.center);
                }
            }
        }
        if let Some(preview) = &mut self.preview {
            preview.update(&self.ctx, &output, pal.chat_bg);
        }
        output.textures_delta.clear();
    }

    fn settle(&mut self) {
        for _ in 0..8 {
            self.frame(vec![]);
        }
    }

    fn scroll_down(&mut self) {
        self.frame(vec![
            Event::PointerMoved(self.panel.center()),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -1000.0),
                modifiers: Modifiers::NONE,
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
            },
        ]);
        self.settle();
        assert!(
            self.top_button.is_some(),
            "list must be scrolled before reselection"
        );
    }

    fn click(&mut self, pos: Pos2) {
        self.frame(vec![Event::PointerMoved(pos)]);
        self.frame(vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]);
        self.frame(vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]);
    }

    fn drag_to(&mut self, width: f32) {
        let start = pos2(self.panel.right() - 1.0, self.panel.center().y);
        let end = pos2(self.panel.left() + width, start.y);
        self.frame(vec![Event::PointerMoved(start)]);
        self.frame(vec![Event::PointerButton {
            pos: start,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]);
        for step in 1..=5 {
            self.frame(vec![Event::PointerMoved(
                start.lerp(end, step as f32 / 5.0),
            )]);
        }
        self.frame(vec![Event::PointerButton {
            pos: end,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]);
        self.settle();
    }

    fn title_center(&self, title: &str) -> Pos2 {
        self.text
            .iter()
            .find(|(text, rect)| text == title && rect.left() < self.panel.right())
            .unwrap_or_else(|| panic!("missing visible list title {title}"))
            .1
            .center()
    }
}

#[test]
fn panel_keeps_its_width_across_frames_with_long_status_text() {
    let mut h = Harness::new(4);
    h.settle();
    let initial = h.panel.width();
    h.settle();
    assert!(
        (h.panel.width() - initial).abs() < 1.0,
        "panel grows from {initial} to {}",
        h.panel.width()
    );
    h.drag_to(360.0);
    assert!(
        (h.panel.width() - 360.0).abs() < 3.0,
        "resized width: {}",
        h.panel.width()
    );
}

#[test]
fn dragging_list_snaps_between_avatar_and_readable_widths() {
    let mut h = Harness::new(4);
    h.settle();
    h.drag_to(80.0);
    assert!(
        h.panel.width() <= 84.0,
        "collapsed width: {}",
        h.panel.width()
    );
    assert!(
        !h.text
            .iter()
            .any(|(text, rect)| text == "Chat 00" && rect.left() < h.panel.right())
    );
    assert!(
        h.text
            .iter()
            .any(|(text, rect)| text == "7" && rect.left() < h.panel.right()),
        "unread badge missing"
    );
    h.drag_to(100.0);
    assert!(
        (h.panel.width() - 320.0).abs() < 1.0,
        "compact drag must snap to the readable minimum"
    );
    h.drag_to(80.0);
    h.click(pos2(h.panel.center().x, h.panel.top() + 30.0));
    h.settle();
    assert!((h.panel.width() - 344.0).abs() < 1.0);
    h.title_center("Chat 00");
    h.drag_to(360.0);
    assert!(
        (h.panel.width() - 360.0).abs() < 3.0,
        "expanded list must remain resizable"
    );
}

#[test]
fn compact_panel_normalizes_saved_width_and_survives_window_resize() {
    let mut h = Harness::new(4);
    h.preview = Some(preview::Capture::default());
    h.settle();
    let _ = h.ctx.run_ui(egui::RawInput::default(), |ui| {
        let panel_id = ui.make_persistent_id("conv_list");
        ui.ctx().data_mut(|d| {
            d.insert_persisted(
                panel_id,
                egui::containers::panel::PanelState {
                    outer_rect: Rect::from_min_size(Pos2::ZERO, vec2(210.0, 800.0)),
                },
            );
        });
    });
    h.settle();
    assert!(
        (h.panel.width() - 76.0).abs() < 1.0,
        "saved compact width should snap: {}",
        h.panel.width()
    );
    for size in [vec2(1500.0, 900.0), vec2(820.0, 600.0)] {
        h.screen_size = size;
        h.settle();
        assert!((h.panel.width() - 76.0).abs() < 1.0);
    }
    h.preview
        .as_ref()
        .unwrap()
        .save("compact-panel-locked", h.screen_size);
}

#[test]
fn choosing_conversations_focuses_the_composer_and_preserves_each_draft() {
    let mut h = Harness::new(4);
    h.settle();
    h.click(h.title_center("Chat 00"));
    h.frame(vec![Event::Text("first draft".into())]);
    assert_eq!(
        h.state.active_draft().map(|d| d.text.as_str()),
        Some("first draft")
    );
    h.click(h.title_center("Chat 01"));
    h.frame(vec![Event::Text("second draft".into())]);
    assert_eq!(
        h.state.active_draft().map(|d| d.text.as_str()),
        Some("second draft")
    );
    h.click(h.title_center("Chat 00"));
    assert_eq!(
        h.state.active_draft().map(|d| d.text.as_str()),
        Some("first draft")
    );
}

#[test]
fn compact_avatar_click_focuses_input_and_search_can_reopen_the_list() {
    let mut h = Harness::new(4);
    h.settle();
    h.drag_to(80.0);
    let avatar = h
        .text
        .iter()
        .find(|(text, rect)| text == "C0" && h.panel.contains(rect.center()))
        .expect("first synthetic avatar")
        .1
        .center();
    h.click(avatar);
    assert_eq!(h.state.selected_thread, Some(ThreadKey::user("ui-test-0")));
    h.frame(vec![Event::Text("compact draft".into())]);
    assert_eq!(
        h.state.active_draft().map(|d| d.text.as_str()),
        Some("compact draft")
    );
    h.click(pos2(h.panel.center().x, h.panel.top() + 30.0));
    h.settle();
    assert!(h.panel.width() >= 300.0);
    h.frame(vec![Event::Text("find person".into())]);
    assert_eq!(h.state.conv_search, "find person");
    assert_eq!(
        h.state.active_draft().map(|d| d.text.as_str()),
        Some("compact draft")
    );
}

#[test]
fn conversation_focus_request_does_not_steal_focus_back_from_search() {
    let mut h = Harness::new(4);
    h.settle();
    h.click(h.title_center("Chat 00"));
    h.frame(vec![Event::Text("draft".into())]);
    h.click(h.title_center("Tìm kiếm"));
    h.frame(vec![Event::Text("lookup".into())]);
    h.settle();
    assert_eq!(h.state.conv_search, "lookup");
    assert_eq!(
        h.state.active_draft().map(|d| d.text.as_str()),
        Some("draft")
    );
}

#[test]
fn return_to_top_works_in_both_layouts_without_changing_selection() {
    for compact in [false, true] {
        let mut h = Harness::new(40);
        h.settle();
        h.click(h.title_center("Chat 00"));
        h.frame(vec![Event::Text("preserved".into())]);
        if compact {
            h.drag_to(80.0);
        }
        assert!(
            h.top_button.is_none(),
            "top button should be hidden at the top"
        );
        let selection = h.state.selected_thread.clone();
        h.frame(vec![
            Event::PointerMoved(h.panel.center()),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -1000.0),
                modifiers: Modifiers::NONE,
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
            },
        ]);
        h.settle();
        let button = h.top_button.expect("return-to-top button after scrolling");
        h.click(button);
        h.settle();
        assert!(
            h.top_button.is_none(),
            "list did not return to the top (compact={compact})"
        );
        assert_eq!(h.state.selected_thread, selection);
        assert_eq!(
            h.state.active_draft().map(|d| d.text.as_str()),
            Some("preserved")
        );
        if compact {
            assert!(
                h.text
                    .iter()
                    .any(|(text, rect)| text == "7" && h.panel.contains(rect.center()))
            );
        } else {
            h.title_center("Chat 00");
        }
    }
}

#[test]
fn compact_hidden_and_empty_lists_do_not_expand_or_expose_conversations() {
    let mut h = Harness::new(1);
    h.state.conversations[0].is_hidden = true;
    h.state.conv_filter = ConvFilter::Hidden;
    h.state.hidden_pin_md5 = Some("synthetic-pin-hash".into());
    h.settle();
    h.drag_to(80.0);
    assert!(h.panel.width() <= 84.0);
    assert!(!h.text.iter().any(
        |(text, rect)| matches!(text.as_str(), "Chat 00" | "C0" | "7")
            && h.panel.contains(rect.center())
    ));
    h.state.conversations.clear();
    h.state.conv_filter = ConvFilter::Priority;
    h.settle();
    assert!(h.panel.width() <= 84.0);
    assert!(h.top_button.is_none());
}

#[test]
fn dragging_pins_reorders_without_selecting_in_normal_and_compact_lists() {
    for compact in [false, true] {
        let mut h = Harness::new(4);
        for conv in h.state.conversations.iter_mut().take(3) {
            conv.is_pinned = true;
        }
        h.settle();
        if compact {
            h.drag_to(80.0);
        }
        while h._commands.try_recv().is_ok() {}
        let positions: Vec<Pos2> = if compact {
            h.text
                .iter()
                .filter(|(text, rect)| text == "C0" && h.panel.contains(rect.center()))
                .map(|(_, rect)| rect.center())
                .collect()
        } else {
            (0..3)
                .map(|i| h.title_center(&format!("Chat {i:02}")) + vec2(0.0, 10.0))
                .collect()
        };
        h.drag_row(positions[0], positions[2] + vec2(0.0, 15.0));
        let moves: Vec<_> = std::iter::from_fn(|| h._commands.try_recv().ok())
            .filter_map(|command| match command {
                UiCommand::MovePinnedConversation {
                    source,
                    target,
                    before,
                } => Some((source, target, before)),
                UiCommand::SelectConversation(_) => panic!("drag must not select a chat"),
                _ => None,
            })
            .collect();
        assert_eq!(
            moves,
            vec![(
                ThreadKey::user("ui-test-0"),
                ThreadKey::user("ui-test-2"),
                false
            )],
            "compact={compact}"
        );
        assert!(h.state.selected_thread.is_none());
        let db = zalo_store::ZaloDb::open_in_memory().unwrap();
        for conv in &h.state.conversations {
            db.upsert_conversation(conv).unwrap();
        }
        let (source, target, before) = &moves[0];
        db.move_pinned_conversation(
            (&source.thread_id, source.db_type()),
            (&target.thread_id, target.db_type()),
            *before,
        )
        .unwrap();
        h.state.conversations = db.list_conversations().unwrap();
        h.settle();
        assert_eq!(
            h.state
                .conversations
                .iter()
                .map(|c| c.thread_id.as_str())
                .collect::<Vec<_>>(),
            vec!["ui-test-1", "ui-test-2", "ui-test-0", "ui-test-3"]
        );
    }
}

#[test]
fn dragging_pins_to_unpinned_rows_is_ignored() {
    let mut h = Harness::new(4);
    h.state.conversations[0].is_pinned = true;
    h.settle();
    while h._commands.try_recv().is_ok() {}
    h.drag_row(h.title_center("Chat 00"), h.title_center("Chat 02"));
    while let Ok(command) = h._commands.try_recv() {
        assert!(!matches!(
            command,
            UiCommand::MovePinnedConversation { .. } | UiCommand::SelectConversation(_)
        ));
    }
    assert!(h.state.selected_thread.is_none());
}
