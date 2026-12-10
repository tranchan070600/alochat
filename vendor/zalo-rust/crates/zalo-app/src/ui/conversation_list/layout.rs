use super::*;

pub(super) const COMPACT_THRESHOLD: f32 = 240.0;
const MIN_WIDTH: f32 = 76.0;
const MIN_EXPANDED_WIDTH: f32 = 320.0;
const DEFAULT_WIDTH: f32 = 344.0;
const MAX_WIDTH: f32 = 440.0;
const SNAP_DRAG_DISTANCE: f32 = 12.0;

#[derive(Clone, Copy, Default)]
struct PanelDrag {
    turning_point: f32,
    opening_in_gap: bool,
}

fn panel_width(ui: &egui::Ui, resize_id: egui::Id, expand: bool) -> f32 {
    let saved =
        egui::containers::panel::PanelState::load(ui.ctx(), ui.make_persistent_id("conv_list"))
            .map_or(DEFAULT_WIDTH, |state| state.outer_rect.width());
    let mut width = if expand {
        DEFAULT_WIDTH
    } else if saved < COMPACT_THRESHOLD {
        MIN_WIDTH
    } else {
        saved.clamp(MIN_EXPANDED_WIDTH, MAX_WIDTH)
    };
    let gesture_id = resize_id.with("gesture");
    if let Some(response) = ui.read_response(resize_id)
        && (response.dragged_by(egui::PointerButton::Primary)
            || response.drag_stopped_by(egui::PointerButton::Primary))
        && let Some(pointer) = response.interact_pointer_pos()
    {
        let raw = pointer.x - ui.available_rect_before_wrap().left();
        let mut drag = ui
            .ctx()
            .data(|d| d.get_temp::<PanelDrag>(gesture_id))
            .filter(|_| !response.drag_started())
            .unwrap_or(PanelDrag {
                turning_point: width,
                opening_in_gap: false,
            });
        if width == MIN_WIDTH {
            drag.turning_point = drag.turning_point.min(raw);
            if raw >= drag.turning_point + SNAP_DRAG_DISTANCE {
                width = MIN_EXPANDED_WIDTH;
                drag.opening_in_gap = true;
                drag.turning_point = raw;
            }
        } else if drag.opening_in_gap {
            // After snapping open the pointer may still be left of the new
            // edge. Hold the minimum until it catches up or reverses inward.
            drag.turning_point = drag.turning_point.max(raw);
            if raw < drag.turning_point - SNAP_DRAG_DISTANCE {
                width = MIN_WIDTH;
                drag.opening_in_gap = false;
                drag.turning_point = raw;
            } else if raw >= MIN_EXPANDED_WIDTH {
                width = raw.min(MAX_WIDTH);
                drag.opening_in_gap = false;
            }
        } else if raw < MIN_EXPANDED_WIDTH {
            width = MIN_WIDTH;
            drag.turning_point = raw;
        } else {
            width = raw.min(MAX_WIDTH);
        }
        ui.ctx().data_mut(|d| {
            if response.drag_stopped() {
                d.remove_temp::<PanelDrag>(gesture_id);
            } else {
                d.insert_temp(gesture_id, drag);
            }
        });
    } else if !ui.input(|i| i.pointer.primary_down()) {
        ui.ctx()
            .data_mut(|d| d.remove_temp::<PanelDrag>(gesture_id));
    }
    if ui.available_width() < MIN_EXPANDED_WIDTH {
        MIN_WIDTH.min(ui.available_width())
    } else {
        width
    }
}

fn expand_id() -> egui::Id {
    egui::Id::unique("conv_list_expand_requested")
}
pub(super) fn top_id() -> egui::Id {
    egui::Id::unique("conv_list_scroll_to_top")
}

