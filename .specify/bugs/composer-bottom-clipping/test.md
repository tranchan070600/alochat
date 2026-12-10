# Bug Verification: Composer bottom clipping

- Slug: composer-bottom-clipping
- Tested: 2026-12-10
- Assessment: ./assessment.md
- Fix: ./fix.md
- Result: verified in production egui harness; installed-build acceptance not run

## Checks

| Check | Result | Evidence |
|---|---|---|
| Original reproduction | Failed before fix | `dist/composer-height-before.log`: 2 failures, editor extending beyond window |
| Focused composer suite | Pass, 4 tests | `cargo test --locked --offline --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib composer_height_tests -- --test-threads=1`; `dist/composer-height-after.log` |
| Real widget clipping | Pass | Placeholder/editor bounds fit the actual scroll clip, not just window bounds |
| Draft and actions | Pass | Multiline draft, reply/formatting, window resize, exactly one SendMessage command, long popout draft |
| Render inspection | Pass | `dist/color-composer-final/composer-placeholder-1100.png`, `composer-reply-format-short.png`, `composer-popout-long-draft.png` |
| UI regression | Pass, 78 tests | `cargo test --locked --offline --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib ui::conversation_list -- --test-threads=1`; `dist/ui-regression-final.log` |

## Limits

Synthetic accounts and CPU-rendered production egui frames on Windows; no real message sent. Release build, installation and physical window acceptance were not requested in this follow-up. Existing warnings in runtime/state/VoIP are unrelated.
