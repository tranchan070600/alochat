# Windows UI follow-up 1.0.3

Date: 2026-12-08. Scope: active-tab reselection, clearer conversation filter tabs, and the icon-based conversation context menu. The accepted 1.0.2 work and installation evidence remain in `verification.md`.

## Interaction and visual checks

- Focused real-egui interaction suite: **15 passed, 0 failed**. This includes the previous collapse, composer-focus, return-to-top and pinned-drag checks, plus six new tab/menu tests.
- Active Messages reselection returns to the top in normal and compact layouts while preserving selected chat, draft and previous-thread state. All four active primary filters retain their filter and draft. Actual Cloud-to-Messages switching still restores and reveals the previous conversation.
- Menu interactions verify pin and timed-mute commands, the existing delete confirmation, Escape dismissal, label alignment/spacing in dark/light/compact/narrow layouts, and scrolling to destructive actions in a 720x440 window.
- Inspected actual egui meshes rasterized by the test-only preview helper with native Windows Vietnamese fonts: dark/light menus and tabs, avatar-only menu, 248-pixel conversation panel and small-window menu. Tabs wrap without clipping; classification has its own row; menu icons, labels and submenu arrows align; destructive actions remain distinguishable.
- Native egui buttons preserve hover/focus behavior. The menu retains all 12 previous command variants, four confirmation variants and five modal variants. Conditional cloud/group/user actions and label-toggle handlers were reviewed after extraction. Right-click, row-more and compact-row context routes share the same renderer.
- Preview artifacts: `dist/previews-1.0.3/`. These contain synthetic conversation data only. The preview renderer is compiled only for tests and introduces no dependency.

Focused log: `C:/Users/Admin/.codex/tools/zalorust-windows/ui-1.0.3-focused.log`.

## Regression and release

Full application library regression: **344 passed, 0 failed** (`cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib -- --test-threads=1`, 93.23s). Log: `C:/Users/Admin/.codex/tools/zalorust-windows/ui-1.0.3-regression.log`. The suite includes theme/contrast and existing chat behavior checks. Build warnings concern existing unused workspace metadata, assignments and functions; no new menu/tab warnings were emitted.

Release build passed with `ALOCHAT_VERSION=1.0.3` and the isolated `release-target`: `cargo build --locked --release --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app` (13m 35s). Packaging passed with `python scripts/package-windows.py release --target-dir C:/Users/Admin/.codex/tools/zalorust-windows/release-target --installer --iscc C:/Users/Admin/.codex/tools/zalorust-windows/inno/ISCC.exe`; Inno Setup compilation took 18.640s. The unchanged manifest also reports its existing unused `egui_extras` dependency warning.

- Versioned installer: `dist/AloChat-1.0.3-windows-x86_64-setup.exe`, 18,325,116 bytes. The canonical installer has identical bytes.
- Portable ZIP: `dist/AloChat-windows-x86_64.zip`, 23,743,427 bytes.
- App PE architecture: x86_64. App FileVersion/ProductVersion: `1.0.3`. Setup FileVersion: `1.0.3.0`, ProductVersion: `1.0.3` (trimmed resource strings).
- ZIP CRC passed. Exactly four entries (`ZaloRust.exe`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`) match their source bytes. The app hash differs from 1.0.2.
- `dist/SHA256SUMS.txt` records hashes for both installer names and the ZIP. Build/packaging/verification logs are `build-1.0.3-release.log`, `package-1.0.3.log` and `package-1.0.3-verification.json` under `C:/Users/Admin/.codex/tools/zalorust-windows/`.

```text
80b449d52f2deec570d60cc1258ef00734e446e48116dfccefc5f89554ffa791  AloChat-1.0.3-windows-x86_64-setup.exe
57546301e520b161d9ffa08ffd7f3d913888fc72ab6a81589b5549b522810c65  AloChat-windows-x86_64.zip
92e83f1f002e82f6fec3a00cfdb8a5975ca8327e28634a7d12410f75c24e4d15  ZaloRust.exe
```

The previous versioned/canonical 1.0.2 installers and checksum file were copied to `dist/1.0.2/` and compared byte-for-byte. The old canonical portable ZIP was already absent, so it could not be archived.

## Requirement review

The four 1.0.3 requirements are implemented and covered above; the six original requirements retain their accepted 1.0.2 evidence and affected UI regression coverage. All 13 tasks are complete. The five constitution principles are satisfied: no platform/data-format change, synthetic test accounts, actual Windows build/tests, focused native UI modules with existing dependencies, and local packaging without publishing. Native user acceptance of 1.0.3 remains a separate activity.

## Limits

The automated UI checks execute real egui layouts and events with synthetic accounts, without opening a native window or accessing the user's account. The rendered previews verify layout rather than native GPU/window-manager behavior. Manual acceptance of the 1.0.3 UI is pending; 1.0.2 acceptance does not imply 1.0.3 acceptance. No commit, push or remote publication is included.

## Requested installation

On 2026-12-08 the user explicitly requested installation and reopening for testing. The verified 1.0.3 installer completed with exit code 0, with no Windows restart required. The installed `C:/Users/Admin/AppData/Local/Programs/AloChat/ZaloRust.exe` reports version `1.0.3` and SHA-256 `92e83f1f002e82f6fec3a00cfdb8a5975ca8327e28634a7d12410f75c24e4d15`, matching the verified release. The app reopened and exposed a responding native window titled `AloChat`. Installer evidence: `C:/Users/Admin/.codex/tools/zalorust-windows/install-1.0.3.log`. The user can now test the tab and context-menu changes.

## Superseded by 1.0.4

The user's layout feedback was addressed in 1.0.4, which was subsequently installed and accepted. The user then requested removal of the 1.0.1–1.0.3 release artifacts and 1.0.3 preview images. Paths and checksums above are historical verification evidence; the current artifacts are described in verification-1.0.4.md.
