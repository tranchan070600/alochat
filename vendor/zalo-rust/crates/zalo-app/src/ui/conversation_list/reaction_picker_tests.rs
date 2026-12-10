use super::*;

#[track_caller]
fn strip(h: &Harness) -> Rect {
    h.rects.iter().find(|(r, color)| {
        *color == h.palette().card_bg && r.width() > 240.0 && r.width() < 400.0
            && r.height() >= 38.0 && r.height() < 100.0
            && r.left() >= h.panel.right()
    }).unwrap_or_else(|| panic!("reaction strip missing; open={:?}, cards={:?}",
        h.state.reaction_popover_msg_id,
        h.rects.iter().filter(|(_, c)| *c == h.palette().card_bg).collect::<Vec<_>>())).0
}

fn open(h: &mut Harness) -> Rect {
    let bar = h.hover_message("Repeat reaction");
    h.click(pos2(bar.left() + 18.0, bar.center().y));
    h.settle();
    assert_eq!(h.state.reaction_popover_msg_id.as_deref(), Some("cli-1"));
    strip(h)
}

#[track_caller]
fn expect_reaction(h: &mut Harness) -> String {
    match h._commands.try_recv().expect("one reaction per click") {
        UiCommand::AddReaction { msg, icon, .. } => {
            assert_eq!(msg.msg_id, "1");
            assert!(!icon.is_empty());
            assert!(h._commands.try_recv().is_err(), "no duplicate command");
            icon
        }
        _ => panic!("expected a reaction command"),
    }
}

#[test]
fn reaction_picker_keeps_quick_and_extended_reactions_open_until_pointer_leaves() {
    for mode in [theme::ThemeMode::Dark, theme::ThemeMode::Light] {
        let mut h = Harness::with_messages(vec![message(1, "Repeat reaction", false, 0)]);
        h.state.theme = mode;
        theme::apply_theme(&h.ctx, mode);
        h.settle();
        let popup = open(&mut h);
        let bar = h.hover_bar();
        let gap_y = if popup.bottom() < bar.top() {
            (popup.bottom() + bar.top()) * 0.5
        } else { (bar.bottom() + popup.top()) * 0.5 };
        h.frame(vec![Event::PointerMoved(pos2(bar.center().x, gap_y))]);
        h.settle();
        assert!(h.state.reaction_popover_msg_id.is_some(), "gap must be traversable");
        h.clear_commands();
        let mut icons = Vec::new();
        for index in [2, 2, 1] {
            let popup = strip(&h);
            h.click(pos2(popup.left() + 24.0 + 34.0 * index as f32, popup.top() + 20.0));
            icons.push(expect_reaction(&mut h));
            h.settle();
            assert!(h.state.reaction_popover_msg_id.is_some(), "click must keep strip open");
            h.replace_messages(vec![message(1, "Repeat reaction", false, icons.len() as i32)]);
            assert!(h.state.reaction_popover_msg_id.is_some(), "count refresh must keep strip open");
            assert!((strip(&h).center() - popup.center()).length() < 2.0,
                "reaction update must not move the strip away from the pointer");
        }
        assert_eq!(icons[0], icons[1]);
        assert_ne!(icons[1], icons[2]);
        let popup = strip(&h);
        h.click(pos2(popup.right() - 23.0, popup.top() + 20.0));
        h.settle();
        assert!(strip(&h).height() > popup.height() + 20.0);
        for _ in 0..2 {
            let popup = strip(&h);
            h.click(pos2(popup.left() + 24.0, popup.bottom() - 20.0));
            expect_reaction(&mut h);
            h.settle();
            assert!(strip(&h).height() > 60.0, "extended row must remain open");
            assert!(h.state.reaction_popover_msg_id.is_some());
        }
        h.preview.as_ref().unwrap().save("reaction-picker-repeat", h.screen_size);
        h.frame(vec![Event::PointerMoved(pos2(h.screen_size.x - 10.0, 120.0))]);
        h.settle();
        assert!(h.state.reaction_popover_msg_id.is_none(), "leave must close without click");
        assert!(open(&mut h).height() < 60.0, "reopen resets extended row");
        h.frame(vec![Event::PointerGone]);
        h.settle();
        assert!(h.state.reaction_popover_msg_id.is_none());
    }
}

#[test]
fn reaction_picker_dismisses_over_another_message_and_with_escape() {
    let mut h = Harness::with_messages(vec![
        message(1, "Repeat reaction", false, 0),
        message(2, "Other message", true, 0),
    ]);
    open(&mut h);
    h.frame(vec![Event::PointerMoved(h.menu_label("Other message").center())]);
    h.settle();
    assert!(h.state.reaction_popover_msg_id.is_none());
    open(&mut h);
    h.escape();
    assert!(h.state.reaction_popover_msg_id.is_none());
    assert!(h._commands.try_recv().is_err(), "hover/escape must not send reactions");
}
