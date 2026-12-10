# Bug Fix: Keep reactions open for repeated clicks

- Slug: reaction-popover-repeat (from the assessment)
- Fixed: 2026-12-10
- Status: applied
- Assessment: ./assessment.md

## Changes

- `ui/chat_view.rs`: quick and extended emoji clicks retain the reaction target and expanded state; pointer exit from the combined strip/toolbar region, outside click or Escape closes the strip. The current target remains active until dismissal can run.
- `ui/conversation_list/message_tests.rs` and `reaction_picker_tests.rs`: actual pointer-event coverage for repeated same/different emoji commands, expansion, the connecting gap, leaving the window, moving to another message and Escape.

## Verification

The two focused production-UI tests passed; actual pointer sequences and command counts are recorded in `test.md`. Commands are captured by a fake runtime; no live reaction is sent.

## Deviations

Pointer testing also exposed that expanding near the top could flip the strip from above to below its toolbar, immediately triggering pointer-leave dismissal. Side selection now reserves space for both rows. The toolbar stays anchored while open so an arriving reaction count cannot move its controls away from the pointer. These positioning changes are within the assessed strip lifecycle; the full emoji grid retains its existing transition.
