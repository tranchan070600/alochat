# Bug Verification: Avatar status badge layering

- **Slug**: nav-avatar-status-border
- **Tested**: 2026-12-09
- **Assessment**: ./assessment.md
- **Fix**: ./fix.md
- **Result**: verified

Inspected actual egui captures in both themes and both panel modes from `../chat-panel-drag-snap/previews/`. The account avatar's white outline ends behind the background-colored badge separator; no white stroke crosses the green dot. The final full application library regression passed 370 tests, including the existing navigation behavior tests. A separate unit test was not added for this small paint-order correction.

Synthetic captures use a placeholder avatar with the same outline/indicator geometry. The user subsequently approved the installed 1.0.7 build and requested commit/push; no automated interaction with their account photo was performed.

Windows 1.0.7 was built, packaged and installed with the panel correction. See `../chat-panel-drag-snap/test.md` and `dist/installation-1.0.7.json` for release and profile-preservation evidence.
