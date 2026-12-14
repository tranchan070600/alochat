# Chat reflow and interaction latency

Reported on Windows, 2026-12-14. Confirmed layout and scheduling defects in the message history, sticker picker and store. Severity medium.

- Expanding the conversation list leaves about 260 points for history in the screenshots. A 220-point minimum inner width plus frame, margins and peer avatar can exceed that space and widen subsequent rows.
- Returning to a conversation repeats local writes and notification work before publishing its local page. Even identical results invalidate parsed attachments and the message snapshot.
- Switching packs repeats requests and completions lack the originating pack or keyword. Store rows request textures and animate even outside the viewport.

Verify with the egui harness for incoming and outgoing text across list transitions, rapid switches with cached data, delayed sticker results and a large scrollable sticker list. Check the existing application tests for regressions.
