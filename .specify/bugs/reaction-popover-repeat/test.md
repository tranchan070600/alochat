# Bug Verification: Repeat reactions without closing the strip

- Slug: reaction-popover-repeat
- Tested: 2026-12-10
- Assessment: ./assessment.md
- Fix: ./fix.md
- Result: verified for the production egui interaction flow

## Checks performed

`cargo test --locked --offline --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib reaction_picker_tests -- --test-threads=1` — exit 0, 2 passed (6.69s), log `dist/reaction-repeat-tests.log`.

The tests drive real pointer press/release/move events through the app: repeat the same emoji, choose a different one, receive updated counts, cross the toolbar gap, expand and repeat extended reactions, leave to the background/another message/outside the window, reopen and dismiss with Escape. Both light and dark themes pass. Each click yields exactly one reaction command for the original message.

Inspected the production-rendered `dist/reaction-preview/reaction-picker-repeat.png`: both rows remain visible after repeated clicks and a count refresh, without clipping or toolbar overlap. Initial pointer tests found and resolved the side-flip issue documented in the fix report.

## Limits

Commands are captured by a fake runtime, so no reaction was sent to a real account. Server-side batching/acceptance is unchanged and remains for user testing. The final UI regression and installed-release results are recorded separately in `specs/002-chat-list-usability/verification-1.0.12.md`.
