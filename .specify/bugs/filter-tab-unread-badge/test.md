# Verification: Unread filter-tab badges

- **Tested**: 2026-12-10
- **Result**: verified in production egui renders/interactions
- **Assessment**: [assessment.md](assessment.md)
- **Fix**: [fix.md](fix.md)

Inspected `dist/unread-tab-previews/unread-tab-Khác.png`: selected Khác shows a red badge 4 matching two row badges of 2. Inspected light-theme density capture and selected/unselected tab captures: white numbers on the same red badge as rows, no extra header row, selection underline preserved. The selected Unread fixture also exercises 120 unread messages displayed as 99+ while retaining the exact accessible count. Zero counts omit the badge.

- All three navigation tests passed after isolating unrelated sticker-suggestion/debounced-draft effects in the fixtures.
- Density, narrow-toolbar, folder, composer and navigation regressions passed in the full application suite: **398 passed, 0 failed** (`dist/latest-changes-lib-tests.log`).
- No new dependencies, data changes or installer. Installed 1.0.8 is unchanged.
