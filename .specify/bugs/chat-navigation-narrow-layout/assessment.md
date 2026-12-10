# Bug Assessment: Chat reset and narrow-window controls

- Slug: chat-navigation-narrow-layout (inferred from the reports)
- Created: 2026-12-10
- Source: user reports and supplied screenshots
- Verdict: valid
- Severity: medium — overlapping targets prevent reliable navigation and message actions.

## Report and reproduction

Reselect Messages after choosing Other/search/classification: the list only scrolls, rather than returning to its default Priority view. At a narrow window size, the conversation header's title/badges overlap the full action strip, composer icons overlap the mic, and a long conversation name overlaps its time/more target. The user also requests a collapse/expand button at the top of the divider between sync/list and chat.

## Suspected code and root cause

- `ui/nav_rail.rs`: active Messages only calls request_scroll_to_top.
- `ui/conversation_list/layout.rs`: a stable snapping splitter exists but has no explicit toggle.
- `ui/chat_view.rs`: header reserves the full action strip with a minimum title width even when it cannot fit; title badges have no remaining-space budget. Composer compact mode still draws seven fixed actions plus mic/translation.
- `ui/conversation_list.rs`: the title LayoutJob wrap limit can be replaced by Label's layout behavior.

Confidence: high from source and screenshot; validate using production egui frames with synthetic data.

## Remediation and acceptance

- Reset sidebar filters/search and scroll to top when reselecting Messages; preserve selected conversation/draft and the Cloud restoration path. Do not send a network reload.
- Add an accessible chevron toggle centered on the upper divider. Keep both snap modes and drag semantics; do not consume nearby sync/header controls.
- Budget header title/badges and actions independently. Use a labelled action menu when width is insufficient; keep all existing actions and permissions.
- Budget composer slots after mic/translation, move overflow actions into its existing menu, and truncate conversation names within their actual width.
- Test pointer targets, reset state, draft preservation, drag/toggle interactions, long group titles, narrow/wide layouts, popouts and themes. Inspect actual egui render captures.

## Risks

Nested action menus and picker anchors must keep working. No storage/protocol changes or real contact messages are needed. Installation and push remain separate requests.
