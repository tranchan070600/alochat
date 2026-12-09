# Bug Verification: Panel snaps during live bidirectional dragging

- **Slug**: chat-panel-drag-snap
- **Tested**: 2026-12-09
- **Assessment**: ./assessment.md
- **Fix**: ./fix.md
- **Result**: verified

## Checks

| Check | Result | Evidence |
|-------|--------|----------|
| Live reproduction before fix | Failed as expected | Rendered 319px gap widths during inward/reversed dragging; compact outward drag stayed 76px. |
| Focused conversation interaction suite | Passed | 36 tests, including the 4 initial snap tests and existing focus/menu/reaction/navigation/row-drag behavior. |
| Full application library regression | Passed | Final run: 370 passed, 0 failed, 0 ignored; 97.44 seconds. |
| Additional repeated-layout-pass regression | Passed | `snapping_and_release_survive_a_second_layout_pass`: collapse, reopen, hold and release remain stable; the harness asserts that two layout passes actually completed. |
| Synthetic visual inspection | Passed | Inspected `snap-minimum-dark/light.png` and `snap-avatar-dark/light.png` from actual egui rendering. Minimum mode shows avatar/title/preview/date/unread and filters on one row; compact remains 76px. |
| Source checks | Passed | `git diff --check`; rustfmt for the focused new module and modified layout module. |

Commands use `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib` with the appropriate test filter and `-- --test-threads=1`. Captures are under ignored `previews/`; logs are in this bug directory. The final full suite includes the additional repeated-layout-pass test and all 37 conversation interaction tests.

## Limits

All interaction sequences use synthetic state and the production egui code. No contact messages were sent. Native user acceptance remains separate from these checks. The saved-width baseline fixture initially discarded an unhandled texture delta; priming its context corrected that fixture before post-fix verification.

## Recommendation

The revised snapping behavior is verified. Include it in Windows 1.0.7 with the account-avatar border correction and provide the build for user acceptance.

## Windows release and installation

- Release build succeeded in 14m 27s with `ALOCHAT_VERSION=1.0.7`; Inno Setup packaging succeeded in 25.547 seconds. Binary and installer resource versions are 1.0.7 and 1.0.7.0.
- `dist/AloChat-1.0.7-windows-x86_64-setup.exe`: 18,345,561 bytes, SHA-256 `aa55e7c45b7f60988bdf1cf3161f1e810fee6084bfaa5a433f1aa0ed34ffcff4`.
- `dist/AloChat-1.0.7-windows-x86_64.zip`: 23,740,307 bytes, SHA-256 `52b8c83cf8f8d33d526b925ba8016edce6d2120ee3de8df72e0c88661c9642e9`. ZIP integrity and allowed contents passed; packaged executable matches the release binary hash.
- Continuing the user's authorized installation/testing workflow, removed 1.0.6 and installed 1.0.7 successfully (both exit 0). Installed binary hash matches `85c54ebb770f2d0f643359fdf0b7e8bead3fce97cc484a38487866c41ba0e8a6`.
- Fingerprints of 8 database/session/index files, including 2 databases, were unchanged across uninstall/install before launching the new version.
- Evidence: `dist/verification-1.0.7.json`, `dist/installation-1.0.7.json`, installation/uninstallation logs, and `dist/SHA256SUMS.txt`. The user subsequently approved the installed build and requested committing and pushing the changes to the fork's `feat/windows-support` branch on 2026-12-09.
