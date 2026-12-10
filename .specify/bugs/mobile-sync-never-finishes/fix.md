# Fix: Bound sync inactivity and always release the active state

- **Applied**: 2026-12-10
- **Status**: applied
- **Assessment**: [assessment.md](assessment.md)

Added `message_sync/lifecycle.rs`: a five-minute inactivity watchdog wraps preparation, transport, download and import awaits. Only the existing callback after a batch has been persisted extends this deadline. Status chatter and reconnect attempts cannot extend it indefinitely; existing shorter request deadlines remain.

Worker panics become a terminal failure with a neutral message, preserving the transfer counters. A guard releases the running flag even on unwinding. Terminal progress is published before the flag becomes inactive, preventing a new run from overtaking the old result. Failure after saving messages reports Partial with counts; failure before any saved message reports Failed. User cancellation remains Cancelled.

No storage migration, protocol change, message deletion or production sync was performed.
