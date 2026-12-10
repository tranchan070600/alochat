# Chat list usability follow-up

Created: 2026-12-08. Requested outcome: fix chat-list collapse and composer focus, add a return-to-top control and draggable pinned-chat ordering, and deliver a new Windows installer containing all four changes.

## Requirements and acceptance

- The conversation list keeps its user-selected width and supports avatar-only rows; see `.specify/bugs/chat-list-collapse/assessment.md`.
- Selecting a conversation focuses its message composer once, preserving drafts; see `.specify/bugs/chat-selection-focus/assessment.md`.
- After scrolling down several rows, show an accessible return-to-top button inside the list in both normal and compact layouts. Clicking it returns to the first conversations without changing the selected conversation or sending a message. Hide it near the top.
- Keep filtering, hidden-chat restrictions, unread counts, context actions and file-drop targets usable.
- Allow dragging a pinned conversation above/below another pinned conversation in both layouts. Save the custom order per local account across restarts and incoming messages; preserve selection, pin membership, unseen filtered pins and normal ordering of unpinned chats.
- Verify with synthetic UI interactions and build a Windows release installer. Keep the running app untouched during automated testing; perform installation only when separately requested by the user. The user subsequently authorized installation and, after acceptance, committing and pushing to the fork's `feat/windows-support` branch.

## 1.0.3 follow-up

- Reselecting the active Messages navigation tab or an active primary conversation filter returns the conversation list to its beginning using the same action as the floating arrow. Preserve the selected chat, draft and filters. Switching from another navigation tab must keep the existing restore-conversation behavior. Support normal and avatar-only layouts.
- Make the primary filter tab bar more distinct with a clear selected surface, consistent target heights/spacing and legible unread counts. Preserve translations, secondary filter menus and usability at narrow widths in both themes.
- Refine the conversation context menu following the supplied Telegram reference: consistent vector icons beside actions, a clear icon/text/chevron grid, comfortable row spacing, grouped actions and distinct destructive actions. Preserve all existing commands, conditional entries, submenus, label toggles and confirmation dialogs. Apply equally to right-click and the row's more menu, including compact rows, dark/light themes and small windows.
- Deliver a local 1.0.3 Windows installer after automated interaction checks and visual inspection of synthetic renders. Do not automatically install, commit or push this follow-up.

## 1.0.4 density correction

The user's 1.0.3 acceptance feedback supersedes the two-row toolbar layout: keep primary tabs and classification/more controls on one row, reduce vertical whitespace around search and filters, and tighten conversation-row gaps without shrinking avatars or removing actions. At narrow widths, keep secondary controls visible and make overflowing tabs reachable. Preserve the existing tab highlight, reselect-to-top and icon menus. Verify the revised density in both themes and provide a local 1.0.4 installer.

The same release must include the user's subsequent message-level feedback: add icons and readable grouping to message context menus; keep the hover toolbar/menu usable while the pointer travels between them; put the reaction button first; and place reaction pills compactly at the lower-left inside the message bubble, following the supplied Telegram references. Preserve action permissions, submenus, confirmations, reaction toggling/details and readable timestamps, including media/album layouts.

## 1.0.6 focus and compact-width correction

- Clicking free space in the message-history area focuses that conversation's composer, including a popout window. Preserve draft text and child interactions such as selecting/copying text, links, reactions, message menus and scrolling. Disabled composers and multi-select mode must not acquire typing focus.
- Avatar-only conversation mode snaps to a fixed narrow width and cannot be widened by dragging. This supersedes the earlier drag-to-expand expectation. The existing search button explicitly reopens the full conversation list and focuses search; the expanded list remains resizable. Normalize compact widths saved by older releases and preserve the fixed layout across window-size changes.
- Verify with real egui synthetic interactions and render captures, then prepare a local Windows installer.

## 1.0.7 drag-to-snap correction

The user's acceptance feedback supersedes 1.0.6's drag-to-reopen restriction. Full conversation rows must never be narrower than the readable minimum (320 logical px). Dragging below it snaps directly to the fixed 76px avatar rail; dragging outward from the rail snaps directly to the readable minimum, then allows normal resizing up to 440px. There must be no intermediate stretched-avatar state, including while holding or reversing a drag. Preserve explicit search expansion, selection/drafts and other row interactions. Verify the live rendered width on every input frame, not only persisted width after releasing the mouse.

Also correct the top-left account avatar paint order: its border must stay behind the online indicator and its background-colored separator, with no line crossing the green dot.

## 2026-12-10 navigation and narrow-window correction

- Reselecting the active Messages rail button resets the conversation list to Priority, clears search/classification/secondary filters, and scrolls to the beginning. This supersedes the 1.0.3 filter-preservation rule for that button only. Preserve the open conversation, drafts, panel mode and Cloud restoration behavior; no network reload.
- Add a labelled collapse/expand chevron at the upper border between the list/sync panel and chat. Collapse to 76px; expand to the 320px readable minimum. Preserve splitter drag snapping and search expansion.
- At narrow window widths, title, badges and header action targets must not overlap. Overflow actions remain available in an icon-and-text menu. Composer actions must fit the space remaining after mic/translation, with overflow in More. Conversation names must truncate before timestamps and the row More button.
- Verify production egui interactions and rendered layouts using synthetic data, including long names, both themes, enlarged text and popouts. Keep installation/push separate from this correction.
