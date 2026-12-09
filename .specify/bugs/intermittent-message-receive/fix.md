# Fix: Missing incoming messages and failed preload recovery

- **Slug**: intermittent-message-receive
- **Applied**: 2026-12-09
- **Status**: applied
- **Assessment**: [assessment.md](assessment.md)

## Changes

- `zalo-proto/src/api/conversations.rs`: bound the actual encrypted/escaped GET URL to 6000 bytes. Split every cursor map as needed, retry a smaller batch on HTTP 414, preserve empty-map requests and propagate unrecoverable errors. Merge all six result categories; identical global events repeated across batches are applied once. Add counts-only completion diagnostics.
- `zalo-app/src/runtime/offline_checkpoint.rs`: versioned checkpoints for persisted offline pages, separate from live action and message IDs. An upgrade intentionally replays server-available history instead of trusting old contaminated values. User and group queues remain independent; other queue types keep their existing keys.
- `zalo-app/src/runtime.rs`: both advertised and fallback queue requests use the safe checkpoint. Persist offline messages before dispatching delivery receipts; stop pagination on a failed message/checkpoint write. Add counts-only page diagnostics.

## Verification during implementation

- Added a loopback HTTP server with synthetic AES-encrypted request/response fixtures. Before the protocol fix: 2 tests passed, 3 failed with the same HTTP 414 category seen in the installed app. After the fix: all initial 5 passed.
- Added a sixth case rejecting one oversized cursor without transmitting it.
- Four SQLite checkpoint tests passed: live traffic cannot skip gaps, legacy values are not migrated, user/group progress remains independent and monotonic, replay upserts one row and checkpoint persists after reopening the database.
- Full proto/app regression and release packaging results are recorded in [test.md](test.md).

## Deviations and limits

No protocol switch to POST, account reset, manual cursor rewrite or live contact messages. Message-batch write failures were already identified during assessment; delivery receipts are now sent only after that write succeeds. The original user's missing messages have not been individually correlated or confirmed recovered. This fix restores the verified failed recovery paths, and still needs real-account receiving verification.