pub(super) fn show_panel(
    ui: &mut egui::Ui,
    pal: &ZaloPalette,
    contents: impl FnOnce(&mut egui::Ui, bool),
) {
    let expand = ui
        .ctx()
        .data_mut(|d| d.remove_temp::<bool>(expand_id()))
        .unwrap_or(false);
    let resize_id = ui.make_persistent_id("conv_list_splitter");
    let toggle_id = ui.make_persistent_id("conv_list_toggle");
    let requested_width = ui.ctx().data_mut(|d| d.remove_temp::<f32>(toggle_id));
    let width = requested_width.unwrap_or_else(|| panel_width(ui, resize_id, expand));
    let panel = egui::Panel::left("conv_list")
        // Resolve snapping before layout; the built-in resize path would draw
        // intermediate widths and only persist its new size on mouse release.
        .resizable(false)
        .exact_size(width)
        .show_separator_line(false)
        .frame(Frame::new().fill(pal.sidebar_bg).inner_margin(Margin::ZERO));
    let response = panel.show(ui, |ui| {
        let rect = ui.max_rect();
        // Child widgets may request more space, but must not feed their minimum
        // width back into the persisted size of this user-resized panel.
        ui.set_min_size(rect.size());
        let mut content =
            ui.new_child(UiBuilder::new().id_salt("conv_list_content").max_rect(rect));
        content.shrink_clip_rect(rect);
        content.spacing_mut().item_spacing.y = 0.0;
        contents(&mut content, rect.width() < COMPACT_THRESHOLD);
    });
    let rect = response.response.rect;
    let grab = ui.style().interaction.resize_grab_radius_side;
    let handle = Rect::from_min_max(
        Pos2::new(rect.right() - grab, rect.top() + 32.0),
        Pos2::new(rect.right() + grab, rect.bottom()),
    );
    let splitter = ui.interact(handle, resize_id, Sense::click_and_drag());
    splitter.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Splitter,
            true,
            "Thay đổi độ rộng danh sách chat",
        )
    });
    if splitter.hovered() || splitter.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        ui.painter().vline(
            rect.right(),
            rect.y_range(),
            Stroke::new(1.0, pal.accent_blue),
        );
    }
    if expand {
        ui.ctx()
            .memory_mut(|m| m.request_focus(egui::Id::unique("zalo_global_search")));
    }
    let compact = width < COMPACT_THRESHOLD;
    egui::Area::new(toggle_id.with("area"))
        .order(egui::Order::Foreground)
        .fixed_pos(Pos2::new(rect.right() - 12.0, rect.top() + 4.0))
        .show(ui.ctx(), |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let response = icons::icon_button(
                ui,
                Vec2::splat(24.0),
                16.0,
                if compact {
                    IconKind::ChevronRight
                } else {
                    IconKind::ChevronLeft
                },
                pal.text_secondary,
                pal.sidebar_bg,
                pal.hover_bg,
                pal.selected_bg,
                false,
                6.0,
                if compact {
                    "Mở rộng danh sách chat"
                } else {
                    "Thu gọn danh sách chat"
                },
            );
            if response.clicked() {
                ui.ctx().data_mut(|d| {
                    d.insert_temp(
                        toggle_id,
                        if compact {
                            MIN_EXPANDED_WIDTH
                        } else {
                            MIN_WIDTH
                        },
                    );
                    d.remove_temp::<PanelDrag>(resize_id.with("gesture"));
                });
                ui.ctx().request_repaint();
            }
        });
}

pub(super) fn compact_header(ui: &mut egui::Ui, pal: &ZaloPalette, lang: &str) {
    ui.add_space(10.0);
    ui.vertical_centered(|ui| {
        if icons::icon_button(
            ui,
            Vec2::splat(40.0),
            20.0,
            IconKind::Search,
            pal.text_secondary,
            pal.input_bg,
            pal.hover_bg,
            pal.selected_bg,
            false,
            12.0,
            tr(lang, "Tìm kiếm"),
        )
        .clicked()
        {
            ui.ctx().data_mut(|d| d.insert_temp(expand_id(), true));
            ui.ctx().request_repaint();
        }
    });
    ui.add_space(8.0);
}

pub(super) fn compact_empty(ui: &mut egui::Ui, pal: &ZaloPalette, locked: bool, lang: &str) {
    ui.add_space(24.0);
    ui.vertical_centered(|ui| {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
        icons::paint_icon(
            ui.painter(),
            rect.center(),
            26.0,
            if locked {
                IconKind::Lock
            } else {
                IconKind::Chat
            },
            pal.text_muted,
        );
        response.on_hover_text(tr(
            lang,
            if locked {
                "Trò chuyện ẩn đang được khóa"
            } else {
                "Không có hội thoại phù hợp"
            },
        ));
    });
}

pub(super) fn return_to_top(ui: &mut egui::Ui, pal: &ZaloPalette, viewport: Rect, offset: f32) {
    if offset < conv_row_height() * 2.0 {
        return;
    }
    let center = Pos2::new(viewport.right() - 26.0, viewport.bottom() - 26.0);
    let rect = Rect::from_center_size(center, Vec2::splat(36.0));
    let response = ui.interact(
        rect,
        ui.make_persistent_id("conv_return_top"),
        Sense::click(),
    );
    ui.painter().circle_filled(
        center,
        18.0,
        if response.hovered() {
            pal.hover_bg
        } else {
            pal.card_bg
        },
    );
    ui.painter()
        .circle_stroke(center, 18.0, Stroke::new(1.0, pal.border));
    icons::paint_icon(
        ui.painter(),
        center,
        19.0,
        IconKind::ArrowUp,
        pal.accent_blue,
    );
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, true, "Về đầu danh sách chat")
    });
    if response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Về đầu danh sách chat")
        .clicked()
    {
        request_scroll_to_top(ui.ctx());
    }
}

