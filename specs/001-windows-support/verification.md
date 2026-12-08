# Windows verification — 2026-12-08

Baseline: `6b0bc99` from `phucph1998/alochat`. Local branch: `feat/windows-support`.

## Executed checks

| Check | Observed result |
| --- | --- |
| Windows MSVC debug build | Passed, including the final app source |
| `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml --workspace` | 638 passed: app 329, protocol 183, store 126; 2 existing live-auth tests ignored |
| Final targeted `updater::tests` rerun | 5 passed after the last update-filename handling edit |
| `python scripts/test-package-windows.py` | 8 passed |
| Inno Setup 6.7.4 debug-package compilation | Passed; ZIP and setup executable generated |
| CI Inno bootstrap script | Executed successfully; downloaded compiler signature verified as Valid |
| GitHub workflow YAML / PowerShell parsing | Passed |
| `git diff --check` | Passed |
| Debug executable metadata | AloChat, product/file version 1.0.1, AloChat Desktop Client (Rust) |
| Debug startup smoke test | After 12 seconds: process alive, nonzero window handle, title AloChat, responding=true |
| Release startup smoke test | Process alive, title AloChat, responding=true; selected DirectX 12 on NVIDIA GeForce RTX 3060 Laptop GPU |
| Login UI acceptance | User explicitly confirmed that the login/QR screen is displayed |
| User installation acceptance | User confirmed: "tôi đã test cài chạy ổn" |
| Release installer install/uninstall | Both exited 0 in an isolated tools directory; installed executable SHA-256 matched the built binary; uninstall removed app files and preserved the profile |
| PE runtime dependencies | `dumpbin /dependents` confirms system DLLs plus VCRUNTIME140.dll; the required Microsoft Visual C++ x64 Redistributable is documented in README |

The failing Windows reminder test originally tried to deliver an OS notification. Its ledger assertions now run against an injected notification boundary, without requiring live COM registration or notification permission. It passes in the full suite.

The two ignored tests are `auth::tests::live_desktop_reqqr_captcha_and_countries` and `auth::tests::live_fetch_version_and_qr_generate`; they were already marked ignored upstream.

## Release artifacts

Optimized release builds passed with the repository's release profile (thin LTO, one codegen unit). The initial build took 16m49s. The final build, including the case-insensitive update-filename instruction, also passed (19m02s including time waiting for the first build's lock). The user successfully tested installation and startup of the first release package; the same installer source is used to package the final binary.

Artifacts are under `dist/`: `AloChat-windows-x86_64-setup.exe`, `AloChat-windows-x86_64.zip` and `SHA256SUMS.txt`. Final ZIP contents are checked against the actual final executable and README. Existing installed copies are not replaced automatically.

Final package verification passed: the ZIP contains exactly the executable, README, MIT license and third-party notices; all four entries match their source files and ZIP CRC checks pass. Both artifact hashes match `dist/SHA256SUMS.txt`. Installer size: 18,299,000 bytes; ZIP size: 23,696,821 bytes.

## Final scope review

Convergence found no actionable implementation gaps across 7 functional requirements, 4 success criteria, 9 acceptance scenarios, 7 implementation decisions, all 13 tasks and 5 constitution principles. Reviewed decisions cover workspace reuse, Python/Inno packaging, the isolated updater module, release metadata, root workflows, preserved profile/platform identities and local-only handoff. Findings: 0 missing, 0 partial, 0 contradicting and 0 unrequested; no convergence tasks were appended. T013 was subsequently marked complete as implementation bookkeeping after preparing the MR draft and recording this review.

This closes the local Windows contribution scope. It does not claim remote CI, macOS execution or real-account acceptance; those limits remain listed below.

## Limits and remaining manual acceptance

- Windows GUI capture tools (`node_repl` / Computer Use and CUA) could not initialize because the Windows sandbox rejected a permission path. Automated startup checks used process/window metadata and GPU logs; the user confirmed the login/QR screen visually. No automated screenshot is available.
- No real account was logged in. The startup test created local empty app state, but no `session.dat` or `accounts.dat`. Real login, messaging, calls, media and notification click-through still require account-based acceptance.
- No macOS host was available locally. Existing macOS packaging execution must be checked by its CI runner before merge.
- GitHub workflows were inspected and parsed locally, not dispatched on the remote repository.
- Executables/installers are unsigned. The Inno Setup compiler downloaded for local tooling was signature-verified; that does not sign the resulting AloChat app.
- Existing warnings about unused code/dependencies remain; no unrelated cleanup was made.

## Local environment and publication state

Rust stable 1.100.1, x86_64-pc-windows-msvc, Visual Studio 2022 Community C++/SDK/CMake, Inno Setup 6.7.4. Rust/tool/build caches live under `C:/Users/Admin/.codex/tools/zalorust-windows`, without a persistent PATH change. The reference clone is under ignored `reference/zalorust`.

After local verification, the user authorized committing the changes and pushing `feat/windows-support` to their fork on 2026-12-08. The handoff target is `tranchan070600/alochat:feat/windows-support`. No remote PR/MR, GitHub Release or deployment is included in this handoff. Review text is in [merge-request.md](merge-request.md).
