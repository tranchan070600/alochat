# Bug Assessment: Conversation list cannot stay collapsed

- **Slug**: chat-list-collapse (selected automatically under the user's instruction to resolve routine implementation choices)
- **Created**: 2026-12-08
- **Source**: User report and attached screenshot; no external URLs fetched
- **Verdict**: valid
- **Severity**: medium — blocks a requested desktop layout without risking account data

## Report

"kéo thu gọn paner danh sách chat bị tự động dãn ra, chưa thu gọn chat chỉ còn avt được"

## Symptom and Reproduction

Open the conversation list, drag its right edge left, and release. The list expands again and cannot become an avatar-only rail. Expected: the chosen width remains stable, narrow rows show avatars, and dragging outward restores the complete list.

## Suspected Code Paths and Root Cause

`vendor/zalo-rust/crates/zalo-app/src/ui/conversation_list.rs::draw` sets a 260-point minimum and always renders the full header and rows. Nested content contributes its measured minimum width to egui's panel state; fixed-size header controls can therefore grow the panel after a resize. `draw_conversation_row_inner` always reserves space for title and preview. Confidence: high for the missing compact layout; validate size feedback with actual egui frames.

## Proposed Remediation

Allow a narrow avatar rail, render compact controls/rows below a defined width, and constrain panel layout independently from oversized child content. Keep filtering, selection, unread badges, hidden-chat rules, context menus and file-drop targets. Provide a compact search control that reopens the full list. Do not read the user's profile or replace the running installation.

**Files likely to change**: `ui/conversation_list.rs`, focused child modules/tests under `ui/conversation_list/`, and a test-only runtime constructor in `runtime.rs` to capture commands without starting storage/network workers.

**Tests**: drive the real list with synthetic conversations using egui pointer events; check repeated-frame width stability, dragging to avatar-only and back, compact click/context interactions, unread badges, empty/hidden filters and long sync messages. Compile a fresh Windows package for user acceptance.

## Risks and Open Questions

Compact mode must not expose hidden conversations or interfere with the neighboring chat. Use bounded rendering and existing row actions. No clarification is needed to implement the reported behavior.
