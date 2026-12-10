# Windows 1.0.10 delivery verification

Date: 2026-12-10, Asia/Saigon. User explicitly requested uninstalling the old version, installing the latest build and opening it for testing.

## Included changes

Always-visible wrapped folder names, direct primary-button folder reordering through the existing classification save command, insertion feedback and edge scrolling. The related narrow-composer width correction keeps Send visible. Earlier 1.0.9 changes are retained.

## Build and package

- `cargo build --locked --release --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app` with `ALOCHAT_VERSION=1.0.10`: passed in 13m 34s using the existing isolated release cache.
- Existing compiler/workspace warnings only; no build errors.
- Rust source/manifest/lockfile hashes recorded before compilation still match after packaging.
- Windows x64 installer and portable ZIP produced using `scripts/package-windows.py` and the existing Inno Setup compiler.
- Release executable and installer version resources verified as 1.0.10.
- ZIP contains exactly `ZaloRust.exe`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`. Archived executable hash matches the release.
- Installer: `dist/AloChat-1.0.10-windows-x86_64-setup.exe`, 18,378,049 bytes.
- ZIP: `dist/AloChat-1.0.10-windows-x86_64.zip`, 23,787,263 bytes.
- Executable SHA-256: `004416B544F7557EC747BF30F1A0CA39D085398B8392D1F32DDF458134443B83`.
- Installer SHA-256: `E82F7D4D74EF8D3A7CF48FE28BA0FB3B9046AC7A04B2AE2AE1F8DDE5D0EE348B`.
- Detailed evidence: `dist/verification-1.0.10.json`, `dist/source-1.0.10-before.json`, `dist/build-1.0.10.log`, `dist/package-1.0.10.log`.

## Installation observed

- Confirmed the single registered per-user AloChat installation and its expected directory/uninstaller.
- Closed the exact installed app, uninstalled 1.0.9 successfully (exit 0) and verified the old executable was removed.
- Installed 1.0.10 successfully (exit 0); installed executable hash matches the validated release. Registration reports 1.0.10; Desktop and Start menu shortcuts exist.
- Eight database/session profile files were fingerprinted after closing the old app and compared before launching the new one: all unchanged.
- No Windows restart required. Launched the installed executable and verified a nonzero window handle, title `AloChat` and responsive process, including a follow-up check.
- Evidence: `dist/installation-1.0.10.json`, `dist/uninstall-1.0.9-to-1.0.10.log`, `dist/install-1.0.10.log`.

## Validation and limits

The final source revision passed 67 conversation-list/UI regressions before packaging; source hashes confirm no changes during the release build. Tests and visual evidence are documented in `.specify/bugs/folder-rail-usability/test.md`. Installed-app startup is verified; no test messages or account reorder requests were sent by the agent. At the installation handoff, no commit or push had been performed.

Suggested acceptance: drag folders up/down, inspect long names in a narrow window, and confirm chat selection/draft stay intact; check the saved order after reopening the app.

## User acceptance

On 2026-12-10 the user confirmed that testing was successful ("Tôi test ổn rồi") and explicitly requested committing the changes and pushing to `feat/windows-support` on their fork. Before committing, all recorded Rust source, manifest and lockfile hashes were checked against the installed 1.0.10 build and still matched.

## Subsequent sync report

Before the requested push, the user reported that the phone completed sync while the desktop displayed Cancelled. The follow-up is documented in `.specify/bugs/mobile-sync-false-cancelled/`. Its source changes and synthetic verification are separate from the earlier installed build and acceptance above. The 1.0.10 binaries were not rebuilt or replaced during this investigation.
