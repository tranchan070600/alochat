# Bug Assessment: Unread count on filter tabs lacks emphasis

- Slug: filter-tab-unread-badge (from the current user report)
- Created: 2026-12-10
- Verdict: valid; low severity, visual clarity

The user's screenshot shows `Khác (4)` as ordinary tab text next to red unread badges on conversation rows. `draw_primary_filter_tabs` appends the count in parentheses, and `filter_tab` gives the entire label the same foreground style.

Replace nonzero counts on Other and Unread tabs with the existing conversation unread-badge styling (red theme token, white count, 99+ cap). Keep the text label, exact count in accessible text/tooltips, selected styling, single-row density, horizontal overflow, click/reselection behavior and existing count semantics. Hide the badge at zero. Reuse the shared badge renderer; no data, backend or dependency change.

Verify using existing density and navigation interactions plus production egui captures in dark/light themes, selected/unselected states and 1/4/99+ counts. Keep the current source-only scope; no packaging, installation or push was requested.
