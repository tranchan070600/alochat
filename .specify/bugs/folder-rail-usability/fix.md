# Bug Fix: Folder names and direct reordering

- Slug: folder-rail-usability (from the assessment in this task)
- Fixed: 2026-12-10
- Assessment: ./assessment.md
- Status: applied

## Summary

The folder rail now always displays centered, wrapped names beneath icons. Each row is measured before allocation. Primary-button dragging changes the classification order through the existing persistence command, with insertion feedback and edge scrolling.

## Changes

- `ui/conversation_list/folders.rs`: fixed 76px named rail at all widths, measured multiline rows, persistent All/Manage controls and runtime dispatch.
- `ui/conversation_list/folders/reorder.rs`: typed account-scoped payloads, primary-button drag/release handling, insertion marker, bounded edge-scroll speed, complete validated numeric order/offset payloads and no-op rejection.
- `app.rs` and the production UI test harness: pass the existing runtime handle into the rail; the harness records actual centered galley bounds.
- `folder_tests.rs`: real pointer movement/release, both directions, cancellation, fixed controls, no-op/secondary-button drops, edge scrolling, long names and narrow/large-text layouts. Selected chat/filter and draft must remain unchanged.
- `ui/chat_view.rs`: reserve the existing send button before sizing the text editor, allowing a narrow chat pane beside the always-named rail.
- Existing feature spec/plan/tasks: revised FR-F05 and added FR-F06.

## Verification

First complete folder run: 10 passed. First broader conversation-list regression run: 67 passed. Production mesh captures were inspected at 680/850/1100px, in dark/light themes and at enlarged text size. The final pass additionally checks the narrow send-button bounds and ignores secondary-button dragging; its result is recorded in `test.md`.

## Deviations from Assessment

Visual inspection exposed a clipped Send button at 680px after retaining the 76px rail. The composer's pre-existing 160px editor floor could exceed the available pane width. This directly related regression was corrected with a local width-budget change and a bounds assertion.

## Persistence and limits

The existing `ReorderConversationLabelsV2` command remains responsible for remote persistence, database updates, labels-loaded events and error toasts. The rail updates its order optimistically, matching existing classification management. Network failure behavior is unchanged; no separate order database or API was introduced. Validation uses synthetic UI state and does not modify the user's account.
