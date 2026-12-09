# Bug Assessment: Account avatar border crosses the online dot

- **Slug**: nav-avatar-status-border
- **Created**: 2026-12-09
- **Source**: User feedback and the top-left avatar in their AloChat screenshot
- **Verdict**: valid
- **Severity**: low

The navigation rail draws an avatar including its online dot, then paints a white circular border over both. The border therefore crosses the green status indicator. Draw the account avatar without its dot, draw its border, then paint the existing status indicator and background-colored separator last. Reuse the shared indicator geometry; keep profile clicks/context menus and disconnected states unchanged. Relevant files are `ui/nav_rail.rs` and `ui/avatar.rs`. Verify with actual synthetic dark/light render captures and the existing navigation regression tests; no new behavior-only unit test is needed for this paint-order correction.
