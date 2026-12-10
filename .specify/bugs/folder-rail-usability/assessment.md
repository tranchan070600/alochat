# Bug Assessment: Folder names and direct reordering

- Slug: folder-rail-usability (generated for this follow-up)
- Created: 2026-12-10
- Source: user text and attached AloChat/Telegram comparison
- Verdict: valid
- Severity: medium — folder navigation is difficult in narrow windows; direct ordering is unavailable.

## Report

“thư mục chưa nắm kéo thay đổi vị trí được và thiếu tên (dài quá cho xuống dòng) như telegram”

## Reproduction and evidence

Open Messages with classifications and a viewport below 900 logical pixels. `folders::draw` sets a 48px compact rail; `folder_button` skips text entirely. At larger widths it truncates names to one row. Folder buttons use click-only sensing and do not dispatch a reorder command. Existing classification management already saves order using `ReorderConversationLabelsV2`.

## Proposed remediation

Keep a narrow, fixed-width icon-and-name rail at every supported viewport. Center and wrap names beneath the icon, measuring their height before allocation so text never overlaps the next folder. Keep All and Manage fixed, with independently scrolling folders. Use existing palettes, vector icons, accessible names and keyboard behavior.

Add direct primary-button dragging of existing folders, with insertion feedback and edge scrolling. A valid release updates their order and sends the existing classification reorder command; cancelled, outside, same-position and fixed-control drops do nothing. Preserve the selected folder/chat and draft. Reuse current server persistence/error reporting and do not introduce a second order store.

## Files and checks

Change `conversation_list/folders.rs`, a focused reorder child module, its folder interaction tests, and the production/test draw call sites. Update the existing feature specification/plan/tasks for the revised narrow-width requirement. Verify real egui pointer gestures, correct order payloads, persistence-handler usage, keyboard selection, wrapped text bounds, long/unbroken/Vietnamese names, large text, both themes and narrow/short/avatar layouts.

## Risks and questions

Wrapping increases row height and must not displace fixed controls. Drag gestures must not select a chat or conflict with scrolling. Existing server API accepts numeric classification IDs only. No unresolved user decisions; no live account mutations are needed for testing. Project extension hooks are empty.
