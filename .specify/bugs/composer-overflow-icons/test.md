# Bug Verification: Composer More menu icons

- **Slug**: composer-overflow-icons
- **Tested**: 2026-12-10
- **Assessment**: ./assessment.md
- **Fix**: ./fix.md
- **Result**: verified

## Summary

The production egui popup renders every top-level action with its leading icon and consistent alignment. All ten relevant interaction checks passed; nested menus, draft preservation, disabled actions and short-window scrolling remain usable.

## Checks Performed

Commands use the configured Windows Rust toolchain and `--manifest-path vendor/zalo-rust/Cargo.toml`.

| Check | Command / Action | Result | Notes |
|-------|------------------|--------|-------|
| Focused interactions | `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib composer_menu_tests -- --test-threads=1` | pass | 4 tests; 9.46s. |
| Existing narrow-layout regressions | Same command with `responsive_tests` filter | pass | 6 tests; 23.71s, including narrow overflow picker and nested timer menu. |
| Visual reproduction | Inspected actual egui mesh captures with synthetic state | pass | Dark/light menu, short-window top/bottom, Recent Files submenu; icons, labels and chevrons align. |
| Diff integrity | `git diff --check` | pass | No whitespace errors. |

Logs: `dist/composer-menu-tests.log`, `dist/composer-menu-responsive-tests.log`.
Captures: `dist/composer-menu-previews/composer-menu-{dark,light,recent-files}.png` and `composer-menu-short-{dark,light}-{top,bottom}.png` (ignored local artifacts).

Initial test assertions incorrectly treated background draft persistence/sticker suggestions as action commands and assumed clicking a disabled row kept the popup open. The final fixtures disable unrelated sticker suggestions, validate/separate draft persistence and reopen each disabled-action scenario. No production changes were needed for these fixture issues.

## Residual Risks

- Validation used production UI code with a stub runtime, not the user's account. Native file/camera dialogs and remote operations were not executed.
- Existing compiler warnings remain in unchanged runtime/state/voice code and workspace metadata.
- No new installer was built or installed; the existing accepted 1.0.8 installation is unchanged.

## Recommendation

The reported UI defect is resolved in source. Build/install and commit/push require their own user request.
