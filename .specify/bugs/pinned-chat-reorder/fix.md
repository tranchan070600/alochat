# Bug Fix: Reorder pinned conversations by dragging

- **Slug**: pinned-chat-reorder (resolved from the preceding assessment)
- **Fixed**: 2026-12-08
- **Assessment**: ./assessment.md
- **Status**: applied

## Summary

Pinned rows now accept drag-and-drop before or after another pinned row, with a blue insertion indicator. The complete pin order is saved atomically in the existing per-account database and reused on conversation refresh and restart.

## Changes

Paths below are relative to `vendor/zalo-rust/crates/`.

| File | Change | Notes |
| --- | --- | --- |
| `zalo-app/src/ui/conversation_list/pinned_reorder.rs` | Added typed drag handler and insertion indicator | Pinned targets only; external file drags excluded |
| `zalo-app/src/ui/conversation_list.rs` and `conversation_list/layout.rs` | Enabled drag sensing and handler in normal/compact rows | Ordinary clicks and context actions retained |
| `zalo-app/src/state.rs` and `runtime.rs` | Added local move command and list refresh | No server ordering request; errors produce a toast |
| `zalo-store/src/db/pinned_order.rs` | Added atomic relative move and persistent ordering | Includes unseen pins, uses thread ID plus type, preserves unpinned recency |
| `zalo-store/src/db.rs` | Applied ordering on reads and included preference in safe backup keys | No schema migration or new dependency |
| `zalo-app/src/ui/conversation_list/interaction_tests.rs` | Added real egui drag/release tests | Captures commands without a live account |

## Tests Added or Updated

- UI drag/release in normal and compact layouts emits exactly one relative move, does not select a conversation, and produces the expected refreshed order when applied to a synthetic database.
- Dropping on an unpinned row does not reorder or select it.
- Database tests cover disk close/reopen, new-message timestamps, hidden pins, separate account databases, group/direct IDs with equal text, server pin-membership refresh, invalid moves and damaged preference JSON.

## Local Verification

- `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-store db::pinned_order::tests -- --test-threads=1`: 3 passed.
- `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib ui::conversation_list::interaction_tests -- --test-threads=1`: 9 passed, including the earlier three UI requests.
- `git diff --check`: passed. New modules formatted with rustfmt.
- No native app, account data or installed application was used for these checks.

## Deviations from Assessment

None. Ordering is local to the account database; cross-device pin-order synchronization is not claimed.

## Follow-ups

Full workspace regression and Windows 1.0.2 package verification are complete; see `test.md` and `specs/002-chat-list-usability/verification.md`. User acceptance on the native Windows installation remains.
