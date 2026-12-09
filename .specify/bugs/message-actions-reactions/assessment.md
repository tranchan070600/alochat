# Bug Assessment: Message actions and reactions

- **Slug**: message-actions-reactions (derived from the user's follow-up)
- **Created**: 2026-12-08
- **Source**: User report and four attached AloChat/Telegram screenshots
- **Verdict**: valid
- **Severity**: medium — message actions become unreachable while moving the pointer into the menu

## Report and reproduction

Hover a chat message, open its more menu, then move the pointer into that menu. The menu disappears before an action can be chosen. Its text-only entries are also difficult to distinguish. The user requests icons matching the conversation menu, the reaction button first in the hover toolbar, and compact reaction pills at the bubble's lower-left like the provided Telegram examples.

## Root cause and scope

`chat_view.rs` stores `Option<Rect>` and `Option<String>` in egui temporary memory for the floating toolbar rect/owner, but reads them as `Rect`/`String`. These typed reads return no value, breaking the hover corridor and popup-owner lock. Message context menus still use plain text buttons. Reaction pills are rendered after the full message row and choose full-row alignment rather than placement inside the bubble.

## Preferred remediation

Read the stored memory types consistently and preserve the owner while the popup is open. Move the reaction button before reply/copy/translate. Reuse the conversation menu's icon/text/arrow style through a small shared UI helper, retain all existing message commands, submenus, conditional/disabled actions and destructive confirmations, and constrain tall menus to the viewport. Extract the message menu into a child module for reviewability. Place compact reaction pills at the lower-left of message bubbles (including outgoing messages and media albums), keeping timestamps readable and preserving reaction toggle/detail behavior. Update outgoing bubble measurement/cache inputs if the new footer changes width.

Files may include `ui/chat_view.rs`, a message-menu child module, a shared action-menu module, `ui/mod.rs`, the conversation-menu helper import, and focused synthetic message interaction tests. No protocol, storage or live-account changes.

## Verification

Drive actual egui frames to reproduce the pointer path from bubble to toolbar, into menu and submenu, then select an action. Verify close-on-Escape/outside, reaction-button order and commands, pill/detail interactions and bubble placement for incoming/outgoing/album cases. Inspect dark/light and narrow previews. Rerun affected application regressions and include these changes with the density correction in the final local 1.0.4 installer; the earlier density-only release build was cancelled before completion.

## Open questions

None; the user's examples establish the visual direction. No automatic installation, commit or push is part of these automated checks.
