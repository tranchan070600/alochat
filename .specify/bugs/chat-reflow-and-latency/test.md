# Verification on Windows, 2026-12-14

The original narrow-history test failed at a right edge of 680.8 in a 656-point window. After dragging the list from 76 to 320 points the new layout passed for personal and group chats. Checked rendered text, outgoing alignment and reaction placement in the egui capture.

The chat tests cover reusing a cached page after switching away, refreshing reaction changes, stale selections, stalled auxiliary work and avatar loading under pressure.

The sticker tests cover out-of-order responses, deduplication, sprite cropping and separate queues. With 150 packs and 240 items the picker requested at most 24 sticker thumbnails and 16 pack icons initially. Opening the store issued one catalog request. The scroll test requested fewer than 40 pack icons cumulatively. Reviewed both store captures.

Ran the locked offline zalo-app library suite with one test thread. All 449 tests passed. These checks use synthetic data and local test services. Live account latency and frame times on the installed release remain unmeasured.
