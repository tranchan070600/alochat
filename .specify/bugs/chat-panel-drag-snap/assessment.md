# Bug Assessment: Snap conversation panel between readable and avatar widths

- **Slug**: chat-panel-drag-snap
- **Created**: 2026-12-09
- **Source**: User annotation and attached AloChat screenshot, after testing 1.0.6
- **Verdict**: valid
- **Severity**: medium

## Report

The expanded conversation list should have a readable minimum width. Dragging inward past that minimum should immediately switch to the fixed avatar rail. Dragging outward from the avatar rail should immediately restore the readable minimum. No intermediate, stretched avatar-only layout should appear. This supersedes 1.0.6's prohibition on dragging to reopen.

## Reproduction and cause

Drag the expanded panel inward and hold the pointer before releasing. The panel renders widths between its compact and full modes. In egui 0.37, `PanelState` is deliberately not persisted during an active resize, so 1.0.6's mode decision reads the old expanded size while content is already drawing compact. The earlier harness also inspected persisted panel state rather than the space actually allocated during each frame, missing this mismatch.

Relevant files: `ui/conversation_list/layout.rs`, `interaction_tests.rs`, `density_tests.rs`, and a focused panel drag test module. No network/runtime changes are needed.

## Proposed remediation

Use an explicit splitter gesture and render the panel at an exact width each frame: 76 logical pixels in compact mode, or 320–440 in expanded mode (default 344). Compute pointer-requested width relative to the panel's actual left edge, including the navigation rail. Shrinking below 320 snaps directly to 76. Pulling outward at least 12px from compact snaps to 320; keep a small direction-change guard until the pointer catches up to the expanded edge, preventing repeated flipping while the drag remains in the width gap. Preserve normal resizing above the minimum, search-button expansion and focus, chat state, scrolling and row dragging.

Normalize previously saved compact widths below 240 to 76; normalize old narrow expanded widths to the readable minimum. Keep panel identity and child scope stable. Persist the actual final rendered width, not a mid-drag size. No new dependency.

## Verification

Read the live rectangle allocated by the panel in the harness. Reproduce the missing snap before modifying production behavior. Test slow drags, held pointers, release and reversal in the gap, drag-to-reopen, continuing outward resizing, search expansion, saved-width restoration, window size changes, and navigation-rail offsets. Every rendered frame must be exactly compact or at least the expanded minimum. Verify selected thread/draft and row interactions remain intact; inspect dark/light synthetic renders at minimum width. Run the application regression suite and prepare a Windows release for acceptance.

## Risks

Custom splitter hit-testing must retain ownership during a snap, without stealing row or message clicks. The pointer can temporarily be away from the snapped edge, so gesture hysteresis and release behavior need real input-sequence coverage. Existing narrow-layout tests must be updated to the newly requested minimum rather than allowing unusable intermediate widths.
