# Classification-backed folder column verification

Date: 2026-12-10. Branch: `feat/windows-support`. Source-only follow-up; release 1.0.8 remains installed.

## Result

Implemented and verified FR-F01–F05. The Messages screen now places a folder column between the main rail and the conversation list. It uses existing classifications, assignment data and management commands. The preceding composer More-menu icon change remains included.

## Executed checks

Using the isolated Windows Rust toolchain and existing workspace lockfile:

- `cargo check --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib`: passed, including `app.rs` integration.
- `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib folder -- --test-threads=1`: 8 passed (7 folder-specific checks and one existing archive test); 12.06 seconds. Log: `dist/folder-tests.log`.
- Final revision: `cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib ui::conversation_list -- --test-threads=1`: **63 passed, 0 failed**, 35.13 seconds. Includes the seven folder checks, four composer-menu checks, filter/caching, hidden-chat, keyboard, panel snapping, menu, message/reaction and responsive regressions. Log: `dist/folders-ui-regressions.log`.
- `git diff --check`: passed.
- Spec Kit prerequisites resolved to `specs/002-chat-list-usability` with `SPECIFY_FEATURE_DIRECTORY` and `SPECIFY_FEATURE_NO_PERSIST=1`; existing pinned project configuration is unchanged. No extension hooks are registered.

The first keyboard scenario found that the custom folder control needed to acquire focus after a pointer click. It now calls `request_focus()` and uses native egui Space/Enter activation; the real Tab → Enter test passes without dispatching a message. Final compilation has only the pre-existing workspace/runtime/state/voice warnings.

## Requirement evidence and convergence

| Requirement | Implementation and observed evidence |
|-------------|--------------------------------------|
| FR-F01: column and fixed controls | `conversation_list/folders.rs` renders All, classification rows and management; `app.rs` mounts it only with the Messages sidebar. The 24-folder/short-window test reaches the final folder while All/management remain fixed. |
| FR-F02: filtering and preservation | Selection reuses sidebar reset, then AllCombined and one classification. Tests include archived/Other membership, hidden exclusion, preserved open chat/draft, reselection to top, and existing Messages reset. |
| FR-F03: existing management | Real pointer/text entry opens LabelManager and dispatches the existing create/edit commands. Its existing order/delete confirmation code remains in use. Conversation context-menu assignment writes the same cached membership fields consumed by the folder column. |
| FR-F04: live consistency | Single-pass counts exclude hidden chats, count unread non-muted conversations once, and refresh after membership/read changes. Tests cover multi-label highlighting, saved-order changes, exclusive selection and pruning a deleted label in avatar mode. |
| FR-F05: responsive/accessible | Production layouts inspected at 680, 900 and 1200 logical px, including enlarged text, avatar mode and English controls. Accessible labels retain full names; real Tab/Enter selection passes; main toolbar targets remain separate. |

No unmet requirement was found in the current follow-up, so no convergence tasks were appended. Existing earlier accepted changes were preserved and exercised by the relevant regression suite.

## Visual inspection

Captures were rendered from actual production egui meshes with synthetic account state, not a mockup. Inspected local artifacts under `dist/folder-previews/`:

- `folders-dark-selected.png`: selected category, unread badge, filtered rows and preserved composer draft.
- `folders-layout-680.png`, `folders-avatar-680.png`: narrow icon column and independent avatar list; no overlapping controls.
- `folders-layout-900.png`: light theme with maximum text scale, bounded long labels.
- `folders-layout-1200.png`: full desktop layout in light theme.
- `folders-many-short.png`: independently scrolled folder list and fixed management control.
- `folders-english.png`: English controls with original user-defined classification names/order.

## Usage and limits

Click a folder to see its chats. Click All to remove category filtering. Use Manage to create, rename, recolor, reorder or delete classifications through the existing manager. Assign chats through their existing right-click → Categories menu. Labels and memberships retain their existing persistence/synchronization behavior; this change introduces no new storage format.

Runtime workers were stubbed during UI testing: no real account data was read or sent and no live classification API operation was performed. Native screenshots remain unavailable in this environment, so visual checks used the production egui capture harness. No installer was built/installed and no commit/push was performed for these new requests.

## Follow-up: wrapped names and direct dragging

The user's subsequent feedback supersedes the original icon-only narrow layout and truncated names. FR-F05 now requires visible, centered, wrapped names at every width; FR-F06 adds direct primary-button drag ordering, insertion feedback and edge scrolling. These changes are implemented and verified by 67 passing conversation-list/UI tests, including four new folder scenarios. Updated production captures were inspected in both themes, at 680/850/1100px, enlarged text and avatar-only list mode. A related narrow-composer width budget was corrected so Send remains visible. See `.specify/bugs/folder-rail-usability/` for assessment, implementation and verification. The installed 1.0.9 release has not been replaced in this follow-up.

Subsequent delivery requested by the user: 1.0.10 is now built, verified, installed and opened for testing; see `verification-1.0.10.md`.
