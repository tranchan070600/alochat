# Windows 1.0.9 delivery verification

Date: 2026-12-10, Asia/Saigon. User explicitly requested building the latest changes, uninstalling the old app, installing the new version and opening it for testing.

## Delivered changes

- Composer More menu icons, grouping and bounded scrolling.
- Classification-backed chat folder column and existing classification management.
- Prominent unread badges on conversation filter tabs.
- Independent conversation/profile/history loading, stale-selection protection and bounded transient retries; avatar capacity and idle retry wakeups.
- Mobile history sync inactivity termination, guarded completion and explicit partial/error outcomes.

## Build and package

- `cargo build --locked --release --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app` with `ALOCHAT_VERSION=1.0.9` and the existing isolated release target: passed in 14m 16s.
- Existing compiler/workspace warnings remain. No build errors.
- `scripts/package-windows.py` produced the Windows x64 installer and portable ZIP using the existing Inno Setup compiler.
- Release executable and installer version resources verified as 1.0.9.
- ZIP entries exactly: `ZaloRust.exe`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`; archived executable SHA-256 matches the release executable.
- Installer: `dist/AloChat-1.0.9-windows-x86_64-setup.exe`, 18,367,928 bytes.
- Portable archive: `dist/AloChat-1.0.9-windows-x86_64.zip`, 23,781,486 bytes.
- Release executable SHA-256: `AC4C53BA2C805A3BAFC3AFCC60BA38FCFA264276BD28ABFA56F0E4143D79F4F4`.
- Installer SHA-256: `BB4F6046EF0751EF73CCD3B679E7D00FA9E8F0A5A34249A35334D59D6B67A422`.
- Detailed package and source hashes: `dist/verification-1.0.9.json`.

## Installation observed

- Registered installation path verified as `C:\Users\Admin\AppData\Local\Programs\AloChat`; the registered uninstaller was used.
- Previous version 1.0.8 removed successfully; uninstall exit code 0 and old executable absence verified.
- Verified 1.0.9 installer completed with exit code 0. Installed executable hash matches the validated release.
- Six profile/database/session files were fingerprinted after closing the old app and compared before opening the new app: all unchanged.
- Exactly one AloChat registration reports 1.0.9. Desktop and Start menu shortcuts exist. No Windows restart required.
- Installed app launched successfully. Follow-up process check confirmed executable path, nonzero window handle, window title `AloChat` and `Responding=True`.
- Logs: `dist/uninstall-1.0.8-to-1.0.9.log`, `dist/install-1.0.9.log`; structured report: `dist/installation-1.0.9.json`.

## Validation and limits

- Full application library suite before final focused changes: 398 passed, 0 failed (`dist/latest-changes-lib-tests.log`).
- Final conversation-selection tests: 6 passed, including real loopback history/profile/PNG requests, superseded selection and transient recovery (`dist/conversation-load-final-tests.log`).
- Final navigation tests: 3 passed (`dist/unread-tab-final-tests.log`).
- Production egui UI captures for composer menus, folders and unread badges were inspected earlier; evidence is in the related feature/bug reports.
- `git diff --check`: passed.
- Native installed-app content was not visually inspected. Process/window checks establish successful startup, not real-account acceptance of every feature. The intermittent account-specific conversation and sync incidents remain for the user's acceptance test.
- No live test messages were sent. No commit or push was performed for this delivery.

## Suggested acceptance checks

1. Open the composer More menu, switch classification folders and inspect unread tab badges.
2. Open and rapidly switch personal/group conversations; confirm avatars and content appear without reselecting the chat.
3. Run mobile message sync and confirm a terminal result is shown after completion or failure.
