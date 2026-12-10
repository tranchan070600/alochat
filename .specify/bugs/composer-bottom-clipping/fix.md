# Bug Fix: Composer grows upward to fit its editor

- Slug: composer-bottom-clipping
- Fixed: 2026-12-10
- Assessment: ./assessment.md
- Status: applied; verified by focused and regression tests

## Changes

- `ui/chat_view/composer_layout.rs` measures the rendered editor, toolbar and optional content and raises the bottom panel's minimum height on a repaint. Its measurements are scoped to the viewport and conversation.
- `ui/chat_view.rs` reserves the actual available editor viewport before entering a horizontal row. The editor child uses that height instead of a zero-height allocation; the scroll viewport can shrink below egui's default 64px minimum. Optional reply/attachment/suggestion strips scroll within a bounded budget. Existing manual resize above the useful minimum remains available.
- Production UI regressions cover wrapped placeholders, enlarged fonts, a previously saved short panel, multiline typing, resize with reply/formatting, one send dispatch, and long-draft scrolling in a popout.

## Additional findings

Measuring widget bounds alone was insufficient: the old zero-height child created a 64px scroll clip even when the editor bounds were inside the window. Tests now verify the actual editor clip rectangle as well. Growing the panel schedules a fresh repaint rather than replaying input events through a discarded pass.

## Scope

No changes to drafts, sending protocols, account files or the installed application. Verification details will be recorded in `test.md`.
