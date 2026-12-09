# Bug Fix: Compact conversation toolbar and rows

- **Slug**: chat-list-density (reused from the assessment)
- **Fixed**: 2026-12-08
- **Assessment**: ./assessment.md
- **Status**: applied

## Changes

- `conversation_list.rs`: search region 64→44px, vertical search padding 16→6px; fixed classification/more controls share one row with the primary tab strip. Classification uses a Tag icon below 390px. Overflowing tabs support horizontal wheel/drag input. Explicit 32px row alignment keeps icon/text controls centered. The primary filter helper retains the same filter handlers and reselect action.
- `layout.rs`: remove inherited top-level vertical gaps inside the conversation panel.
- Chat rows use 60px at normal font size, 2px between rows and 6px inner vertical padding. Avatars remain 48px. Keep the original 82px maximum row height so enlarged text fits. Virtualized rows and compact rows use the same height calculation.
- `density_tests.rs` and interaction harness: three real-egui tests cover one-row layout/row stride at 440/344/248px, classification/overflow interaction, and the largest supported text size. Existing menu, focus, collapse, scrolling and pin-drag tests remain intact.

## Local verification

The final focused interaction run passed **18 tests, 0 failures**, including three new density tests. Native egui renders use synthetic data and Windows Vietnamese fonts. `git diff --check` passed. Detailed visual and regression results are recorded in `test.md` after validation.

## Deviations from assessment

No scope expansion. A vertical alignment defect found during the first test/render pass was corrected by reserving the shared toolbar height before placing controls. The original upper row-height limit is preserved for accessibility; only the normal-density height and gaps decrease.

## Follow-up

Run affected app regressions, inspect the final variants and build/verify the local 1.0.4 installer. Do not alter the running installation during automated checks.
