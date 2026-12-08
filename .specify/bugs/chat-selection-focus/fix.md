# Bug Fix: Focus composer after conversation selection

- **Slug**: chat-selection-focus (reused from assessment)
- **Fixed**: 2026-12-08
- **Assessment**: ./assessment.md
- **Status**: applied

## Summary and Changes

`ui/conversation_list.rs::select_thread` queues focus for the selected thread through `ui/chat_view.rs::request_composer_focus`. The matching composer consumes this request after TextEdit handles the row's click, preventing clicked-elsewhere handling from cancelling focus. The request is consumed once and only for the matching enabled editor. Existing drafts and later intentional search focus are preserved.

## Tests Added and Local Verification

`ui/conversation_list/interaction_tests.rs` drives real row clicks, conversation switching, compact avatar clicks, subsequent text events and search focus changes. The focused suite passed 7/7. The test-only RuntimeHandle captures commands without executing network or storage operations. Full regression and release packaging evidence is recorded in the verification report.

## Deviations from Assessment

None. The user also requested return-to-top and a replacement installer, covered by `specs/002-chat-list-usability/`.

## Follow-ups

User acceptance on the rebuilt Windows installation. Tests do not log in or send real messages.
