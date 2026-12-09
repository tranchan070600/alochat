# Bug Fix: History focus and fixed compact conversation panel

- **Slug**: chat-surface-focus-compact-lock
- **Fixed**: 2026-12-09
- **Assessment**: ./assessment.md
- **Status**: applied

## Summary

The message-history background focuses the current enabled composer on a primary click. Avatar-only conversation panels normalize to 76 logical pixels and disable dragging; the existing search button explicitly reopens the full list.

## Changes

| File | Change | Notes |
|------|--------|-------|
| `vendor/zalo-rust/crates/zalo-app/src/ui/chat_view.rs` | Modified | Background click response is registered before message widgets and focuses the already-rendered editor directly. Shared by main and popout views; absent editors are excluded. |
| `vendor/zalo-rust/crates/zalo-app/src/ui/conversation_list/layout.rs` | Modified | Detect compact width from persisted panel state, enforce exact width and disable resizing; preserve search expansion and expanded resizing. |
| `vendor/zalo-rust/crates/zalo-app/src/ui/conversation_list/interaction_tests.rs` | Modified | Update compact-drag expectations, test old saved widths/window resizing, capture platform actions and support popout rendering. |
| `vendor/zalo-rust/crates/zalo-app/src/ui/conversation_list/focus_tests.rs` | Added | Real egui input sequences for immediate typing, draft/search preservation, selection/copy, links, empty/main/popout history, locked groups, multi-select and scrolling. |
| `vendor/zalo-rust/crates/zalo-app/src/ui/conversation_list/message_tests.rs` | Modified | Register focus regression module. |
| `specs/002-chat-list-usability/spec.md` | Modified | Record the updated behavior and supersede the previous drag-to-expand requirement. |

## Tests Added or Updated

- Collapse, attempt outward dragging, explicitly expand via search, and resize the expanded panel.
- Restore a previously saved 210px compact panel, normalize to 76px, and keep it locked at 1500x900 and 820x600 window sizes.
- Move focus from composer to search, click message history, then type on the immediately following frame; preserve both draft and search text in dark/light themes.
- Preserve selecting/copying message text and hyperlink platform actions.
- Cover empty conversations, popout rendering, absent/locked editors, mouse-wheel scrolling and pointer dragging.

## Local Verification

- Pre-fix interaction run: 25 passed / 4 failed. Three failures reproduced the reported focus/compact bugs; the fourth was a selection-test setup assumption, corrected by moving focus away from the composer before selecting text.
- Post-fix interaction run: 29 passed / 0 failed, including both reported reproductions and existing menu/reaction/navigation behavior.
- Inspected synthetic rendered previews for dark/light focused composers and the locked compact panel. No live account data was used.
- Full library regression: 365 passed. Windows 1.0.6 release and installer builds succeeded; artifact verification is recorded in `test.md`.

## Deviations from Assessment

None in production behavior or dependencies. The harness was extended for a real popout render and platform-output assertions.

## Follow-ups

The local Windows 1.0.6 build was installed and opened following the user's subsequent request. Its focus fix was retained in 1.0.7, which the user subsequently approved and requested to commit/push. The revised panel behavior is documented in `../chat-panel-drag-snap/`.
