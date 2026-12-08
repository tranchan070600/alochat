# Bug Fix: Conversation list collapse

- **Slug**: chat-list-collapse (reused from assessment)
- **Fixed**: 2026-12-08
- **Assessment**: ./assessment.md
- **Status**: applied

## Summary

The list resizes down to 76 logical points, renders compact avatars below 240 points, and isolates child layout from the panel's persisted width. Expanding restores the complete list; the compact search control also reopens it.

## Changes

- `ui/conversation_list.rs`: integrate bounded panel, compact rendering, existing filters and the requested return-to-top control.
- `ui/conversation_list/layout.rs`: panel sizing, avatar rows, unread badges, hover titles, context actions, drop targets and compact empty/locked states.
- `ui/conversation_list/interaction_tests.rs`: actual egui pointer/keyboard interactions against synthetic conversations.
- `runtime.rs`: test-only command sink; no storage, network workers or account reads.

## Local Verification

The 7 focused interaction tests passed. They exercise stable resized widths, drag collapse/expansion, compact selection and search reopening, unread indicators, locked/empty lists, focus/draft preservation and return-to-top in both layouts. Full regression and release packaging evidence is recorded in the verification report.

## Deviations from Assessment

No change of root cause or remediation. The user subsequently requested return-to-top and a fresh installer; the scoped feature artifacts are under `specs/002-chat-list-usability/`.

## Follow-ups

User acceptance of the new installer on their existing account. The running installation is not modified by this work.
