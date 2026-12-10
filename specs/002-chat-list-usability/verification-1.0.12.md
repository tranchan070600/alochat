# Windows 1.0.12 delivery verification

Date: 2026-12-10, Asia/Saigon. The user authorized building, uninstalling the old app, reinstalling and opening the new version for testing. The reaction-strip follow-up was added before the build.

## Included changes and validation

- Composer automatically grows upward to fit wrapped text/placeholder content, including short windows and popouts (4 focused tests and inspected production renders).
- Classification colors support picker, RGB and HEX for create/edit; all eight preset colors and their order remain (5 focused tests and inspected dark/light/scaled renders).
- GIF response parsing supports nested normal/preview media and `data_list`; loading has timeout, explicit errors and retry (6 protocol tests, 5 runtime/UI/decoding tests; synthetic fixtures only).
- Quick/extended reaction strips remain open after repeated clicks, close on pointer leave, retain position through count updates and do not flip sides when expanding (2 focused production-UI pointer tests; inspected rendered output).
- Final UI interaction suite: **70 passed**, zero failed, 60.76s. Command: `cargo test --locked --offline --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib ui::conversation_list::interaction_tests -- --test-threads=1`. Log: `dist/ui-regression-1.0.12.log`.
- Earlier affected conversation/UI suite: 78 passed before the reaction follow-up. Detailed evidence: `verification-custom-colors-composer-gif.md` and `.specify/bugs/reaction-popover-repeat/test.md`.

## Build and package

Source baseline is `a5964b18e60836d75f68147d113b642f8f85a3a0` plus the uncommitted changes above, on `feat/windows-support`. All 123 tracked/untracked source, asset and packaging fingerprints still match `dist/source-1.0.12-before.json` after compilation.

- Release build passed (exit 0) in 14m22s using the existing isolated cache, locked/offline dependencies and `ALOCHAT_VERSION=1.0.12`. Existing warnings only. Log: `dist/build-1.0.12.log`.
- Existing package script and isolated Inno Setup produced `dist/AloChat-1.0.12-windows-x86_64-setup.exe` (18,433,270 bytes) and `dist/AloChat-1.0.12-windows-x86_64.zip`.
- Binary/setup versions are 1.0.12. ZIP contains exactly the executable, README, LICENSE and THIRD_PARTY_NOTICES; its binary hash matches the release.
- Binary SHA-256: `01099C6F53D7D4F0055A62B5EDF689BD07B0680878E1FD1504FD38408FBB9EBC`.
- Installer SHA-256: `B20F1415313DBB119FD961DD6B70547FFB231FFD4B88A3F708BF011D28B5A721`.
- Evidence: `dist/verification-1.0.12.json`, `dist/package-1.0.12.log`.

## Uninstall, install and startup

- Closed only the registered installed app, uninstalled 1.0.11 (exit 0), confirmed its executable was removed, then installed 1.0.12 (exit 0).
- Installed binary matches the verified release hash. Registry version and Desktop/Start menu shortcuts are correct; no restart is required.
- All eight database/session-file fingerprints were identical before and after reinstall, checked before launching the new version.
- Opened the installed app and confirmed a responsive `AloChat` window. A separate follow-up process check is stored in the installation report.
- Evidence: `dist/installation-1.0.12.json`, `dist/uninstall-1.0.11-to-1.0.12.log`, `dist/install-1.0.12.log`.

## Acceptance limits

Automated GIF/reaction checks used synthetic data; the agent sent no message or reaction to a real conversation. This delivery does not claim to resolve the separately reported Samsung mobile-sync failure.

## User acceptance

On 2026-12-10 the user confirmed that testing was successful and explicitly requested committing the changes and pushing them to `feat/windows-support` on their fork, `tranchan070600/alochat`. This records overall acceptance without inventing individual live-service test results.
