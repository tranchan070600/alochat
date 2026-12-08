# Bug Assessment: Pinned conversations cannot be reordered

- **Slug**: pinned-chat-reorder (selected automatically for this follow-up)
- **Created**: 2026-12-08
- **Source**: User report and Telegram comparison screenshot; no external URLs fetched
- **Verdict**: valid
- **Severity**: medium — pinned chats cannot be arranged in a stable user-defined order

## Report and Reproduction

The user cannot grab and change positions between pinned items in the conversation list, as Telegram supports. Pin multiple conversations, then drag one above/below another. Expected: the drop changes their relative order and the chosen order survives a restart and incoming messages.

## Root Cause

Conversation rows only sense clicks. `ZaloDb::list_conversations` sorts pins by last-message time/title and has no saved manual ordering. Existing `SetPinned` controls pin membership only. Confidence: high.

## Proposed Remediation

Enable typed drag-and-drop only for pinned conversation rows in both layouts, with a visible insertion line and before/after placement. Persist ordering in the account database's existing key-value store; keep timestamps, pin membership, hidden/filtered items, non-pinned ordering and selection intact. A runtime command applies the move locally and emits the updated list through the existing event path. Do not call an undocumented server ordering API.

**Files likely to change**: `ui/conversation_list.rs`, its child modules/tests, `state.rs` command enum, `runtime.rs` dispatch, `zalo-store/src/db.rs` and a focused persistence module/tests.

**Tests**: actual UI drag/release in normal and compact layouts; reject non-pinned targets; drag must not select/send messages; preserve unseen pins; store/reload ordering, preserve order after message timestamps change, isolate account databases and handle stale/invalid reorder requests.

## Risks and Open Questions

Use thread type plus ID to distinguish group/direct conversations with equal IDs. Update the stored order atomically and preserve all pins outside a filtered view. Ordering is local to this app/account; no cross-device ordering is claimed. Include this fourth request in the same rebuilt installer.
