# Chat history and sticker fixes

- Constrain history rows to their original width. Measure outgoing bubbles within their allocated row and wrap text inside the actual frame space after avatar and selection controls. Account for margins and stroke in album sizing.
- Send the local page to the UI before notification maintenance. Avoid redundant lookups and writes for existing read conversations. Keep the rendered snapshot and parsed attachments on identical pages. Match history loading completion to its own thread.
- Use a shared sticker pack cache and one in-flight request per pack or query. Resolve results by category or current search text. Reuse the store's fallback endpoint for both callers.
- Cache filtered store rows, skip offscreen cards and use static thumbnails on a separate four-permit queue. Start a full preview when the pointer rests over a tile for 120 ms.
