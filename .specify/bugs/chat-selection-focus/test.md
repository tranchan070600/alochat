# Bug Verification: Composer focus after conversation selection

- **Slug**: chat-selection-focus (resolved from the preceding assessment/fix)
- **Tested**: 2026-12-08
- **Assessment**: ./assessment.md
- **Fix**: ./fix.md
- **Result**: verified

## Summary

Actual egui row clicks followed immediately by text events now edit the selected conversation's draft. The same flow passes for compact avatars. Switching conversations preserves each draft, and subsequently clicking search directs input to search without the composer stealing focus back.

## Checks Performed

| Check | Command / Action | Result | Notes |
| --- | --- | --- | --- |
| Reproduction after fix | Click normal/compact rows, then type without clicking the editor | pass | Actual conversation list and chat-view widgets |
| Draft preservation | Type distinct drafts, switch back and verify previous draft | pass | No messages sent |
| Focus ownership | Select conversation, then click/search and type | pass | One-shot request does not repeat |
| Focused tests | `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib ui::conversation_list::interaction_tests -- --test-threads=1` | pass | 9 interaction tests, including the later pinned-reorder follow-up |
| Final regression | `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml --workspace -- --test-threads=1` | pass | 650 passed, 2 pre-existing live-auth tests ignored |
| Diff validation | `git diff --check` | pass | No introduced compiler warnings |

## Residual Risks and Recommendation

The command sink never starts account, storage or network workers. The reported click-then-type behavior is verified with actual egui input processing. The user confirmed successful testing after installing 1.0.2 on 2026-12-08; native IME behavior was not independently verified. Package and installation evidence is tracked in `specs/002-chat-list-usability/verification.md`.
