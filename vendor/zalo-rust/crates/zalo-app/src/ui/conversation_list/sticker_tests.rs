use super::*;
use crate::state::{ComposerTab, ModalKind, StickerPickerState};
use zalo_proto::models::{StickerCategory, StickerDetail};

fn pack(id: i64, count: i64) -> Vec<StickerDetail> {
    (1..=count)
        .map(|index| StickerDetail {
            id: id * 1000 + index,
            cate_id: id,
            sticker_url: format!("https://example.invalid/{id}/{index}"),
            ..Default::default()
        })
        .collect()
}

#[test]
fn late_pack_and_search_results_do_not_replace_the_active_selection() {
    let mut picker = StickerPickerState::default();
    picker.select_pack(1);
    assert!(picker.request_pack(1).is_some());
    picker.select_pack(2);
    assert!(picker.request_pack(2).is_some());
    picker.select_pack(1);
    assert!(picker.request_pack(1).is_none());
    picker.finish_pack(2, pack(2, 5));
    assert!(picker.loading());
    picker.finish_pack(1, pack(1, 8));
    assert!(!picker.loading());
    picker.select_pack(2);
    assert!(picker.request_pack(2).is_none());
    assert_eq!(
        picker.pack_stickers_cache[&picker.selected_category].len(),
        5
    );

    picker.search_query = "old".into();
    assert!(picker.request_search().is_some());
    picker.search_query = "new".into();
    assert!(picker.request_search().is_some());
    assert!(picker.request_search().is_none());
    picker.finish_search("new", pack(3, 1));
    picker.finish_search("old", pack(4, 1));
    assert_eq!(picker.search_results[0].cate_id, 3);
    picker.search_due_ms = Some(123);
    picker.select_pack(1);
    assert!(picker.search_due_ms.is_none() && !picker.loading());
}

#[test]
fn sticker_picker_and_store_only_request_visible_thumbnails() {
    let mut h = Harness::new(2);
    h.show_modals = true;
    h.state.selected_thread = Some(ThreadKey::user("ui-test-0"));
    h.state.composer_tab = ComposerTab::Sticker;
    h.state.sticker_picker.open = true;
    h.state.sticker_picker.categories = (1..=150)
        .map(|id| StickerCategory {
            id,
            name: format!("Bộ {id}"),
            icon_url: format!("https://example.invalid/category/{id}"),
            ..Default::default()
        })
        .collect();
    h.state.sticker_picker.finish_pack(1, pack(1, 240));
    h.preview = Some(preview::Capture::default());
    h.settle();
    let images = &h.state.pending_image_requests;
    let tiles = images
        .iter()
        .filter(|key| key.starts_with("stk_thumb:"))
        .count();
    let icons = images
        .iter()
        .filter(|key| key.starts_with("stk_cat:"))
        .count();
    assert!((1..=24).contains(&tiles), "{tiles} visible tiles");
    assert!((1..=16).contains(&icons), "{icons} visible packs");
    assert!(!images.iter().any(|k| k.starts_with("stk:")));
    h.clear_commands();
    h.click(h.menu_label("Kho Sticker").center());
    h.settle();
    let commands = std::iter::from_fn(|| h._commands.try_recv().ok());
    assert_eq!(
        commands
            .filter(|c| matches!(c, UiCommand::LoadStickerStore))
            .count(),
        1
    );
    assert!(matches!(h.state.modal, ModalKind::StickerStore));
    h.preview
        .as_ref()
        .unwrap()
        .save("sticker-store", h.screen_size);
    let top = h.menu_label("Bộ 1");
    assert!(!h.text.iter().any(|(t, _)| t == "Bộ 150"));
    h.frame(vec![
        Event::PointerMoved(top.center()),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -1000.0),
            modifiers: Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
        },
    ]);
    h.settle();
    assert!(!h.text.iter().any(|(t, _)| t == "Bộ 1"));
    let loaded = h
        .state
        .pending_image_requests
        .iter()
        .filter(|k| k.starts_with("stk_cat:"))
        .count();
    assert!(
        loaded > icons && loaded < 40,
        "{loaded} pack icons after scrolling"
    );
    h.preview
        .as_ref()
        .unwrap()
        .save("sticker-store-scrolled", h.screen_size);
}

#[test]
fn favorite_stickers_have_separate_cards_and_remove_the_clicked_item() {
    let mut h = Harness::new(2);
    h.show_modals = true;
    h.state.modal = ModalKind::StickerStore;
    h.state.favorite_stickers = pack(2, 12);
    h.preview = Some(preview::Capture::default());
    h.settle();
    h.click(h.menu_label("Yêu thích").center());
    h.settle();
    h.preview
        .as_ref()
        .unwrap()
        .save("sticker-favorites", h.screen_size);

    let mut buttons: Vec<_> = h
        .widgets
        .iter()
        .filter_map(|(name, rect)| (name == "Bỏ thích").then_some(*rect))
        .collect();
    assert_eq!(buttons.len(), 12);
    // AccessKit update order is independent of the visual grid order.
    buttons.sort_by(|a, b| {
        a.top()
            .total_cmp(&b.top())
            .then(a.left().total_cmp(&b.left()))
    });
    let first = buttons[0];
    assert!(buttons[1].left() > first.right());
    assert!(buttons.last().unwrap().top() > first.bottom());
    for (index, button) in buttons.iter().enumerate() {
        assert!((button.height() - first.height()).abs() < 1.0);
        assert!((button.width() - first.width()).abs() < 1.0);
        assert!(
            buttons[..index]
                .iter()
                .all(|other| !other.intersects(*button))
        );
    }
    h.clear_commands();
    h.click(buttons[1].center());
    let removed: Vec<_> = std::iter::from_fn(|| h._commands.try_recv().ok())
        .filter_map(|cmd| match cmd {
            UiCommand::ToggleFavoriteSticker(sticker) => Some(sticker.id),
            _ => None,
        })
        .collect();
    assert_eq!(removed, [2002]);
}

