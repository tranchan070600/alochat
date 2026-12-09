use super::*;

fn assert_live_layout(h: &Harness) {
    let width = h.panel.width();
    let compact = (width - 76.0).abs() < 1.0;
    assert!(
        compact || (319.5..=440.5).contains(&width),
        "intermediate live width: {width}"
    );
    let title_visible = h.text.iter().any(|(text, rect)| {
        text == "Chat 00" && rect.left() >= h.panel.left() && rect.left() < h.panel.right()
    });
    assert_eq!(
        title_visible, !compact,
        "content must match the rendered mode"
    );
}

fn begin_drag(h: &mut Harness) -> f32 {
    let point = pos2(h.panel.right() - 1.0, 400.0);
    h.frame(vec![Event::PointerMoved(point)]);
    h.frame(vec![Event::PointerButton {
        pos: point,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    }]);
    h.panel.left()
}

fn move_drag(h: &mut Harness, left: f32, width: f32, expected: f32) {
    h.frame(vec![Event::PointerMoved(pos2(left + width, 400.0))]);
    assert_live_layout(h);
    assert!(
        (h.panel.width() - expected).abs() < 1.0,
        "expected {expected}, actual {}",
        h.panel.width()
    );
    for _ in 0..3 {
        h.frame(vec![]);
        assert_live_layout(h);
        assert!(
            (h.panel.width() - expected).abs() < 1.0,
            "held pointer changed the mode"
        );
    }
}

fn release_drag(h: &mut Harness, left: f32, width: f32, expected: f32) {
    h.frame(vec![Event::PointerButton {
        pos: pos2(left + width, 400.0),
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }]);
    assert_live_layout(h);
    h.settle();
    assert!(
        (h.panel.width() - expected).abs() < 1.0,
        "release changed the snapped width"
    );
}

#[test]
fn live_drag_collapses_at_readable_minimum_without_gap_frames() {
    for show_nav in [false, true] {
        let mut h = Harness::new(8);
        h.show_nav = show_nav;
        h.settle();
        h.click(h.title_center("Chat 00"));
        h.frame(vec![Event::Text("Keep my draft".into())]);
        let selected = h.state.selected_thread.clone();
        let left = begin_drag(&mut h);
        for width in [330.0, 320.0] {
            move_drag(&mut h, left, width, width);
        }
        for width in [319.0, 310.0, 270.0, 230.0, 180.0, 80.0] {
            move_drag(&mut h, left, width, 76.0);
        }
        release_drag(&mut h, left, 80.0, 76.0);
        assert_eq!(h.state.selected_thread, selected);
        assert_eq!(h.state.active_draft().unwrap().text, "Keep my draft");
    }
}

#[test]
fn compact_drag_reopens_at_minimum_and_continues_resizing() {
    let mut h = Harness::new(8);
    h.show_nav = true;
    h.settle();
    h.drag_to(80.0);
    let left = begin_drag(&mut h);
    for width in [100.0, 140.0, 220.0, 319.0] {
        move_drag(&mut h, left, width, 320.0);
    }
    move_drag(&mut h, left, 360.0, 360.0);
    move_drag(&mut h, left, 500.0, 440.0);
    release_drag(&mut h, left, 500.0, 440.0);
}

#[test]
fn reversing_a_held_drag_in_the_gap_does_not_stretch_or_oscillate() {
    let mut h = Harness::new(8);
    h.settle();
    let left = begin_drag(&mut h);
    move_drag(&mut h, left, 319.0, 76.0);
    move_drag(&mut h, left, 100.0, 76.0);
    move_drag(&mut h, left, 125.0, 320.0);
    move_drag(&mut h, left, 140.0, 320.0);
    move_drag(&mut h, left, 110.0, 76.0);
    move_drag(&mut h, left, 130.0, 320.0);
    release_drag(&mut h, left, 130.0, 320.0);
    for size in [vec2(820.0, 600.0), vec2(1500.0, 900.0)] {
        h.screen_size = size;
        h.settle();
        assert_live_layout(&h);
        assert!((h.panel.width() - 320.0).abs() < 1.0);
    }
}

#[test]
fn snapping_and_release_survive_a_second_layout_pass() {
    let mut h = Harness::new(8);
    h.force_second_pass = true;
    h.settle();
    let left = begin_drag(&mut h);
    move_drag(&mut h, left, 319.0, 76.0);
    move_drag(&mut h, left, 100.0, 76.0);
    move_drag(&mut h, left, 125.0, 320.0);
    release_drag(&mut h, left, 125.0, 320.0);
}

#[test]
fn restored_narrow_expanded_width_uses_readable_minimum_in_both_themes() {
    for mode in [theme::ThemeMode::Dark, theme::ThemeMode::Light] {
        let mut h = Harness::new(8);
        h.state.theme = mode;
        theme::apply_theme(&h.ctx, mode);
        h.state.mobile_sync_progress = None;
        h.show_nav = true;
        h.preview = Some(preview::Capture::default());
        h.settle();
        let _ = h.ctx.run_ui(egui::RawInput::default(), |ui| {
            let id = ui.make_persistent_id("conv_list");
            ui.ctx().data_mut(|d| {
                d.insert_persisted(
                    id,
                    egui::containers::panel::PanelState {
                        outer_rect: Rect::from_min_size(pos2(64.0, 0.0), vec2(280.0, 800.0)),
                    },
                )
            });
        });
        h.settle();
        assert_live_layout(&h);
        assert!((h.panel.width() - 320.0).abs() < 1.0);
        h.preview.as_ref().unwrap().save(
            if mode == theme::ThemeMode::Dark {
                "snap-minimum-dark"
            } else {
                "snap-minimum-light"
            },
            h.screen_size,
        );
        h.drag_to(80.0);
        h.preview.as_ref().unwrap().save(
            if mode == theme::ThemeMode::Dark {
                "snap-avatar-dark"
            } else {
                "snap-avatar-light"
            },
            h.screen_size,
        );
    }
}
