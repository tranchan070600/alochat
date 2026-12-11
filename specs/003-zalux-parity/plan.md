# Implementation plan
Rust 2024, egui 0.37, Tokio, rusqlite; Windows x64. Baseline 0aa78c0; isolated worktree. Constitution passes: preserve macOS/data/sessions, test synthetic data, retain attribution, no publish.

## Sequence
1. Source-backed comparison and UI/UX findings.
2. Poll duplication and contact activity model/query/UI.
3. Complete receipt privacy gates including E2EE, preserving transport ACK.
4. Authenticated updater metadata + bounded/time-limited downloads and local signing tooling. Trust-anchor provisioning belongs to release owner.
5. Archive queries/navigation, hidden-chat protection and retention policy.
6. Optional encrypted DB + protected key/recovery; never migrate live data during development.
7. Call controls and independent native media subsystem; real endpoint verification required.
8. Remaining rich paste/media/cards/sync/storage/Linux gaps, convergence and handoff.

## Modules
- zalo-app/src/poll_draft.rs: duplicate conversion/tests.
- zalo-app/src/contact_activity.rs and ui/contact_activity.rs: activity/filter/sort/UI.
- zalo-store/src/db.rs: aggregate/archive queries and synthetic tests.
- zalo-app/src/updater.rs and child modules: signed metadata/downloads.
- Existing state/runtime/app/modal files: focused wiring.
- specs/003-zalux-parity/: evidence, contracts, verification, proposals.

## Verification

US9 follow-up: reuse folders renderer in nav_rail when compact_navigation is true; the standalone folder panel skips drawing. Persist through UpdateSettings and apply toggle before the next rail layout to avoid duplicate panels in the click frame. Keep fixed width 76 px and existing folder reordering. Use current production egui harness. Build/package 1.0.13 from this worktree using the existing release-target cache; fingerprint profiles before uninstall and after install, prior to launch.
Cached toolchain and isolated target; focused model/database/protocol tests, affected UI tests and compile. Native production-egui harness with fake commands for captures. Preserve baseline hash and Git state. List unexecuted platform/device checks.