#[test]
fn composer_suggestions_scroll_beside_the_tiles_and_preserve_the_draft() {
    let mut h = Harness::new(2);
    h.screen_size = vec2(760.0, 680.0);
    h.state.selected_thread = Some(ThreadKey::user("ui-test-0"));
    h.state.settings.sticker_suggestions_enabled = true;
    h.state.active_draft_mut().unwrap().text = "kkk".into();
    h.state.last_suggest_keyword = "kkk".into();
    h.state.suggested_stickers = pack(3, 18);
    h.preview = Some(preview::Capture::default());
    h.settle();
    let back = picker_arrow(&h, "Gợi ý trước");
    let next = picker_arrow(&h, "Gợi ý tiếp theo");
    let dismiss = picker_arrow(&h, "Ẩn gợi ý");
    assert!(next.right() < dismiss.left());
    let tile = h
        .rects
        .iter()
        .map(|(rect, _)| rect)
        .find(|rect| {
            rect.size() == vec2(46.0, 46.0)
                && rect.left() > back.right()
                && rect.right() < next.left()
        })
        .expect("visible suggestion tile");
    assert!((tile.center().y - next.center().y).abs() < 1.0);
    assert!(!h.rects.iter().any(|(rect, _)| rect.intersects(*tile)
        && rect.width() > tile.width()
        && rect.height() < 12.0));
    h.preview
        .as_ref()
        .unwrap()
        .save("sticker-suggestions", h.screen_size);
    let pending = h.state.pending_image_requests.len();
    h.clear_commands();
    h.click(next.center());
    h.settle();
    assert!(h.state.pending_image_requests.len() > pending);
    h.click(back.center());
    h.settle();
    h.click(dismiss.center());
    h.settle();
    assert!(h.state.suggested_stickers.is_empty());
    assert_eq!(h.state.active_draft().unwrap().text, "kkk");
    assert!(
        !std::iter::from_fn(|| h._commands.try_recv().ok())
            .any(|cmd| matches!(cmd, UiCommand::SendSticker { .. }))
    );
}

fn picker_arrow(h: &Harness, label: &str) -> Rect {
    h.widgets
        .iter()
        .find(|(name, _)| name == label)
        .unwrap_or_else(|| panic!("missing picker button {label}"))
        .1
}

fn wheel_over_categories(h: &mut Harness, delta: f32) {
    let pos = picker_arrow(h, "Danh mục trước").center() + vec2(55.0, 0.0);
    h.frame(vec![
        Event::PointerMoved(pos),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, delta),
            modifiers: Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
        },
    ]);
    h.settle();
}

#[test]
fn picker_wheel_and_arrows_reach_sticker_packs_and_emoji_categories() {
    let mut h = Harness::new(2);
    h.screen_size = vec2(656.0, 680.0);
    h.state.selected_thread = Some(ThreadKey::user("ui-test-0"));
    h.state.composer_tab = ComposerTab::Sticker;
    h.state.sticker_picker.open = true;
    h.state.sticker_picker.categories = (1..=18)
        .map(|id| StickerCategory {
            id,
            name: format!("Bộ {id}"),
            icon_url: format!("https://example.invalid/category/{id}"),
            ..Default::default()
        })
        .collect();
    h.preview = Some(preview::Capture::default());
    h.settle();
    h.preview
        .as_ref()
        .unwrap()
        .save("sticker-categories", h.screen_size);
    let recent = h.menu_label("Gần đây");
    let next = picker_arrow(&h, "Danh mục tiếp theo");
    let back = picker_arrow(&h, "Danh mục trước");
    assert!(back.right() < recent.left() && next.left() > recent.right());
    wheel_over_categories(&mut h, -160.0);
    assert!(!h.text.iter().any(|(label, _)| label == "Gần đây"));
    assert_eq!(h.state.sticker_picker.selected_category, 1);
    for _ in 0..4 {
        h.click(next.center());
        h.settle();
    }
    h.click(pos2(next.left() - 18.0, next.center().y));
    h.settle();
    assert_eq!(h.state.sticker_picker.selected_category, 18);
    for _ in 0..4 {
        h.click(back.center());
        h.settle();
    }
    assert!((h.menu_label("Gần đây").left() - recent.left()).abs() < 1.0);
    h.click(h.menu_label("Yêu thích").center());
    h.settle();
    assert_eq!(h.state.sticker_picker.selected_category, -2);

    h.click(h.menu_label("Biểu cảm").center());
    h.settle();
    let all = h.menu_label("Tất cả");
    let next = picker_arrow(&h, "Danh mục tiếp theo");
    h.click(next.center());
    h.settle();
    assert!(
        !h.text
            .iter()
            .any(|(name, rect)| name == "Tất cả" && rect.intersects(all))
    );
    wheel_over_categories(&mut h, -800.0);
    h.preview
        .as_ref()
        .unwrap()
        .save("emoji-categories", h.screen_size);
    let last = h
        .text
        .iter()
        .find(|(name, rect)| {
            name == "Hoạt động & Khác" && (rect.center().y - all.center().y).abs() < 3.0
        })
        .expect("last emoji category in the strip")
        .1;
    assert!(last.right() < next.left());
    h.click(last.center());
    h.settle();
    assert_eq!(
        h.ctx
            .data(|d| d.get_temp::<usize>(egui::Id::unique("emoji_picker_cat_idx"))),
        Some(6)
    );
    wheel_over_categories(&mut h, 800.0);
    assert!((h.menu_label("Tất cả").left() - all.left()).abs() < 1.0);
}
