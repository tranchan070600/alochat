# Bug Fix: Composer More menu icons

- **Slug**: composer-overflow-icons (from the current assessment)
- **Fixed**: 2026-12-10
- **Assessment**: ./assessment.md
- **Status**: applied

## Summary

The composer More popup now uses the same vector-icon rows and sizing as the conversation context menu. Related actions are separated into groups, with scrolling when the taller menu cannot fit the viewport.

## Changes

| File | Change | Notes |
|------|--------|-------|
| `vendor/zalo-rust/crates/zalo-app/src/ui/chat_view.rs` | Modified composer More popup | Shared menu helpers for all entries and screenshot submenu choices; native Recent Files submenu; active formatting/priority indicators; preserve handlers, translations and permission checks. |
| `vendor/zalo-rust/crates/zalo-app/src/ui/conversation_list/composer_menu_tests.rs` | Added interaction coverage | Production egui + synthetic state/runtime; direct command, toggles/draft, disabled actions, Recent Files refresh, scrolling and render captures. |
| `vendor/zalo-rust/crates/zalo-app/src/ui/conversation_list/interaction_tests.rs` | Registered test module | Reuses the existing test harness. |
| `specs/002-chat-list-usability/{spec,tasks}.md` | Recorded follow-up scope | Source change only; release/install/push are separate requests. |

## Tests Added or Updated

- Direct folder action closes the popup and targets the selected thread; formatting and priority toggle without losing the draft.
- Recent Files submenu opens and dispatches its refresh command through a stub runtime.
- Encrypted-chat restrictions prevent disabled actions from mutating state or dispatching commands.
- Scrolling a short popup reaches and activates its final action in dark and light themes.

## Local Verification

Four focused composer-menu tests and six existing responsive UI tests passed. Dark/light, short-window and Recent Files submenu captures were inspected; see `test.md` for commands and evidence.

## Deviations from Assessment

None. Existing recent-file list rendering remains unchanged; its parent entry now shares the icon/chevron grid.

## Follow-ups

No installer or remote repository changes were requested for this correction.
