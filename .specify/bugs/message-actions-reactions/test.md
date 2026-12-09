# Message actions and reactions — verification

Tested 2026-12-08. Result: verified with actual egui layouts and gestures using synthetic account data.

## Automated checks

- Full application library suite: **353 passed, 0 failed**, 127.67 seconds, single-threaded because UI font scale is global. This includes existing list collapse, focus, pin reorder, reselect/top-scroll, filtering and menu regressions plus six message tests.
- After improving reaction fixtures to use actual Zalo wire codes and adding the short-menu scroll-to-action assertion, reran all six message tests: **6 passed, 0 failed**, 30.34 seconds. No production source changed after the full suite.
- Hover journey: message → toolbar gap → first reaction action → more menu → translation submenu → reply. Owner retained, reply targets the original message without sending; Escape and outside-click dismiss menus.
- Context menu: icon/text columns aligned in dark/light themes; short viewport can scroll to and invoke the existing delete-for-me command in the isolated command sink.
- Reactions: lower-left inside incoming/outgoing text and photo/album frames; aggregate album counts; icon toggle and count details still target the correct message; outgoing width changes and returns after adding/removing reactions.
- Multiple reactions wrap within narrow bubbles at maximum font scale, preserving metadata. Compared actual-egui render previews for dark/light/narrow, photo/album, many reactions and large text.
- Existing message-menu command/modal/confirmation variants and occurrence counts match the pre-extraction implementation. No plain-text action buttons remain in the extracted message menu.
- `git diff --check` passed. Compiler reports only the existing workspace license / unused assignment / dead-code warnings.

## Evidence

Logs under `C:/Users/Admin/.codex/tools/zalorust-windows/`: `ui-1.0.4-regression-final.log`, `ui-1.0.4-messages-final.log`. Rendered previews under `dist/previews-1.0.4/`: `message-menu-{dark,light,short,short-scrolled}.png`, `message-submenu-dark.png`, `message-reactions-{dark,light,narrow,many,large-text}.png`, `message-photo-{peer,self}.png`, `message-album-{peer,self}.png`.

## Limits and delivery

These are actual application egui render/event tests, without the user's account or any live sends. Media previews use loading placeholders; Windows Vietnamese font coverage is used, and some non-Vietnamese/non-Latin language names retain the existing fallback glyph limitation. The user subsequently installed and accepted 1.0.4. Release 1.0.4 packaging is recorded in `specs/002-chat-list-usability/verification-1.0.4.md`. The automated test phase left the running 1.0.3 installation untouched. The later installation of 1.0.4, acceptance and authorization to commit/push are recorded in the release verification report.
