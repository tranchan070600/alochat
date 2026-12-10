# Bug Fix: False cancellation during mobile history sync

- **Slug**: mobile-sync-false-cancelled (from assessment context)
- **Fixed**: 2026-12-10
- **Assessment**: [assessment.md](assessment.md)
- **Status**: applied

## Changes

- `message_sync/inbox.rs`: session-scoped input, up to the existing 10,000 unique batch indices and 16 MiB queued control metadata. Repeated informational statuses are replaced, duplicate/stale events ignored, terminal phone errors retained. Delivery stays nonblocking and does not create per-event tasks. The inbox closes when the worker's receiver is dropped.
- `message_sync.rs`: register a new session before its request, consume inbox errors as ordinary failures, and classify terminal status/acknowledgment from the supervisor's returned result. Explicit user cancellation is separate from account mismatch and session closure.
- `message_sync/lifecycle.rs`: typed stop reasons, first stop reason retained, closed owner treated as interruption. A late cancellation signal cannot rewrite a finished success/error. Existing persisted-progress watchdog and running guard remain.
- `runtime.rs`: the two app/account teardown paths now interrupt sync; only the Cancel command explicitly cancels. This small scope extension follows the discovered teardown callers, which otherwise would still display the user-cancellation message.
- `message_sync/control_tests.rs`, `message_sync/inbox/tests.rs`, lifecycle tests: reproduce queue saturation/receiver-closed bugs; verify bursts, deduplication, current-session filtering, bounded memory, terminal phone errors, wakeup, genuine cancellation, interruptions and terminal-result races.

## Verification evidence

The two production-handle regressions failed on the old implementation, reproducing unwanted cancellation without a real account (`dist/mobile-sync-false-cancelled-before.log`). The first post-fix sync run passed all 32 tests; the final run includes the teardown caller correction and is recorded in `test.md`.

## Limits

No history was erased and no live sync or messages were initiated. Complete still requires the existing persisted-batch tracker; saved counts are retained on Partial/Failed outcomes. The user's exact incident trigger is unconfirmed. Installed 1.0.10 remains unchanged and does not contain this follow-up.
