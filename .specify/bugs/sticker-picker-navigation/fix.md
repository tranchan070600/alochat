# Sticker picker fixes

Applied 2026-12-14 for `sticker-picker-navigation`. See [assessment](assessment.md).

- `ui/modals.rs` sizes equal favorite cards by available width and font scale. Each card owns its removal action.
- `ui/chat_view.rs` uses one scrollable strip for emoji categories, sticker packs and personal stickers. Ordinary wheel events are scoped to the strip. Previous and next buttons sit outside the clipped content when it overflows.
- The additional screenshot showed the floating scrollbar over composer suggestions. This row also uses the strip, with its own 48-point height and dismiss action. It only requests visible previews.
- `ui/conversation_list/sticker_tests.rs` covers wheel navigation, reaching the last pack and emoji category, per-card removal, suggestion overflow and draft preservation.

The original layout failed the new grid and navigation checks. All five targeted tests passed after the changes. The favorite test sorts AccessKit bounds into visual order before clicking.
