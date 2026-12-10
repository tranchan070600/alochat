# Bug Verification: Chat navigation and narrow-window controls

- Slug: chat-navigation-narrow-layout
- Tested: 2026-12-10
- Assessment: ./assessment.md
- Fix: ./fix.md
- Result: verified (source-level UI interactions and rendering)

## Checks performed

| Check | Result | Evidence |
|---|---|---|
| Active Messages reset | Pass | Priority/search/extra/date/label reset, scroll to top, draft and selection retained in expanded and avatar layouts |
| Divider toggle | Pass | Repeated 76px/320px toggles, separate hit target, subsequent drag resize/collapse, draft retained |
| Narrow header/composer | Pass | Real accessibility bounds do not overlap; long group names, labels, mic and translation suggestion; widths 680/760/960/1400 |
| Overflow actions | Pass | Actual pointer clicks open popout/GIF; timer submenu stays open and emits the selected TTL command to the synthetic receiver |
| Long list names | Pass | Names truncate before timestamp/more and short names retain the same left edge |
| Popout/large text | Pass | 360px popout at maximum font scale; header/toolbar separated; always-on-top action works |
| Visual inspection | Pass | Actual egui triangle captures inspected in dark/light, narrow/expanded/avatar modes and nested menus |
| Full app library suite | Pass | 376 passed, 0 failed, 0 ignored; 103.80s |
| Whitespace check | Pass | `git diff --check` |

## Commands and evidence

`cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib -- --test-threads=1`

Final log: `dist/chat-navigation-narrow-final-tests.log`. Targeted UI log: `dist/chat-navigation-responsive-tests.log` (6 passed). Render captures: `dist/ui-navigation-narrow/responsive-*.png`.

The first full run reported one false match in the old reaction rectangle helper: the new divider toggle shared its color/height. Scoping that matcher to the conversation area preserved the original reaction-count/containment/action assertions; the final full run passed. Existing unrelated compiler warnings remain in runtime/state/voip_bridge.

## Limits and recommendation

The screenshots and pointer journeys use production egui code with synthetic conversations and a mock command sink. No real chat message was sent and no account data was modified. The installed native release was not replaced or visually retested; no new release package, commit or push was requested for this correction. Source changes are ready for packaging and user acceptance.

## Authorized installation follow-up — 2026-12-10

The user subsequently requested uninstalling the old version and installing the new build. Release 1.0.8 built successfully in 13m49s. The x64 ZIP contains only the expected four program/license files and its executable hash matches the release. Inno Setup completed successfully.

Uninstalled registered 1.0.7 and installed 1.0.8; both installers exited 0, without a restart requirement. The installed executable matches the validated release, registry reports 1.0.8, and desktop/Start Menu shortcuts exist. All eight database/session files checked retained their length and SHA-256 across uninstall/install before first launch. Opened the installed executable and rechecked its responsive window titled AloChat.

Evidence: `dist/verification-1.0.8.json`, `dist/installation-1.0.8.json`, `dist/build-1.0.8.log`, and install/uninstall logs. Installer: `dist/AloChat-1.0.8-windows-x86_64-setup.exe`.

## User acceptance — 2026-12-10

The user confirmed the installed build works correctly and explicitly requested committing the changes and pushing to `feat/windows-support` on their fork. The five changed production source files still match the SHA-256 values captured during release validation. No source changes followed the successful 376-test regression run.
