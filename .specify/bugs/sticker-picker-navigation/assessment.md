# Sticker favorites and picker navigation

- Slug `sticker-picker-navigation` · 2026-12-14 · User report with three screenshots from AloChat 1.0.14
- Verdict **valid** · Severity **medium**. Overlapping controls prevent reliable removal and the later categories are difficult to reach.

## Reproduction

1. Open Kho Sticker → Yêu thích with at least three favorites. The first card stretches across most of the row, crowding the next cards and wrapping Bỏ thích.
2. Open the sticker picker with several packs or the emoji picker. Put the pointer over its category strip and roll an ordinary mouse wheel. The clipped categories stay out of reach.

## Cause and plan

High confidence. In `ui/modals.rs`, `draw_sticker_store_modal` nests an unconstrained centered vertical layout inside a wrapped row. Use bounded equal cells and calculate the column count from the available width. Preserve item IDs, thumbnail visibility and the toggle command.

In `ui/chat_view.rs`, `draw_picker_sticker_tab` and `draw_picker_emoji_tab` use default horizontal scroll areas. egui 0.37 defaults to axis-specific wheel scrolling. Share a locally scoped category strip with wheel support and previous/next controls when content overflows.

## Verification

Exercise multiple rows, removal of a specific favorite, narrow and wide layouts, scrolling both ways, selecting late categories and returning to the beginning. Check that navigation keeps the current selection, that scroll input is scoped to the strip and that offscreen icons stay lazy.
