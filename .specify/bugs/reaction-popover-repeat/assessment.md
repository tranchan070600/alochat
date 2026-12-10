# Bug Assessment: Keep reactions open for repeated clicks

- Slug: reaction-popover-repeat (generated from the report)
- Created: 2026-12-10
- Source: user text and screenshot
- Verdict: valid
- Severity: low

## Report

Keep the reaction strip open while clicking emojis repeatedly; close when the pointer leaves.

## Reproduction and cause

Open the first reaction action on a message and click a quick or extended emoji. `draw_floating_hover_bar_and_reactions` in `ui/chat_view.rs` explicitly clears `reaction_popover_msg_id` and the extended-row flag after either click. It only supports outside-click dismissal, not pointer-leave dismissal. Confidence: high, grounded in both click handlers.

## Proposed remediation

Retain the selected message and extended row after each reaction command. Dismiss when the pointer leaves the strip/action-bar corridor, on outside click, or Escape. Preserve the plus button and transition to the full emoji picker. Keep the current owner until leave handling runs, so hovering another message cannot strand a popup.

## Verification and risks

Exercise actual production egui pointer events for repeated identical/different reactions, extended-row clicks, crossing the toolbar gap, pointer exit and reopening. Inspect generated UI and rerun existing message UI regressions. Use the fake command receiver: do not send reactions to a live conversation. No protocol/schema changes. Build/install after these checks, preserving the user profile.
