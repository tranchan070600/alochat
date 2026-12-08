# Bug Assessment: Selecting a conversation does not focus its composer

- **Slug**: chat-selection-focus (selected automatically under the user's instruction to resolve routine implementation choices)
- **Created**: 2026-12-08
- **Source**: Pasted user report
- **Verdict**: valid
- **Severity**: medium — every conversation selection requires an extra click before typing

## Report

"chọn chat trên danh sách mở đoạn chat nhưng chưa mặc định đặt focus vào input nhập tin nhắn"

## Symptom and Reproduction

Select a conversation in the list and type without clicking the composer. The conversation opens, but typing does not go into its message input. Expected: selecting a row focuses that conversation's composer, including after switching conversations or selecting an avatar in compact mode.

## Suspected Code Paths and Root Cause

`ui/conversation_list.rs::select_thread` updates selection and dispatches `SelectConversation` but does not request composer focus. `ui/chat_view.rs::draw_composer` renders a thread-specific TextEdit with no selection-triggered focus request. Confidence: high.

## Proposed Remediation

Queue a thread-specific focus request from conversation-list selection and consume it after the matching TextEdit has processed the selection click. Focus once, preserving drafts and subsequent deliberate focus changes. Never focus a disabled/missing composer or send any message as part of the change.

**Files likely to change**: `ui/conversation_list.rs`, `ui/chat_view.rs`, their focused tests, and the shared test-only runtime constructor described in the collapse assessment.

**Tests**: synthetic row clicks followed by text input in egui, switching and reselecting conversations, compact avatar selection, preserving drafts and ensuring focus is not stolen on later frames. Capture runtime commands to prove no messages are sent.

## Risks and Open Questions

A focus request before TextEdit renders may be cancelled by its clicked-elsewhere handling; consume after rendering. Search, modal inputs and popout contexts must retain intentional focus after the one-shot request. No clarification is needed.
