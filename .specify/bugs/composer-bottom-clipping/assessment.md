# Bug Assessment: Composer clipped at the bottom

- Slug: composer-bottom-clipping
- Created: 2026-12-10
- Source: user screenshot and request to lift the composer when its input is clipped
- Verdict: valid
- Severity: medium

## Evidence

The bottom composer panel in `ui/chat_view.rs` uses a persisted height with a fixed 64px minimum. The editor can require extra rows for the conversation-name placeholder or the draft. Its scroll viewport forces a 56px minimum even when less space remains below the toolbar. The bottom panel clips content against its original bounds; growing child widgets extends below that boundary instead of moving the panel's top upward.

## Remediation

Measure the rendered composer's intrinsic height, including its actual wrapped editor content, toolbar and optional strips. Raise the bottom-anchored panel's minimum when required and trigger a fresh layout. Bound editor/auxiliary scrolling by the available viewport so the input and send control remain reachable in short windows. Preserve manual resize above the useful minimum, focus, drafts and action dispatch. Cover main and popout views using synthetic production egui frames; inspect captures at narrow widths and enlarged font scale.

## Scope

`ui/chat_view.rs`, a focused layout helper if needed, and the existing conversation-list UI harness/tests. No account data, runtime protocol or current installation changes. Original screenshot includes a sync error but this assessment concerns the composer layout only.
