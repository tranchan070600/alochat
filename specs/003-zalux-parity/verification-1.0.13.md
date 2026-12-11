# Verification — AloChat 1.0.13

Date: 2026-12-10. Working checkout: `feat/zalux-r-parity` at `C:/Users/Admin/.codex/worktrees/zalux-r-parity/ZALO_RUST`.

## Requested scope

Build/install the current changes and add a persistent collapse/expand control for the navigation and category rails. In Messages, the compact layout keeps the existing avatar above All chats and category folders in one fixed-width rail; the expanded layout restores the original navigation and category rails. The current conversation, folder selection and draft must survive toggling.

## Tests and render inspection

- Application suite: **445 passed, 0 failed** (`dist/app-regression-1.0.13.log`), run serially because theme/font settings are global.
- Final compact-navigation interaction rerun: **3 passed, 0 failed** (`dist/navigation-merged-tests.log`). Checks toggle persistence, folder/chat/draft preservation, folder reordering, a short window with font scale 150%, scrolling to the last long folder name, and keyboard expansion.
- Windows packaging suite: **8 passed** (`dist/package-tests-1.0.13.log`).
- Inspected final `navigation-merged-dark.png`, `navigation-merged-short-scaled.png`, and the expanded capture in `dist/parity-preview/`. These are renders of the production egui layout with synthetic data, not screenshots from the installed account. The compact rail uses the sidebar palette for readable folder labels in light mode.
- One earlier focused-test attempt failed at linking because the full test executable was still running; the sequential rerun above completed successfully.
- Fingerprints of 169 source/build inputs matched `dist/source-1.0.13-before.json` while the release build was running.

## Build and installation

- `cargo build --locked --offline --release --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app` completed successfully in **11m 58s**, with `ALOCHAT_VERSION=1.0.13` and the default feature set. Optional SQLCipher is not enabled and no live-profile encryption migration is performed. Log: `dist/build-1.0.13.log`.
- All 169 fingerprinted source/build inputs still matched after the build. `git diff --check` passed. Compiler warnings remain; no build errors.
- `scripts/package-windows.py release --target-dir C:/Users/Admin/.codex/tools/zalorust-windows/release-target --installer --iscc C:/Users/Admin/.codex/tools/zalorust-windows/inno/ISCC.exe` completed successfully. Log: `dist/package-1.0.13.log`.
- Versioned installer: `dist/AloChat-1.0.13-windows-x86_64-setup.exe`; ZIP: `dist/AloChat-1.0.13-windows-x86_64.zip`. Installer PE product version is 1.0.13 (Inno pads the metadata string with spaces, trimmed for comparison).
- ZIP contains exactly `ZaloRust.exe`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`; its executable matches the release executable. No profile files are packaged.

| Artifact | SHA-256 |
|---|---|
| Release and installed executable | `18567514CDC923E65B77F33F99488A09EEAA99BD6A465AF9C15766A6162155D0` |
| Installer | `6B916EE4C63CA952F69E9C669BE69C85BE2959DBFE03F96DF44F2D0C78682B50` |
| ZIP | `B0B6FE39436B6C01F278B58394FC9B50BA481EE2D192A57F42A712A1904AFD84` |

- Kept the original 1.0.12 executable/support files and a verified offline profile backup under ignored `dist/rollback-1.0.12/`. The installed application was already stopped when the backup began; no process needed forced termination.
- Uninstalled 1.0.12 using its registered Inno uninstaller: exit 0; old executable and uninstall registration were removed. The profile directory remained present.
- Installed 1.0.13 silently: exit 0; exactly one HKCU AloChat entry reports 1.0.13. Installed executable version/hash match the release. The Start menu shortcut targets the installed executable.
- Before starting the new app, **all 2,583 profile files** and their count matched the pre-uninstall SHA-256 inventory. The inventory and backup stay local in ignored `dist/`; their account-specific paths/content are not included in tracked documentation.
- Launched `C:/Users/Admin/AppData/Local/Programs/AloChat/ZaloRust.exe` at approximately 17:40 Asia/Saigon. Follow-up process inspection confirmed title `AloChat`, a nonzero main-window handle and `Responding=true`. Kept the app running for user testing. Installer, uninstaller and launch results are recorded locally in `dist/`.
- Live desktop capture could not run: Computer Use failed twice, including after kernel reset, with `windows sandbox failed: permission path cannot be represented losslessly`. Therefore installed-window interaction/visual inspection is **not** claimed; GUI behavior was checked through the production egui test harness, and the installed app through file/registry/process evidence.
- Original checkout `F:/Java/ZALO_RUST` remains unchanged. No commit, push or publication was performed.

## Reinstall verification — 2026-12-10, 18:53 Asia/Saigon

- Rebuilt the current source with the same locked/offline release command: success in 11.43s. Packaged again successfully. Source fingerprints and executable SHA-256 are unchanged from the tested 1.0.13 release above, so the unaffected application test suites were not repeated.
- Saved a separate application/profile rollback copy, then uninstalled the existing 1.0.13 installation and installed the rebuilt package. Both operations returned exit code 0; the old executable and registration were checked absent between operations.
- Verified the installed executable hash, version, registration and Start menu shortcut. All **2,590 profile files** matched the pre-uninstall SHA-256 inventory before launching the app.
- Launched at 18:53:38; the process exposed the `AloChat` window with a nonzero handle and `Responding=true`. Left the app running for user testing. No claim of live screenshot/UI interaction validation is made.
- Logs, artifact checks, profile inventories and rollback copy are local under ignored `dist/reinstall-1.0.13-1796903395333/`.

## Outstanding parity limits

User acceptance on 2026-12-11: the user reported that testing was successful and requested committing the changes and pushing them to `feat/windows-support` on the fork. This confirms their tested build; the broader parity limits below remain open.

This release does not complete all Zalux parity items. Native independent calling, Linux packaging, live SQLCipher migration/recovery, hidden-chat PIN hardening, production update signing configuration and device-backed sync/media validation remain tracked in `tasks.md` and `review.md`. Do not infer service/device validation from local test results.
