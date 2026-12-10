use super::*;
use crate::state::{ComposerTab, GifLoadFailure};
use zalo_proto::models::GifItem;

fn picker() -> Harness {
    let mut h = Harness::new(2);
    h.state.selected_thread = Some(ThreadKey::user("ui-test-0"));
    h.state.settings.sticker_suggestions_enabled = false;
    h.state.composer_tab = ComposerTab::Gif;
    h.state.sticker_picker.open = true;
    h.state.gif_search_query = "cr7".into();
    h.state.active_draft_mut().unwrap().text = "Giữ bản nháp".into();
    h.preview = Some(preview::Capture::default());
    h.settle();
    h
}

fn button(h: &Harness, name: &str) -> Rect {
    h.widgets
        .iter()
        .find(|(label, _)| label == name)
        .unwrap_or_else(|| panic!("missing {name}: {:?}", h.widgets))
        .1
}

#[test]
fn gif_picker_loading_error_retry_and_empty_results_are_distinct() {
    let mut h = picker();
    h.state.gif_loading = true;
    h.settle();
    h.menu_label("Đang tải GIF...");
    h.state.gif_loading = false;
    h.state.gif_error = Some(GifLoadFailure {
        query: "cr7".into(),
        offset: 0,
        message: "Không tải được GIF. Kiểm tra kết nối rồi thử lại.".into(),
    });
    h.settle();
    assert!(
        !h.text
            .iter()
            .any(|(s, _)| s == "Không tìm thấy GIF phù hợp")
    );
    h.preview
        .as_ref()
        .unwrap()
        .save("gif-picker-error", h.screen_size);
    h.clear_commands();
    h.click(button(&h, "Thử lại").center());
    assert!(h.state.gif_loading && h.state.gif_error.is_none());
    let commands: Vec<_> = std::iter::from_fn(|| h._commands.try_recv().ok()).collect();
    assert_eq!(
        commands
            .iter()
            .filter(|c| matches!(c, UiCommand::SearchGifs(q) if q == "cr7"))
            .count(),
        1
    );
    h.state.gif_loading = false;
    h.settle();
    h.menu_label("Không tìm thấy GIF phù hợp");
    assert_eq!(h.state.active_draft().unwrap().text, "Giữ bản nháp");
}

#[test]
fn gif_picker_renders_decoded_result_and_selects_original_send_url() {
    let mut h = picker();
    let gif = GifItem {
        id: "cr7-test".into(),
        url: "https://cdn.test/normal.gif".into(),
        thumb: "https://cdn.test/preview.gif".into(),
        width: 320,
        height: 240,
        ..Default::default()
    };
    let key = avatar::image_key_for_url("msg_gif", &gif.thumb);
    let texture = h.ctx.load_texture(
        "synthetic-gif-preview",
        egui::ColorImage::filled([32, 24], Color32::from_rgb(20, 150, 210)),
        Default::default(),
    );
    h.state.textures.insert(key, texture);
    h.state.gif_search_results = vec![gif.clone()];
    h.settle();
    h.preview
        .as_ref()
        .unwrap()
        .save("gif-picker-result", h.screen_size);
    let tile = button(&h, "GIF cr7-test");
    assert!(tile.right() <= h.screen_size.x && tile.bottom() <= h.screen_size.y);
    h.clear_commands();
    h.click(tile.center());
    let commands: Vec<_> = std::iter::from_fn(|| h._commands.try_recv().ok()).collect();
    assert_eq!(
        commands
            .iter()
            .filter(
                |c| matches!(c, UiCommand::SendGifUrl { url, thumb_url, width, height, .. }
        if url == &gif.url && thumb_url == &gif.thumb && *width == 320 && *height == 240)
            )
            .count(),
        1,
        "{commands:?}"
    );
    assert!(!h.state.sticker_picker.open);
    assert_eq!(h.state.active_draft().unwrap().text, "Giữ bản nháp");
}

#[test]
fn gif_picker_page_retry_keeps_existing_results_and_offset() {
    let mut h = picker();
    h.state.gif_search_results = vec![GifItem {
        id: "first".into(),
        url: "https://cdn.test/first.gif".into(),
        ..Default::default()
    }];
    h.state.gif_error = Some(GifLoadFailure {
        query: "cr7".into(),
        offset: 30,
        message: "Tải GIF quá lâu. Vui lòng thử lại.".into(),
    });
    h.settle();
    h.clear_commands();
    h.click(button(&h, "Thử lại").center());
    assert_eq!(h.state.gif_search_results.len(), 1);
    let commands: Vec<_> = std::iter::from_fn(|| h._commands.try_recv().ok()).collect();
    assert!(commands.iter().any(
        |c| matches!(c, UiCommand::SearchGifWithOffset { query, offset: 30 } if query == "cr7")
    ));
}
