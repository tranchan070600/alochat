# Bug Fix: Decode GIF results and expose retryable failures

- Slug: gif-search-empty
- Fixed: 2026-12-10
- Assessment: ./assessment.md
- Status: applied; verified by focused and regression tests

## Confirmed cause

The public `zca-js` 2.4.0 response contract uses `data_list` and nested `normal`, `original`, `hd` and `preview` media. The old parser returned an empty list for this successful response. A synthetic regression failed before the fix (`dist/gif-parser-before.log`) and passed after it.

Reference: [zca-js 2.4.0 public release archive](https://registry.npmjs.org/zca-js/-/zca-js-2.4.0.tgz), files `dist/models/Giphy.d.ts` and `dist/apis/searchGiphyGif.d.ts`. The local inspected archive is `dist/gif-reference/zca-js-2.4.0.tgz` and is not shipped with the app.

## Changes

- Focused `api/stickers/gif_list.rs` normalizes nested media URLs/dimensions and `data_list`, retaining legacy flat URLs and supported wrappers. Malformed nonempty response data is an error instead of a successful empty result.
- `runtime/gif_requests.rs` bounds requests to 20 seconds and returns explicit failures separately from empty successful results. Trending, search, pagination and category requests use it.
- `AppState` and event handling track failures for the matching query, avoid unrelated trending responses clearing a search, and clear errors on success/account reset.
- The picker shows a retry action for the failed query/page and retains already loaded results. Error messages do not expose server payloads or request credentials.

## Verification scope

Protocol fixtures, a fake runtime receiver and production egui rendering only. No real messages or account modifications. Real-service search/download/sending remains an installed-build acceptance check.
