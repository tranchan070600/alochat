# Verification: Conversation selection loading

- **Tested**: 2026-12-10
- **Assessment**: [assessment.md](assessment.md)
- **Fix**: [fix.md](fix.md)
- **Result**: partial — concrete latency/retry/race defects verified locally; original account incident not replayed

## Checks

`cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib runtime::conversation_selection:: -- --test-threads=1`: **6 passed**, 0 failed (final source, 0.73 seconds).

- Actual recent group history publishes while receipt and auxiliary HTTP requests remain stalled.
- Actual personal profile/URL data publishes while unread acknowledgement is stalled.
- A delayed first A request, superseded by B→A, persists data but cannot emit a stale page/scroll request.
- A loopback PNG avatar decodes while all ten attachment-image permits are occupied.
- Failed-image cooldown has a scheduled idle wake-up and exact retry boundary.
- Synthetic failure then success recovers both a personal profile and group history without another selection, with exactly two requests.

The full app library passed **398 tests**, 0 failures, before the final selection retry/ancillary refresh review. All six selection tests passed again after those changes. Navigation/badge tests passed again with the final 99+ fixture. `cargo check -p zalo-app --lib`, new-module rustfmt checks and `git diff --check` passed; only existing warnings remain.

Logs: `dist/conversation-load-final-tests.log`, `dist/latest-changes-lib-tests.log`, `dist/unread-tab-final-tests.log`.

## Limits

No real account was queried or messages sent. The original intermittent personal/group incident still needs a test on a newly built app. This change preserves the existing API scope: personal text history still uses local/offline/mobile synchronization; the selected group/cloud recent-history API was not extended to private chats. The accepted 1.0.8 installation remains unchanged.
