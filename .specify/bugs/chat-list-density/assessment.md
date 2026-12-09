# Bug Assessment: Excess space in conversation list

- **Slug**: chat-list-density (chosen from the report; no naming clarification needed)
- **Created**: 2026-12-08
- **Source**: User report and attached AloChat 1.0.3 screenshot
- **Verdict**: valid
- **Severity**: medium — wastes conversation-list space and regresses the user's preferred compact toolbar

## Report

The top area has too much vertical whitespace. Primary tabs and classification controls should share one row as before. Conversation rows also have excessive gaps.

## Reproduction

Open the conversation list in the installed 1.0.3 app. At a wide panel, observe the separate classification row, tall search section and gaps between chat cards. The supplied screenshot and current synthetic 1.0.3 renders both exhibit this behavior.

## Code paths and root cause

`conversation_list.rs`: `draw_search_header` reserves 64px with 16px vertical frame padding; `draw_filter_tabs` places primary tabs and secondary controls in separate horizontal containers. `conv_row_height` allocates 68px at normal font scale, with inherited 8px item spacing between rows. `layout.rs::show_panel` inherits global vertical spacing for the panel's top-level widgets. Confidence: high.

## Proposed remediation

Use a 44px search region with 6px vertical padding. Remove surplus top-level spacing inside this panel. Put tabs and fixed classification/more controls on one 32px row; show classification as a tagged icon at narrower widths and allow the primary tabs to scroll horizontally when all labels cannot fit. Preserve tab selection, reselect-to-top, tooltips, translations and menus. Reduce chat rows to 60px with 2px inter-row spacing and 6px inner vertical padding, retaining 48px avatars and text scaling. Keep virtualized rows at the same stride.

Files: `ui/conversation_list.rs`, `ui/conversation_list/layout.rs`, existing interaction harness and a focused density test module. Record the changed user requirement in feature 002 and deliver a local 1.0.4 package after verification. Do not replace the running app as part of automated checks.

## Verification and risks

Use real egui synthetic interaction tests and actual mesh previews at 440/344/248px widths, both themes and avatar-only mode. Check toolbar controls remain on one row, row stride decreases, classification opens, overflow tabs remain selectable, and existing collapse/focus/menu/reorder behavior passes. Review enlarged text visually. No account data, persistence, networking or new dependencies are involved.

## Open questions

None.
