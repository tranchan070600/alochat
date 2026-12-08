# Bug Verification: Stable compact conversation list

- **Slug**: chat-list-collapse (resolved from the preceding assessment/fix)
- **Tested**: 2026-12-08
- **Assessment**: ./assessment.md
- **Fix**: ./fix.md
- **Result**: verified

## Summary

The automated equivalent of the reported gesture was exercised on the actual egui conversation list: pointer hover, press, drag inward, release, subsequent idle frames and drag outward. The list stayed near the requested 80-point width, showed avatars/unread counts, and returned to full titles when expanded. Long sync messages did not grow the panel.

## Checks Performed

| Check | Command / Action | Result | Notes |
| --- | --- | --- | --- |
| Reproduction after fix | Real egui pointer events against `conversation_list::draw` | pass | Compact width remains stable across frames; outward drag restores full rows |
| Edge cases | Compact selection/search, hidden and empty lists, unread count | pass | No real profile loaded |
| Return-to-top follow-up | Scroll 40 synthetic conversations and click the visible control in both widths | pass | Selection and draft remain unchanged |
| Focused tests | `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib ui::conversation_list::interaction_tests -- --test-threads=1` | pass | 9 tests, including the later pinned-reorder follow-up |
| Final regression | `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml --workspace -- --test-threads=1` | pass | 650 passed, 2 pre-existing live-auth tests ignored |
| Diff validation | `git diff --check` | pass | Existing unrelated compiler warnings remain |

## Residual Risks and Recommendation

Tests render real egui widgets and deliver input without a native window/GPU or live account. After the automated checks, the user separately requested installation of 1.0.2 and confirmed successful testing on 2026-12-08. Package and installation evidence is tracked in `specs/002-chat-list-usability/verification.md`. The reported UI behavior is verified by automated reproduction and the user has accepted the installed release.
