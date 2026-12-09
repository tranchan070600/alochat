# Bug assessment: Chat surface focus and fixed avatar-only panel

- **Created**: 2026-12-09
- **Slug**: chat-surface-focus-compact-lock
- **Source**: User report and three attached AloChat screenshots
- **Verdict**: valid
- **Severity**: medium

## Report and reproduction

Selecting a conversation already focuses its composer, but clicking the message-history area does not. When the conversation panel shows only avatars, dragging its edge can still leave a wide, mostly empty panel. The user wants the compact panel locked at avatar width, following Telegram.

1. Open a conversation, move focus to search, then click free space in the message history and type. The composer does not receive the text.
2. Drag the conversation panel below the compact threshold, then drag its edge outward. Avatar-only content stretches across the panel until the normal-layout threshold is reached.

## Cause and affected code

- `ui/conversation_list/layout.rs::show_panel`: always uses `resizable(true)` with a 76–440px range, regardless of compact layout. `COMPACT_THRESHOLD` is 240px.
- `ui/chat_view.rs::draw_thread_surface`: renders the composer before the message history; the history has no background-click focus handler. The existing one-shot focus request is designed for conversation selection before rendering the composer.
- Existing `interaction_tests.rs` explicitly expects drag-to-expand; that expectation is superseded by this user request.

Confidence: high from code and supplied screenshots. No clarification needed.

## Remediation

Use persisted panel width to recognize compact mode, snap it to the existing 76px avatar width, and disable resizing while compact. Normalize previously saved intermediate compact widths. Preserve the existing search icon as the deliberate way to reopen the full list and focus search. Expanded mode remains resizable.

Make the message-history background clickable beneath its child widgets. On a plain primary click, focus the current thread's enabled composer after message rendering. Preserve scrolling/dragging, text selection, links, media, message controls, popups, disabled composers, and multi-select mode. Apply to both main and popout chat surfaces.

## Verification

Extend the real egui interaction harness to reproduce focus loss and avatar-panel stretching, then verify fixes. Cover typing immediately after the click, draft preservation, search focus, child controls, text selection, compact-edge dragging, reopening through search, restored compact widths and window resizing. Inspect synthetic render captures; use fixtures only, not the user's live messages. Run appropriate library regressions and build a local Windows installer. Keep live receiving verification from the previous bug separate. Do not automatically commit/push this change.
