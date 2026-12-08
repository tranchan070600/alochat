# Chat list usability follow-up

Created: 2026-12-08. Requested outcome: fix chat-list collapse and composer focus, add a return-to-top control and draggable pinned-chat ordering, and deliver a new Windows installer containing all four changes.

## Requirements and acceptance

- The conversation list keeps its user-selected width and supports avatar-only rows; see `.specify/bugs/chat-list-collapse/assessment.md`.
- Selecting a conversation focuses its message composer once, preserving drafts; see `.specify/bugs/chat-selection-focus/assessment.md`.
- After scrolling down several rows, show an accessible return-to-top button inside the list in both normal and compact layouts. Clicking it returns to the first conversations without changing the selected conversation or sending a message. Hide it near the top.
- Keep filtering, hidden-chat restrictions, unread counts, context actions and file-drop targets usable.
- Allow dragging a pinned conversation above/below another pinned conversation in both layouts. Save the custom order per local account across restarts and incoming messages; preserve selection, pin membership, unseen filtered pins and normal ordering of unpinned chats.
- Verify with synthetic UI interactions and build a Windows release installer. Keep the running app untouched during automated testing; perform installation only when separately requested by the user. The user subsequently authorized installation and, after acceptance, committing and pushing to the fork's `feat/windows-support` branch.
