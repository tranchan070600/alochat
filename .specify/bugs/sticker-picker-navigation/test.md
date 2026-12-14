# Bug Verification: Sticker favorites, categories and composer suggestions

- **Slug**: sticker-picker-navigation
- **Tested**: 2026-12-14
- **Assessment**: [assessment.md](./assessment.md)
- **Fix**: [fix.md](./fix.md)
- **Result**: verified

## Summary

The original favorites grid and category navigation failed the interaction checks. After the fix, the Windows egui harness displayed distinct favorite cards, reached both ends of each category strip and kept the suggestion tiles clear of the scrollbar.

## Checks Performed

| Check | Command / Action | Result | Notes |
|---|---|---|---|
| Reproduction (post-fix) | Inspect 12 favorites at 1100 × 800 and click the second removal button | pass | Cards occupy three rows of 5, 5 and 2. Only sticker 2002 received a toggle command. |
| Category navigation | Use wheel and arrows at 656 × 680 | pass | Selected pack 18 and Hoạt động & Khác, then returned to the first items. Scrolling preserved selection. |
| Composer suggestions | Open 18 suggestions for `kkk` at 760 × 680, navigate both ways and dismiss | pass | Arrow and close targets are separate. The strip has no bar over the tiles. The draft survived and the harness recorded zero send commands. |
| New / updated tests | `cargo test --locked --offline -p zalo-app --lib sticker_tests -- --test-threads=1` | pass | 5 passed, including visible-only thumbnail requests and stale responses. |
| Regression suite | `cargo test --locked --offline -p zalo-app --lib -- composer gif_picker_tests sticker_tests emoticons --test-threads=1` | pass | 28 passed, including the 5 targeted tests. |
| Build and whitespace | Test compilation and `git diff --check` | pass | Cargo reported unrelated warnings. Git reported line-ending notices. |

## Output Excerpts

Ran the Cargo commands from `vendor/zalo-rust`.

```text
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 447 filtered out; finished in 16.08s
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 424 filtered out; finished in 15.32s
```

Reviewed `sticker-favorites.png`, `sticker-categories.png`, `emoji-categories.png` and `sticker-suggestions.png` in `dist/ui-sticker-navigation`.

## Residual Risks

- The offline harness uses synthetic packs and placeholder previews. Downloaded artwork, live favorite synchronization and the installed application require a live session.

## Recommendation

Close the layout and navigation issues based on the Windows interaction checks. Verify real sticker thumbnails during the next installed build test.
