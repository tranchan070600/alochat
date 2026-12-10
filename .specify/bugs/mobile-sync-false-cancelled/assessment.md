# Bug Assessment: Successful phone transfer reported as cancelled

- **Slug**: mobile-sync-false-cancelled (selected from the report)
- **Created**: 2026-12-10
- **Source**: user report and screenshot
- **Verdict**: valid code defect; exact trigger in the reported run remains unconfirmed
- **Severity**: high — a busy history transfer can be interrupted and misreported

## Report and evidence

The phone reports success while AloChat displays “Đã hủy đồng bộ. Tin đã tải vẫn được giữ trên máy.” Read-only inspection of the saved progress confirms a Cancelled terminal state with substantial saved history. No chat contents or credentials were inspected.

`MobileSyncHandle::control` calls `cancel()` for any error from a bounded 256-event `try_send`. While the worker downloads/imports a batch it does not consume incoming events. A burst can fill this queue and trigger the exact user-cancellation message. Closed-receiver errors can also change the cancellation flag after the worker has returned. Terminal classification rereads that mutable flag instead of preserving the worker's actual outcome. Transport account mismatch and handle disposal share the same flag.

## Reproduction

Use a synthetic handle with a live, undrained 256-event input queue. Deliver 257 events without requesting cancellation: the old implementation sets its stop flag. Also close the receiver while the running flag remains true, then deliver a late event: it sets the same flag. These reproduce the code defect without a real account.

The screenshot alone does not prove queue saturation or complete persistence of all requested batches. Clarification about cancellation/app closure/account switching is pending.

## Proposed remediation

- Replace the undifferentiated FIFO with a nonblocking, bounded, session-scoped inbox: keep unique batch notifications, coalesce informational statuses, retain terminal phone errors, and discard irrelevant/old-session events. Bound it by the existing 10,000-batch protocol limit and a metadata byte budget. Do not block the WebSocket dispatcher or create an unbounded task queue.
- Separate explicit cancellation from transport/account interruption and owner closure. Freeze terminal classification from the supervisor result, not a flag that can change after completion.
- Preserve persisted counts and Partial/Failed outcomes on actual errors. Only the existing complete batch tracker can produce success; phone success alone cannot.
- Add synthetic regressions for bursts, repeated statuses, stale/duplicate events, real limits, receiver closure, terminal phone errors, cancellation, and late stop signals. Run existing sync tests.

## Scope and risks

Files: `message_sync.rs`, `message_sync/lifecycle.rs`, and focused inbox/test modules under `message_sync/`. No database schema or account/session changes. The inbox must retain every distinct valid batch and must never let an informational status overwrite a phone error. A real-account acceptance run remains necessary after a new build; installed 1.0.10 does not contain this fix.
