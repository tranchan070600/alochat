# Chat-list usability verification — 2026-12-08

Base: `c35aaf7`; working branch: `feat/windows-support`. Local package version: `1.0.2`, provided consistently through `ALOCHAT_VERSION` for build and packaging.

## Behavior and regression checks

- All 9 new interaction tests passed using actual egui list/chat widgets and synthetic data. Gestures cover stable resizing, avatar-only collapse/expansion, compact search reopening, row-to-composer focus, independent drafts, intentional search focus, hidden/empty states, return-to-top and pinned-row dragging in both widths. Dragging does not select a chat; unpinned drop targets are rejected.
- Three pin-order storage tests passed, including disk close/reopen, new messages, hidden pins, account isolation, equal group/direct IDs, membership refresh and stale/invalid moves.
- Full workspace suite exited 0: app 338 + protocol 183 + storage 129 = **650 passed**, 2 existing live-auth tests ignored. The final full run used `ALOCHAT_VERSION=1.0.2`.
- Windows packaging regression: `python scripts/test-package-windows.py`, **8 passed**.
- `git diff --check` passed. The new child modules and changed functions were formatted using the isolated toolchain's rustfmt. No unrelated module-wide formatting was applied.
- No new application dependency or profile/schema change was introduced. The runtime constructor is compiled only in tests; it captures commands without accessing accounts or starting storage/network workers.

## Requirement review

All six requirements in `spec.md` are accounted for by implementation and verification. Compact rows reuse existing selection and context actions, preserve hidden-chat filters, render unread counts and expose file-drop targets. The top control resets only the conversation ScrollArea, and its tests verify unchanged selection/draft. Pin moves persist the complete order atomically, including unseen pins; saved ordering is preserved by the existing conversation-refresh event path. The Windows release package is built and validated below, and the user has accepted the installed version.

## Windows package

Release build succeeded: `cargo build --locked --release --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app` (9m 27s), with `ALOCHAT_VERSION=1.0.2` and the isolated `release-target`. Packaging succeeded with `python scripts/package-windows.py release --target-dir C:/Users/Admin/.codex/tools/zalorust-windows/release-target --installer --iscc C:/Users/Admin/.codex/tools/zalorust-windows/inno/ISCC.exe` (Inno Setup compilation 14.7s).

- Installer: `dist/AloChat-1.0.2-windows-x86_64-setup.exe`, 18,317,038 bytes. The canonical `dist/AloChat-windows-x86_64-setup.exe` has identical bytes.
- Portable ZIP: `dist/AloChat-windows-x86_64.zip`, 23,739,036 bytes.
- App PE is x86_64; app FileVersion/ProductVersion are `1.0.2`. Installer FileVersion is `1.0.2.0`, ProductVersion is `1.0.2` (Inno resource strings have trailing spaces, trimmed for validation).
- ZIP CRC passed, with exactly `ZaloRust.exe`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`. Each entry matches its source byte-for-byte. The app binary differs from the preserved 1.0.1 package.
- The previous setup, ZIP and checksum file are preserved under `dist/1.0.1/`; their bytes were compared with the previous canonical artifacts before packaging.
- `dist/SHA256SUMS.txt` contains final hashes for both installer filenames and the ZIP.

SHA-256:

```text
4f15a627681c1ec9811cfd625c758107f908a9feb438c3ceb8f8ae1039c88a6f  AloChat-1.0.2-windows-x86_64-setup.exe
7bf66babb84ff608e3f5a9fbfd59d85700d2fa71cceaf32b4569d085a33fb6d9  AloChat-windows-x86_64.zip
0af387973d4e4eef2d9dccae049f6128ff10c6fdba135a8c75a1ca3ca552af07  ZaloRust.exe
```

Build, packaging and machine-readable verification logs are in `C:/Users/Admin/.codex/tools/zalorust-windows/`: `chat-ui-release-build.log`, `chat-ui-package.log`, and `chat-ui-package-verification.json`.

## Installation and user acceptance

On 2026-12-08 the user requested installation after setup could not close the background 1.0.1 process. After stopping that process, the same verified 1.0.2 installer completed with exit code 0 and no Windows restart required. The installed executable's version and SHA-256 match the tested release; AloChat reopened and exposed a responding window. Installation evidence is in `C:/Users/Admin/.codex/tools/zalorust-windows/install-1.0.2.log`.

The user subsequently confirmed that testing was successful and authorized committing and pushing the changes to the fork's `feat/windows-support` branch.

## Limits

Automated UI reproduction uses actual egui frames without a native window/GPU or live account. Native Windows acceptance was performed by the user after installation. Pin ordering is local per account, not synchronized to other devices. Native IME coverage and macOS execution were not independently verified. No remote PR or release publication is included in this handoff.
