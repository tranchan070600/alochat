# Bug Assessment: GIF picker reports no results

- Slug: gif-search-empty
- Created: 2026-12-10
- Source: user screenshot searching `cr7` in the GIF picker
- Verdict: valid (error masking confirmed; remote failure cause under investigation)
- Severity: medium

## Evidence

`runtime.rs` maps failed trending/search requests to empty vectors with `unwrap_or_default()`. The app then clears loading and displays an empty-result message, hiding network/service/decoding errors. The parser only unwraps one of `gifs/items/data` and otherwise silently returns an empty vector. Current tests only cover flat synthetic records. The screenshot alone cannot identify which remote response occurred, and the installed app did not log these errors.

## Remediation

Verify supported response shapes against available reference implementations, reproduce parser defects with synthetic fixtures, then normalize valid GIF metadata. Propagate failed requests distinctly from successful empty searches with retry and bounded loading. Preserve query matching, pagination, recent/favorite GIFs and existing send actions. Validate parser/runtime/UI behavior offline; report separately any real-account end-to-end checks not performed.

## Scope

GIF protocol parsing, request result handling, picker error/retry state and focused tests. Keep the in-progress custom label colors and composer sizing changes. No automatic messages, installer, account modifications or publishing.
