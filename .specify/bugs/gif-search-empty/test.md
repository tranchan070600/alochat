# Bug Verification: GIF response parsing and retry

- Slug: gif-search-empty
- Tested: 2026-12-10
- Assessment: ./assessment.md
- Fix: ./fix.md
- Result: verified with protocol fixtures and production UI; live-service acceptance not run

## Checks

| Check | Result | Evidence |
|---|---|---|
| Data-list regression before fix | Fail, expected | `dist/gif-parser-before.log`: expected one GIF, got zero |
| Sticker/GIF protocol suite | Pass, 6 tests | `cargo test --locked --offline --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-proto --lib api::stickers -- --test-threads=1`; `dist/gif-parser-after.log` |
| Runtime, decoding and picker | Pass, 5 tests | `cargo test --locked --offline --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib gif_ -- --test-threads=1`; `dist/gif-app-tests.log` |
| Runtime failure handling | Pass | Empty results, API failures and bounded timeout remain distinct; query and retry offset preserved |
| Picker interactions | Pass | Loading/error/empty states, retry once, retain existing page, select decoded GIF and emit correct URL/dimensions through fake receiver |
| Render inspection | Pass | `dist/color-composer-final/gif-picker-error.png`, `gif-picker-result.png` (solid synthetic preview texture) |
| UI regression | Pass, 78 tests | `cargo test --locked --offline --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib ui::conversation_list -- --test-threads=1`; `dist/ui-regression-final.log` |

## Limits

No live search, real image download or message sending was performed. The public response-contract mismatch is reproduced and fixed; account/network-specific availability remains an acceptance check after installation. Existing page-size heuristics and categories are not redesigned.
