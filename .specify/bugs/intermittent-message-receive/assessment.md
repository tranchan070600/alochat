# Bug Assessment: Intermittent missing personal messages

- **Slug**: intermittent-message-receive
- **Created**: 2026-12-09
- **Source**: user report and local application diagnostics
- **Verdict**: valid (preload failure); likely valid, needs live reproduction (all missing messages)
- **Severity**: high

## Report

AloChat sometimes misses incoming personal messages, including plain text. They remain missing after reopening/restarting. The phone receives every message.

## Symptom and evidence

The installed 1.0.4 log records preload failure with HTTP 414 URI Too Long at 01:53:21Z and 02:19:09Z on December 9. The receive WebSocket also disconnected with Windows error 10054/code 1006 at 02:01:26Z. Account identifiers, message contents, URLs and credentials are deliberately omitted.

## Reproduction

1. Supply 150 realistic synthetic conversation cursors to the public preload method, as bootstrap does.
2. Use a loopback test server enforcing a GET request target limit, with encrypted synthetic responses.
3. Verify the old implementation fails the entire preload; require the fix to deliver every cursor and merge every response category.
4. Model an offline checkpoint followed by a newer live message and a reconnect. Confirm resumption still uses the processed offline checkpoint.

Live reproduction of the exact missing messages remains pending; their IDs/timestamps are not available and no messages will be sent to contacts for testing.

## Suspected Code Paths

- `vendor/zalo-rust/crates/zalo-proto/src/api/conversations.rs`: `get_last_messages_for_preview_with_cursors` encrypts the entire map into one unbounded GET URL.
- `vendor/zalo-rust/crates/zalo-app/src/runtime.rs`: bootstrap supplies up to 150 cursors; a preload error skips all returned-message persistence.
- `runtime.rs`: live `Message` handling advances `ws_q_510_action` / `ws_q_511_action`, the same checkpoints used to request offline queues. A newer live item can move the recovery checkpoint beyond a gap. Message IDs are also used as fallback action IDs.
- `runtime.rs`: `OldMessagesPage` logs a failed message batch write but then advances the cursor anyway.
- Personal thread selection reloads local messages; it does not independently repair a receive gap.

## Root Cause Hypothesis

High confidence in the oversized preload request: HTTP 414 is observed directly. High confidence in the cursor isolation defect from source: a live item is not proof that every earlier offline item was persisted. Its involvement in this user's specific missing messages is unproven. No evidence establishes that every missing message remains available on the server.

## Proposed Remediation

Bound the actual encrypted, URL-encoded GET length and split cursor batches without discarding entries. Retain GET protocol; split further on HTTP 414, stop at single-entry failures and propagate unrelated errors. Preserve all six response categories and empty-map behavior.

Use separate, versioned offline-page checkpoints for commands 510/511, advanced only by persisted offline pages. Do not migrate legacy checkpoints polluted by live action/message IDs. Keep existing live bookkeeping separate; replay server-available offline history once after upgrade. Stop page advancement if message persistence fails. Preserve existing E2EE, group/cloud APIs and account data.

## Tests to add

- Large and unusually long cursor maps, empty map, all response types and duplicates, stricter server 414, single-entry 414 and unrelated HTTP errors.
- Reconnect checkpoint isolation from newer live and legacy cursors; independent user/group progress, monotonic page checkpoints and blank-cursor rejection.
- Focused proto/runtime tests, affected full library regression tests and a Windows release build if feasible.

## Risks and limits

- Batching increases requests; use sequential bounded calls and finite splitting.
- The first upgrade may replay available offline history. Existing database upserts must prevent duplicates.
- A successful local regression test does not establish recovery of this user's missing history; verify real receiving after installation.
- Do not reset account/session data, rewrite live database cursors, send contact messages or push changes as part of diagnosis.
