# Verification: Intermittent missing personal messages

- **Slug**: intermittent-message-receive
- **Tested**: 2026-12-09
- **Assessment**: [assessment.md](assessment.md)
- **Fix**: [fix.md](fix.md)
- **Result**: partial — local defects reproduced and corrected; real-account delivery/recovery pending

## Checks performed

| Check | Result | Evidence |
|---|---|---|
| Pre-fix HTTP reproduction | Reproduced | Public preload API against loopback HTTP/AES fixtures: 3 failures with HTTP 414, 2 passes. |
| Post-fix HTTP regression | Pass | All 6 preload tests pass: 150 cursors, encoded-size bounds, stricter gateway fallback, empty map, unrelated/single-entry errors and oversized single-entry rejection. All six response categories preserved, repeated global events deduplicated. |
| Offline recovery checkpoint | Pass | 4 SQLite tests cover newer live cursors, legacy migration avoidance, monotonic independent queues, duplicate upsert and persistence after reopening the DB. |
| Full application library | Pass | `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-proto -p zalo-app --lib -- --test-threads=1`: app 357 passed; proto 189 passed, 2 ignored. |
| Ignored tests | Expected | Existing `live_desktop_reqqr_captcha_and_countries` and `live_fetch_version_and_qr_generate`; no live login/contact traffic was exercised. |
| Formatting / diff | Pass | `rustfmt --edition 2024 --check` for both new Rust modules; `git diff --check`. |
| Windows release | Pass | `ALOCHAT_VERSION=1.0.5`, `cargo build --locked --release --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app`, completed in 13m 06s. Existing unused-code/dependency warnings remain. |
| Windows installer | Pass | Existing `scripts/package-windows.py` with release target and Inno Setup, successful compile. PE versions: app 1.0.5, installer 1.0.5.0 (trailing resource padding trimmed for comparison). |
| ZIP payload | Pass | Exactly executable, README, LICENSE, THIRD_PARTY_NOTICES; embedded executable SHA-256 equals the release binary. Versioned copies equal package outputs. |
| Live installation / receiving | Installation passed; receiving pending | Installed 1.0.5 and opened the app; executable matches the release and database fingerprints are unchanged by setup. See installation follow-up below. Missing historical messages have not been individually confirmed recovered. |

## Artifacts

- `dist/AloChat-1.0.5-windows-x86_64-setup.exe` (18,338,673 bytes)
  - SHA-256: `0075809193c7919bc3c9c70f4c445aff7afcba9385ec4ff297b250cccd7333af`
- `dist/AloChat-1.0.5-windows-x86_64.zip` (23,738,114 bytes)
  - SHA-256: `9c92f79cb116292e1f839c211650d05df1b3ef30e75998cae46fa57b7a1ef75a`
- Release executable SHA-256: `53dbbcbcdc05574bd676cd5a00aa3770fe5ce6f7b6fbcf0b0f2f4a0d60172daf`
- Machine-readable packaging evidence: `dist/verification-1.0.5.json`, `dist/versions-1.0.5.json`, `dist/SHA256SUMS.txt`.
- Local test/build/package logs are retained in this bug folder and excluded from Git.

## Limits and next verification

Compare incoming personal text messages in the installed 1.0.5 with the phone, including after restarting/reconnecting. When INFO logging is enabled, check counts-only logs `Conversation preview preload completed` and `Offline message page persisted; recovery checkpoint updated`; HTTP 414 should no longer cancel a large preload. The initial offline replay can only recover history still available from the server. Keep this issue open until actual receiving and the previously missing messages are checked.

## Installation follow-up (2026-12-09, Asia/Saigon)

The user explicitly requested removal of the old version and installation of 1.0.5. No old AloChat installation was present in the normal application folder or either uninstall-registry view. The existing account database remained present.

- Installer completed with exit code 0 and no reboot required.
- Installed executable version 1.0.5 and SHA-256 match the verified release binary.
- Database fingerprints before setup and before first launch are identical.
- Windows registers AloChat 1.0.5; Desktop (redirected to OneDrive) and Start Menu shortcuts exist.
- Launched installed `ZaloRust.exe`; process 2968 exposes the `AloChat` window and responds normally.
- Inherited `RUST_LOG=warn` explains the absence of INFO startup counters. No new warning/error log entries were observed during the check.
- Computer Use screenshot inspection failed twice with `windows sandbox failed: permission path cannot be represented losslessly`; no visual/login-state claim is made.
- Full evidence: `dist/installation-1.0.5.json`, `dist/install-1.0.5.log`.
- Real personal-message receiving and historical recovery remain for the user's test.
