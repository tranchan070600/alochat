# Bug Fix: Account avatar border behind online badge

- **Slug**: nav-avatar-status-border
- **Fixed**: 2026-12-09
- **Assessment**: ./assessment.md
- **Status**: applied

## Changes

`ui/nav_rail.rs` draws the account image, then its existing circular border, then the online dot and background separator. `ui/avatar.rs` exposes the existing indicator painter to sibling UI modules so geometry/colors remain shared. Profile click/context-menu behavior and disconnected state are unchanged.

## Verification

The existing 36 conversation interaction tests, including navigation, pass. Synthetic dark/light captures and the full application regression are recorded in `test.md` after completion.

## Deviations and Follow-ups

No deviation from assessment. Include the correction with the panel snapping change in Windows 1.0.7.
