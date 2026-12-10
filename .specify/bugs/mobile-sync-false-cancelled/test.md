# Bug Verification: False cancellation during mobile history sync

- **Slug**: mobile-sync-false-cancelled (from fix context)
- **Tested**: 2026-12-10
- **Assessment**: [assessment.md](assessment.md)
- **Fix**: [fix.md](fix.md)
- **Result**: partial — reproducible code defects fixed; reported real-account run not replayed

## Checks performed

| Check | Result | Evidence |
|---|---|---|
| Production-handle reproduction before fix | 2 expected failures | An undrained burst above 256 events and a late event after receiver closure both requested cancellation without user action. `dist/mobile-sync-false-cancelled-before.log`. |
| Final sync regression suite | 32 passed, 0 failed | `cargo test --locked --offline --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib message_sync:: -- --test-threads=1`; exit 0; 1.00 seconds after 49.04-second compilation. `dist/mobile-sync-false-cancelled-final-tests.log`. |
| Bursts/ordering/deduplication | Passed | All 10,000 permitted distinct batch indices retained despite reverse arrival, duplicates and repeated status updates; the production-handle 1,024-event regression now passes. |
| Bounds and lifecycle | Passed | Metadata budget/index validation, old-session filtering, terminal phone errors, waiting-receiver wakeup, closed receiver, explicit cancellation, owner/account interruption, late-signal success/error classification. |
| Existing persistence/transport/watchdog | Passed | Incomplete batches cannot report Complete; cancellation retains terminal progress; imports preserve message identity; transport replacement and no-progress timeout tests pass. |
| Formatting/patch whitespace | Passed | `rustfmt --edition 2024 vendor/zalo-rust/crates/zalo-app/src/message_sync.rs`; `git diff --check`. Existing compiler warnings only. |

## Limits and handoff

The source defects are reproduced and covered. The phone's completion notice does not prove that every requested desktop batch was persisted. The original account run was not repeated, and the exact trigger in that run is still unconfirmed. No private history payloads or credentials were inspected, no sync or messages were initiated, and stored progress was read without modifying the account database.

Installed AloChat 1.0.10 remains unchanged. This fix is source-only pending a future requested build/install and real-account acceptance. Historical 1.0.10 acceptance applies to the earlier UI changes, not this follow-up.