pub(super) fn compact_row(
    ui: &mut egui::Ui,
    state: &mut AppState,
    runtime: &RuntimeHandle,
    pal: &ZaloPalette,
    conv: &DbConversation,
) {
    let key = ThreadKey::from_db(&conv.thread_id, conv.thread_type);
    let selected = state.selected_thread.as_ref() == Some(&key);
    let (rect, mut response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), conv_row_height()),
        if conv.is_pinned {
            Sense::click_and_drag()
        } else {
            Sense::click()
        },
    );
    let hovered = ui.rect_contains_pointer(rect);
    let drop_target = hovered && ui.input(|i| !i.raw.hovered_files.is_empty());
    if drop_target {
        state.drop_target_thread = Some(key.clone());
    }
    let display = resolve_thread_display(state, &key);
    if ui.is_rect_visible(rect) {
        let fill = if selected || drop_target {
            pal.selected_bg
        } else if hovered {
            pal.hover_bg
        } else if conv.is_pinned {
            pal.pinned_bg
        } else {
            pal.sidebar_bg
        };
        let highlight = rect.shrink2(Vec2::new(4.0, 1.0));
        ui.painter()
            .rect_filled(highlight, CornerRadius::same(8), fill);
        if drop_target {
            ui.painter().rect_stroke(
                highlight,
                CornerRadius::same(8),
                Stroke::new(1.5, pal.accent_blue),
                StrokeKind::Inside,
            );
        }
        let avatar_rect = Rect::from_center_size(rect.center(), Vec2::splat(48.0));
        let mut avatar_ui = ui.new_child(UiBuilder::new().max_rect(avatar_rect));
        let online = conv.thread_type == thread_type::USER
            && !conv.is_cloud
            && conv.thread_id != state.self_uid
            && matches!(
                state.resolve_user_presence(&conv.thread_id, Utc::now().timestamp_millis()),
                UserPresenceStatus::Online { .. }
            );
        let avatar_response =
            if conv.thread_type == thread_type::GROUP && display.avatar.trim().is_empty() {
                ensure_group_collage_textures(state, runtime, &conv.thread_id);
                let tiles = state.group_member_tiles(&conv.thread_id);
                let count = state
                    .groups
                    .get(&conv.thread_id)
                    .map(|g| g.total_member.max(0) as usize)
                    .unwrap_or(tiles.len());
                avatar::draw_group_collage_avatar_with_count(
                    &mut avatar_ui,
                    48.0,
                    &tiles,
                    count.max(tiles.len()),
                    &display.title,
                )
            } else {
                avatar::draw_avatar_on(
                    &mut avatar_ui,
                    state,
                    runtime,
                    pal,
                    &display.avatar,
                    &display.title,
                    48.0,
                    online,
                    conv.is_cloud,
                    fill,
                )
            };
        response |= avatar_response;
        if conv.unread_count > 0 {
            avatar::draw_badge_count(
                ui,
                Pos2::new(avatar_rect.right() + 5.0, avatar_rect.top() + 5.0),
                conv.unread_count,
                if conv.is_muted {
                    pal.muted_badge_bg
                } else {
                    pal.unread_badge_bg
                },
            );
        }
        if conv.is_pinned {
            icons::paint_icon(
                ui.painter(),
                avatar_rect.left_top() + Vec2::splat(4.0),
                12.0,
                IconKind::Pin,
                pal.accent_blue,
            );
        }
    }
    let label = if conv.unread_count > 0 {
        format!(
            "{} — {} tin nhắn chưa đọc",
            display.title, conv.unread_count
        )
    } else {
        display.title
    };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    if state.scroll_to_selected_conv && selected {
        response.scroll_to_me(Some(Align::Center));
        state.scroll_to_selected_conv = false;
    }
    response = response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(label);
    pinned_reorder::handle_drag(ui, &response, conv, runtime, pal);
    if response.clicked() {
        select_thread(ui.ctx(), state, runtime, key.clone());
    }
    response.context_menu(|ui| {
        draw_conv_action_menu(ui, state, runtime, pal, conv, &key);
    });
}
