# Bug Verification: Conversation list density

- **Slug**: chat-list-density
- **Tested**: 2026-12-08
- **Assessment**: ./assessment.md
- **Fix**: ./fix.md
- **Result**: verified for the density correction

The supplied 1.0.3 layout was reproduced by the actual egui harness, then exercised after the fix. Tabs and classification are aligned on one row. Normal row stride is 62px (previously 76px); pinned-card gaps are 4px including insets. Search/header whitespace is substantially reduced. Inspected final dark/light, 440/344/248px, avatar-only and maximum-font-size renders under `dist/previews-1.0.4/`. Text stays legible and does not collide.

| Check | Result |
|---|---|
| Focused real-egui interaction suite | 18 passed, 0 failed |
| Full app library regression | 347 passed, 0 failed, 90.87s |
| Narrow classification and overflow-tab gestures | Passed |
| Largest text title/preview separation | Passed |
| Existing collapse, focus, pinned drag, top scroll and menus | Passed |
| `git diff --check` | Passed |

Logs: `ui-1.0.4-focused.log` and `ui-1.0.4-regression.log` under `C:/Users/Admin/.codex/tools/zalorust-windows/`. These results precede the subsequent message-action changes; the combined final release requires fresh affected checks. The density-only release build was cancelled when the user expanded scope. Native 1.0.4 acceptance remains pending; automated checks use synthetic accounts and actual egui layouts/events.

Combined-release verification: the final production source passed all **353** app library tests (0 failures, 127.67s), including all density and related interaction checks. The six message tests also passed a focused follow-up after test-only fixture/coverage improvements. Final log: `ui-1.0.4-regression-final.log`. See the 1.0.4 release verification report for packaging status.

The user subsequently confirmed the installed 1.0.4 works correctly; see the release verification report for installation and acceptance evidence.
