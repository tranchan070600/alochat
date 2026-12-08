# Bug Verification: Dragging pinned conversations

- **Slug**: pinned-chat-reorder (resolved from the preceding assessment/fix)
- **Tested**: 2026-12-08
- **Assessment**: ./assessment.md
- **Fix**: ./fix.md
- **Result**: verified

## Summary

The automated equivalent of the reported interaction now works on the actual egui list in both layouts: press a pinned row, drag onto the lower half of another pin, and release. One relative move is emitted without selecting a conversation; applying it to the account database produces the expected order. Separate storage tests prove persistence after closing/reopening the database and after new messages.

## Checks Performed

| Check | Command / Action | Result | Notes |
| --- | --- | --- | --- |
| UI reproduction | `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib ui::conversation_list::interaction_tests -- --test-threads=1` | pass | All 9 tests; normal and avatar layouts; unpinned drop rejected |
| Persistence | `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-store db::pinned_order::tests -- --test-threads=1` | pass | 3 tests: disk reopen, timestamps, hidden pins, account isolation, pin refresh, invalid requests |
| Final regression | `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml --workspace -- --test-threads=1` | pass | 650 passed, 2 existing live-auth tests ignored; `ALOCHAT_VERSION=1.0.2` |
| Packaging regression | `python scripts/test-package-windows.py` | pass | 8 passed |
| Formatting and whitespace | rustfmt on new modules; `git diff --check` | pass | Existing unrelated compiler warnings remain |

## Output Excerpts

```text
app:      338 passed; 0 failed
protocol: 183 passed; 0 failed; 2 ignored
storage:  129 passed; 0 failed
```

Logs are stored in `C:/Users/Admin/.codex/tools/zalorust-windows/`: `chat-ui-tests.log`, `pinned-order-store-tests.log`, and `chat-ui-workspace-tests.log`.

## Residual Risks

Order is local per account, not synchronized to other devices. The tests use actual egui frames and synthetic data without native-window/GPU rendering or the user's account. The user confirmed successful testing after installing 1.0.2 on 2026-12-08; build, package and installation evidence is recorded in `specs/002-chat-list-usability/verification.md`.

## Recommendation

The reported drag/reorder behavior is verified by automated reproduction. It was delivered with the three earlier UI fixes in the accepted Windows 1.0.2 installer.
