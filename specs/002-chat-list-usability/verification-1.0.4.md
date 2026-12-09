# AloChat Windows 1.0.4 verification

Date: 2026-12-08. Branch: feat/windows-support. Delivery: local build, installed and accepted by the user. The user explicitly authorized committing and pushing the reviewed changes to the fork's feat/windows-support branch on 2026-12-09.

## Included changes

- Dense search/filter header: tabs plus classification/more controls share one row; narrow panels retain accessible overflow tabs. Normal chat rows use 62px stride with 48px avatars.
- Message menus share icon/text/chevron layout with conversation menus, keep all command/permission branches and scroll on short windows.
- Correct typed hover memory retains the message owner while moving into toolbar, popup and submenu. Reaction action is first.
- Compact reaction pills sit inside the lower-left bubble footer for both directions and media/album rendering. Preserve toggle/details and readable time; invalidate measured outgoing width when reactions change.

## Verification

- Full app library regression: **353 passed, 0 failed** (127.67s, single thread).
- After test-only improvements to actual reaction fixtures and short-menu scrolling, focused message suite: **6 passed, 0 failed** (30.34s). Production source unchanged after the full regression run.
- Actual egui pointer/keyboard/layout checks and inspected synthetic dark/light/narrow, enlarged text, photo/album and many-reaction previews under dist/previews-1.0.4/.
- Release build with ALOCHAT_VERSION=1.0.4: succeeded in **12m 15s**. Existing warnings about license, unused assignments/dead code and unused egui_extras dependency remain.
- Packaging script with Inno Setup: succeeded; compiler stage 21.343s.
- App PE machine: **0x8664 (Windows x64)**. App and setup product versions: **1.0.4**; file versions checked as 1.0.4 / 1.0.4.0.
- ZIP CRC passed; exactly four entries (EXE, README, LICENSE, THIRD_PARTY_NOTICES), all byte-identical to packaging inputs.
- Canonical/versioned packages byte-identical; checksums recorded in dist/SHA256SUMS.txt and machine-readable dist/verification-1.0.4.json.
- Previous 1.0.3 canonical packages were checked byte-for-byte against dist/1.0.3/ before replacement.
- Final git diff --check passed before delivery; the staged diff is checked again before committing.

## Artifacts

- dist/AloChat-1.0.4-windows-x86_64-setup.exe — 18,330,131 bytes; SHA256 e4acee5ad651a1b9e53384a0c9912af317de6a88c0e973c088d495bb26b27f47.
- dist/AloChat-1.0.4-windows-x86_64.zip — 23,721,037 bytes; SHA256 f44f567089f15c6bcd67673f330a429478a59bee763f87dcdbf4b51d0d37cbf1.
- App SHA256: d1dbf857f91decee56ee79ca6c19db17f8d4a28a028f738f75161183edefc234.

Logs under C:/Users/Admin/.codex/tools/zalorust-windows/: ui-1.0.4-regression-final.log, ui-1.0.4-messages-final.log, release-1.0.4.log, package-1.0.4.log.

## Acceptance limit

Automated tests use isolated synthetic data and actual application egui code, not the user's account. Media previews use placeholders. The user subsequently requested installation. The 1.0.4 installer exited 0 on 2026-12-08, with no Windows restart required. Installed product version and SHA256 match the verified release executable. Launched the installed application; native window title AloChat is responding (PID 20272). The user subsequently confirmed that the installed version works correctly. Installation log: C:/Users/Admin/.codex/tools/zalorust-windows/install-1.0.4-20261208.log.

## Accepted version and cleanup

After accepting 1.0.4, the user requested removal of older release artifacts. Installers/archives for 1.0.1–1.0.3 and the 1.0.3 previews were removed from dist; the 1.0.4 installers, ZIPs, verification files, previews and installed executable were preserved, with their file hashes rechecked. Historical artifact references in the 1.0.3 report describe the earlier build and are no longer available locally. Generated installers and previews remain outside Git.
