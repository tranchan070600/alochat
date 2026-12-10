# Windows 1.0.11 delivery verification

Date: 2026-12-10, Asia/Saigon. User requested a new build containing the mobile-sync fix, uninstalling the old version, installing the new version and opening it for testing.

## Source and prior validation

- Source commit: `a5964b18e60836d75f68147d113b642f8f85a3a0`, on `feat/windows-support`.
- Includes session-scoped control delivery and separate explicit-cancellation/interruption handling; retains the 1.0.10 folder/UI changes.
- The final affected sync suite passed 32 tests before this delivery. Evidence: `.specify/bugs/mobile-sync-false-cancelled/test.md`.
- 103 Rust source/manifest/lockfile/packaging input hashes recorded in `dist/source-1.0.11-before.json` before compilation.

## Build and package

- Build passed in 10m 55s: `cargo build --locked --offline --release --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app`, using the existing isolated release cache and `ALOCHAT_VERSION=1.0.11`. Existing warnings only. Log: `dist/build-1.0.11.log`.
- Existing `scripts/package-windows.py` and isolated Inno Setup 6.7.4 produced the Windows x64 installer and portable ZIP. All 103 source/input hashes still match the snapshot.
- Executable and installer version resources verified as 1.0.11. ZIP contains exactly `ZaloRust.exe`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`; its executable hash matches the release.
- Installer: `dist/AloChat-1.0.11-windows-x86_64-setup.exe`, 18,375,658 bytes.
- Executable SHA-256: `3B65F29FCF475337E6AB7B5C39A0CB67D14385E120BB5E352F34E8B214ED4323`.
- Installer SHA-256: `1FA02C24F3FFDD75B851F0DC83BAAB0B2E7C220FB5F712A81B00A5CFFAC59290`.
- Evidence: `dist/verification-1.0.11.json`, `dist/package-1.0.11.log`.

## Installation

- Confirmed the single registered per-user AloChat installation, its resolved install directory and expected uninstaller before changing it.
- Closed the exact installed executable, uninstalled 1.0.10 (exit 0), and verified its executable was removed.
- Installed 1.0.11 (exit 0). Installed binary hash matches the validated release; version registration and Desktop/Start menu shortcuts are correct. No restart required.
- Eight database/session files were fingerprinted after closing the old app and compared after reinstall, before launch: all unchanged.
- Launched the installed app and observed a responsive window titled `AloChat`; follow-up process verification also passed.
- Evidence: `dist/installation-1.0.11.json`, `dist/uninstall-1.0.10-to-1.0.11.log`, `dist/install-1.0.11.log`.

## Acceptance limits

Real-account sync has not been initiated by the agent. Successful startup is separate from confirmation that the user's phone/account sync issue is resolved. The user will exercise that flow after installation.

During this build the user additionally reported failure on Android Samsung and clarified that it happens immediately at the start. The exact phone error text is not available. Before replacement, 1.0.10 retained a Cancelled outcome; this does not establish the cause of the Samsung report. Include Samsung's confirmation/start step in post-install acceptance; do not claim this separate observation resolved from the synthetic tests alone.
