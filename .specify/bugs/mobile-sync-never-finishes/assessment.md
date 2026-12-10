# Bug Assessment: Mobile history sync never reaches a terminal state

- **Created**: 2026-12-10
- **Source**: user report: sync sometimes never finishes with success or failure
- **Verdict**: valid liveness defect
- **Severity**: medium

## Evidence

`message_sync.rs::receive_session` resets its deadline for every phone status, including repeated preparation messages. `receive_with_recovery` also permits forty stalled-phone retries. There is no independent limit on time without a persisted batch, and the actor's active flag is only cleared on normal future completion. Its deadline does not cover preparation/download/import awaits.

## Remediation

Add a five-minute inactivity watchdog around the whole transfer. Only successfully persisted batches renew it; status/reconnect messages must not. Preserve cancellation and existing shorter transport deadlines. Convert worker panics to a terminal error, always release the running flag, and publish the terminal result before allowing a new sync. An interrupted run with saved messages reports Partial, retaining counts and data.

## Verification

Exercise a stalled worker, repeated status without data, saved-batch activity, success, cancellation and panic through the production supervisor. Run existing batch/transport/import tests. No real-account sync or personal history inspection is required.
