# Tasks — all reference groups
- [x] T023 US9 Merge/collapse navigation rails with persistent preference; preserve avatar, folders, filtering, dragging and draft; native/keyboard/layout checks. See verification-1.0.13.md for production egui test-render evidence and the live capture limitation.
- [x] T024 US9 Build/package 1.0.13, verify artifacts, uninstall previous version preserving profiles, install and launch for user testing.
- [x] T01 Isolate baseline and record installed hash.
- [x] T02 Inspect reference/current architecture and record provenance/matrix.
- [x] T03 Specify requirements, plan and contracts.
- [x] T04 Editable poll duplication; cancel/create tests.
- [x] T05 Local contact/group activity counts, filters, sorts and load/error/retry UI.
- [x] T06 Confirmed/cancelable selected contact/group management.
- [x] T07 Delivered/seen privacy across normal and E2EE paths.
- [x] T08 Signed bounded updater, signing tooling, tamper/failure tests.
- [x] T09 Recall/trash navigation and retention without hidden-chat leaks.
- [ ] T10 Optional encrypted DB/recovery and local PIN hardening.
- [x] T11 Call capability audit, missing controls, decline/reply.
- [ ] T12 Independent native voice/video/group/screen/system-audio engine and endpoint tests.
- [x] T13 Rich paste/media/lightbox/sticker/reminder/OA/VietQR/storage/sync gaps.
- [ ] T14 Linux packaging and actual performance assessment.
- [x] T15 Prioritized source/render-backed UI/UX proposals.
- [x] T16 Affected suites, native captures, preservation, convergence and remaining-work report.

T10 is partial: SQLCipher copy/read/key guards are tested; live migration/recovery and slow-hash hidden PIN remain open. T11 covers the bridge capability audit and decline/draft control, not the independent engine in T12. T13 is the full source-backed disposition in review.md; device/service checks remain unverified. T14 has a synthetic query benchmark, but no Linux packaging or representative RAM/startup run. T16 records verification and outstanding work, not full parity.

## Phase 1: Convergence

Assessed 2026-12-10 against 6 FRs, 8 acceptance scenarios, 8 plan steps, all 16 tasks and 5 constitution principles. Outcome: tasks appended; **not converged**. Six findings: 3 missing / 3 partial, 5 HIGH / 1 MEDIUM; no observed contradictory or unrequested changes. See review.md and verification.md for evidence and tests.

- [ ] T017 HIGH Implement an independent voice/video/group/screen/system-audio media engine with endpoint coverage in place of reliance on ZaloCall per US7, plan step 7 and T12 (missing). Current evidence: zalo-app/src/voip_bridge.rs delegates media to the installed sidecar; only decline/draft behavior was added.
- [ ] T018 HIGH Separate local hidden-chat PIN authentication from server-compatible MD5, add a slow salted hash and bounded unlock attempts with compatible migration per T10, US5 and plan step 6 (missing). Evidence: runtime/state still persist hidden_pin_md5; app-lock PBKDF2 is a different mechanism.
- [ ] T019 HIGH Add explicit SQLCipher migration/recovery/rollback UX and verify interruption/restart/key-recovery before exposing live opt-in per US5, T10 and plan step 6 (partial). Evidence: db/encryption.rs supports isolated copy/read and OS-protected keys, not switching the active profile or cross-machine recovery.
- [ ] T020 HIGH Implement Linux OS key protection and native integration, then package and run on Wayland/X11 per T14 and plan step 8 (missing). Evidence: session.rs rejects non-Windows/macOS protection; no Linux desktop validation environment is available in this run.
- [ ] T021 HIGH Wire supplied release-owner Ed25519 trust material into the release workflow and verify signed download/install on an isolated test build per US5, T08 and plan step 4 (partial). Evidence: authenticated downloader and signing tool pass unit/fixture tests; no production keys, signed releases or live transport timeout/install test. No production key generation or publication is authorized by this checklist.
- [ ] T022 MEDIUM Execute macOS/device-backed sync, media/call, native accessibility/DPI checks and representative startup/RAM measurements; record actual limits per FR-03, FR-06, US8, T13 and T14 (partial). Evidence: Windows compilation/native synthetic renders and one synthetic FTS/activity benchmark only. Requires separate test profiles, consenting call endpoints and appropriate machines; preserve current installation/account data.
