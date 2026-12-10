# Fix: Conversation loading latency and recovery

- **Applied**: 2026-12-10
- **Status**: applied
- **Assessment**: [assessment.md](assessment.md)

Extracted the existing selection background work into `runtime/conversation_selection.rs`, preserving API scope and local cached-page delivery. Profile, recent group/cloud history, read receipts and ancillary panels now run independently. The history event is published before a seen-receipt await, and a session selection generation prevents superseded requests from publishing snapshots/scroll instructions.

Avatar downloads have four reserved permits, separate from the existing ten attachment-image permits. `AppState::next_image_retry_delay` schedules the idle UI to wake when a failed image becomes retryable, so visible images retry without another click.

Five synthetic regressions passed: blocked ancillary requests, blocked read acknowledgement, A→B→A supersession, saturated attachment queue with real loopback PNG decoding, and retry-deadline boundaries. No production account data or outgoing messages were used. The reported intermittent incident has not been replayed on the installed app.

## Follow-up review

Preserved media-panel refresh after recent history arrives, with its has-more flag shared between independent loads. Added one bounded 300ms retry for failed selected-profile/history requests; it stops if that selection is superseded. This extends the assessment's image-only retry to the other existing silent failure paths, which previously also required another selection to retry. A loopback failure-then-success case covers both personal profiles and group history.
