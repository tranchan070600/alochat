# Message actions and reactions — remediation

Implemented on 2026-12-08 for local release 1.0.4.

- Read stored `Option<Rect>` / `Option<String>` with the correct egui temporary-memory types. This restores the hover corridor and popup owner lock; native Escape/outside-click handling remains active.
- Extract message menu rendering into `ui/chat_view/message_menu.rs`, sharing vector icon/text/submenu styling with conversation menus through `ui/action_menu.rs`. Keep all existing command, modal and confirmation branches; use a bounded scrolling menu in short windows. Style the hover translation popup consistently too.
- Put the existing reaction action first in the hover toolbar, preserving its encryption restriction and popup behavior.
- Render compact reactions within the lower-left footer of incoming/outgoing text, sticker, photo/GIF and album frames. Share footer logic in `message_reactions.rs`, retain wire reaction matching, album aggregation, icon toggle and count detail actions. Remove the redundant icon/count divider; keep selected feedback.
- Reserve footer width for short outgoing messages and hash reaction content in the bubble measurement cache. Wrap reactions and metadata safely at narrow widths / enlarged text.
- Add actual-egui gesture/layout regression tests and test-only rendered previews without account, network or storage workers.

Initial four message interaction tests passed; expanded media/scaling and full regression results are recorded separately in test.md. Release packaging follows final verification. No installation, commit or push is performed by this remediation.
