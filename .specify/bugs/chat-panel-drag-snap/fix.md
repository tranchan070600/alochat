# Bug Fix: Bidirectional conversation panel snapping

- **Slug**: chat-panel-drag-snap
- **Fixed**: 2026-12-09
- **Assessment**: ./assessment.md
- **Status**: applied

## Summary

The conversation panel now resolves the splitter gesture before rendering an exact width. It is either a fixed 76px avatar rail or an expanded 320–440px list. Inward dragging below the readable minimum collapses immediately; outward dragging from compact reopens at the minimum. A 12px direction-change guard keeps a held drag stable while the pointer remains in the width gap.

## Changes

- `ui/conversation_list/layout.rs`: explicit splitter with stable identity, exact panel size, normalization of old saved widths, gesture reversal handling, resize cursor/highlight, and preserved search expansion.
- `interaction_tests.rs`: measure the current allocated panel rectangle, replacing persisted-state measurement that missed the in-progress bug; update the obsolete drag-lock expectation.
- `panel_snap_tests.rs`: exercise every rendered drag frame, held pointer, release, direction reversal, further outward resizing, navigation-rail offsets, saved narrow widths and dark/light captures.
- `density_tests.rs`, `menu_tests.rs`: use the newly supported 320px minimum for expanded layouts.
- `specs/002-chat-list-usability/spec.md`: record the user-corrected behavior.

## Local Verification

Before the fix, live drag/reversal reproduced an invalid 319px frame and compact drag could not reopen. The saved-width fixture initially hit an egui texture-delta lifecycle assertion; priming the harness before its state-injection frame corrected that fixture. After the fix, all 36 conversation interaction tests pass, including focus, menus, reactions, pinned ordering and navigation.

## Deviations from Assessment

None. The user additionally reported the account-avatar badge border; its separate assessment and small paint-order fix are recorded in `../nav-avatar-status-border/` and included in the same release.

## Follow-ups

Run the complete application regression, inspect the synthetic render captures, and package Windows 1.0.7 for user acceptance. Commit/push is not part of this follow-up.
