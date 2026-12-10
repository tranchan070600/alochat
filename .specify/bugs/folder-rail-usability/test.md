# Bug Verification: Folder names and direct reordering

- Slug: folder-rail-usability
- Tested: 2026-12-10
- Assessment: ./assessment.md
- Fix: ./fix.md
- Result: verified for production UI behavior

## Checks performed

`cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib ui::conversation_list -- --test-threads=1`

Final result: **67 passed, 0 failed**, 122.68 seconds with production preview capture enabled. Log: `dist/folder-rail-final-tests.log`. No new compiler warnings; existing runtime/dead-code warnings remain.

The ten folder interaction scenarios include:

- Actual primary-button press/move/release in both directions at narrow and normal widths; exactly one complete, correctly indexed existing reorder command per valid drop.
- Same-position, adjacent unchanged position, outside, All/Manage, Escape and secondary-button drops leave order unchanged and issue no save command.
- Holding a drag near the scroll edge reaches the last of 24 folders while All/Manage remain fixed and the conversation list stays still.
- Folder selection, open conversation and draft survive ordering; filtering, reselection, keyboard navigation and manager commands remain functional.
- Long Vietnamese and unbroken names wrap below icons, fit their measured rows and do not overlap. Enlarged text and dark/light themes are covered.
- Send and text input bounds remain separate and inside the 680px viewport after the local width-budget correction.

Existing menu, message actions, pinned-chat dragging, unread tabs, keyboard focus and panel snapping regressions also passed. `rustfmt --check` on changed folder modules/tests and `git diff --check`: passed.

## Visual verification

Inspected actual production egui mesh renders in `dist/folder-rail-previews/`:

- `folders-wrapped-680.png`: names visible in the narrow dark layout; final image confirms the complete Send button.
- `folders-wrapped-850.png`: light theme, wrapped names centered beneath colored folder icons.
- `folders-wrapped-1100.png`: enlarged text, long names fully wrapped and rows separated.
- `folders-drag-insertion.png`: scrolled folder list, visible insertion line and fixed management control.
- `folders-avatar-680.png`: selected folder name remains visible beside an avatar-only chat list.

## Limits and delivery state

Tests exercise real production UI functions with synthetic account state and a captured command channel. Remote classification persistence/error behavior is reused unchanged and was inspected in the existing handler; no live account reorder request was sent. No installer was built or installed, and no commit/push was performed for this follow-up. The user's installed app remains AloChat 1.0.9 until a new release is built and installed.

FR-F05 and FR-F06 are covered; no remaining implementation gap was found in this follow-up. Extension hooks are empty.

## Subsequent requested installation

The user then explicitly requested a new build/reinstall. AloChat 1.0.10 was built, verified and installed over 1.0.9 on 2026-12-10. Eight profile files remained unchanged through uninstall/install; the new app opened with a responsive AloChat window. The user subsequently confirmed successful testing and requested commit/push. See `specs/002-chat-list-usability/verification-1.0.10.md`.
