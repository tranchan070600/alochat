# Bug Verification: History focus and fixed avatar-only panel

- **Slug**: chat-surface-focus-compact-lock
- **Tested**: 2026-12-09
- **Assessment**: ./assessment.md
- **Fix**: ./fix.md
- **Result**: verified

## Summary

Both reported bugs were reproduced through the real egui input harness before the fix and pass afterward. The final complete application library suite passes all 365 tests.

## Checks Performed

| Check | Command / Action | Result | Notes |
|-------|------------------|--------|-------|
| Original reproduction | Move focus to search, click message history, type next frame; collapse then drag compact edge outward; restore old compact width | pass after fix | Before fix: history did not focus, compact edge expanded, saved width remained 210px. |
| Focused UI suite | `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib ui::conversation_list::interaction_tests -- --test-threads=1` | pass | 29 tests before three additional boundary tests were added. |
| Full library regression | `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib -- --test-threads=1` | pass | Final run: 365 passed, 0 failed, 0 ignored. Includes 32 conversation interaction tests. |
| Extra boundaries | Main/popout empty conversations, locked-group composer, multi-select, wheel scrolling and pointer dragging | pass | New locked-group fixture initially used a different conversation title; corrected fixture to match the displayed row, then reran the full suite. |
| Child controls | Select/copy message text, click hyperlink, existing message menus/reactions, pinned-row dragging, filter/navigation actions | pass | Mock runtime and captured platform output; no real messages or URLs were sent/opened. |
| Visual inspection | Actual egui synthetic captures: `history-focus-dark.png`, `history-focus-light.png`, `compact-panel-locked.png` | pass | Composer caret and preserved draft visible in both themes; compact rail stays narrow with readable avatars/badges/search. Captures kept locally under ignored `previews/`. |
| Source hygiene | `git diff --check`; format new focus-test module with rustfmt | pass | Changes limited to the requested behavior, regression harness and project records. |

## Output Excerpts

```text
Baseline: FAILED. 25 passed; 4 failed.
Focused post-fix: ok. 29 passed; 0 failed.
Final full suite: ok. 365 passed; 0 failed; 0 ignored; finished in 94.89s.
```

The baseline's fourth failure was a test setup assumption about existing focus after text selection. The corrected test explicitly starts in search, verifies copying and checks that history does not steal focus. The three other baseline failures directly reproduced the two reported issues.

## Residual Risks

- Native interaction with the user's signed-in application has not been repeated for this change. Verification uses the same production egui rendering with synthetic state/input and mock commands.
- These checks validate the requested UI behavior; they are separate from the previous live message-receiving investigation.
- Existing compiler warnings concern unused assignments/functions outside the modified code.

## Recommendation

The UI fixes are verified. Deliver the local Windows 1.0.6 installer for user acceptance; installation and publication are separate follow-ups.

## Windows 1.0.6 artifacts

- Release build: `ALOCHAT_VERSION=1.0.6 cargo build --locked --release --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app` completed successfully in 13m 03s, using the existing release target directory.
- Packaging: `python scripts/package-windows.py release --target-dir C:/Users/Admin/.codex/tools/zalorust-windows/release-target --installer --iscc C:/Users/Admin/.codex/tools/zalorust-windows/inno/ISCC.exe` succeeded. Inno Setup compiled in 22.578 seconds.
- Confirmed binary version `1.0.6` and installer resource version `1.0.6.0`.
- ZIP integrity passed; it contains only `ZaloRust.exe`, `README.md`, `LICENSE`, and `THIRD_PARTY_NOTICES.md`. Its executable SHA-256 matches the compiled release binary.
- Versioned installer: `dist/AloChat-1.0.6-windows-x86_64-setup.exe`, 18,340,470 bytes, SHA-256 `fc5d0cce2029f37e4cb56df4dbcc59c187f8f3a352ba6fd4b6f02b08eba15162`.
- Versioned portable archive: `dist/AloChat-1.0.6-windows-x86_64.zip`, 23,738,279 bytes, SHA-256 `575a55b91ba42e1ba6a2e6715d7501d109e05ecf70e2373e816e633b82c19683`.
- Machine-readable verification and checksums: `dist/verification-1.0.6.json`, `dist/versions-1.0.6.json`, `dist/SHA256SUMS.txt`.
- Source base is `24a6bebe6fe8f0b1523d9d0e63add37d6f953344` plus the local UI fixes. No commit or push was performed for this follow-up.

## Installation follow-up (user authorized, 2026-12-09)

- Closed the existing application and ran its registered Inno uninstaller. Version 1.0.5 was removed successfully (exit 0); the old binary and registration were absent before setup.
- Installed the verified 1.0.6 setup successfully (exit 0); Windows restart was not required. Restored Desktop and Start Menu shortcuts.
- Confirmed the installed executable SHA-256 matches the release and both the executable and native uninstall registration report version 1.0.6.
- Compared fingerprints of 8 database/session/index files, including 2 databases, after shutdown and before launching the replacement. All were unchanged across uninstall/install.
- Launched the installed application and verified a responsive native window. User acceptance testing of focus and compact-panel behavior remains pending.
- Installation evidence: `dist/installation-1.0.6.json`, `dist/uninstall-1.0.5-to-1.0.6.log`, `dist/install-1.0.6.log`.
