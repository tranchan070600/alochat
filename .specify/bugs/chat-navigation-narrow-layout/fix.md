# Bug Fix: Chat navigation and narrow-window controls

- Slug: chat-navigation-narrow-layout
- Fixed: 2026-12-10
- Assessment: ./assessment.md
- Status: applied

## Changes

- `conversation_list.rs` and `nav_rail.rs`: one reset action restores Priority, clears sidebar search/labels/extra/date filters and scrolls to top; preserves selected chat, draft and panel size.
- `conversation_list/layout.rs`: an accessible 24px chevron on the upper divider requests a stable 76px/320px width. Its hit area does not overlap the drag handle, sync or header avatar.
- `chat_view.rs` and `chat_view/header_layout.rs`: title/badge width budgeting; a shared action renderer retains commands, permissions and popout behavior in the narrow action menu. Nested timer/translation menus use egui SubMenu rather than independent popups. Full title remains available through conversation/profile context.
- Composer slots are calculated after allocating mic and optional translate suggestion. Extra sticker/GIF/file/image/screenshot actions remain in More as space shrinks.
- Conversation title labels explicitly truncate within the remaining text region and retain left alignment.
- `conversation_list/interaction_tests.rs` exposes real accessibility bounds for tests. `responsive_tests.rs` covers navigation resets, toggle/drag behavior, long names, independent header/composer hit targets, popout/large text, GIF access, and timer submenu commands.

## Local verification

Existing navigation tests: 3 passed. Initial new tests exposed an independent nested-popup closure; the shared SubMenu path corrected it and the pointer-through-menu regression now passes. Final full suite and render review are recorded in test.md.

## Deviations and limits

The existing reaction test helper matched the new sidebar toggle by fill color/height in the light theme. Its matcher is now scoped to the chat region; the original two-pill, bubble-containment and reaction-command assertions remain intact. Test data and command receivers are synthetic; no account conversation is sent or modified. No installer, installation, commit or push is included in this source correction.
