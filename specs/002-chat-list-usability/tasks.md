# Tasks

- [x] T001 Assess the reported collapse and focus bugs; define return-to-top acceptance.
- [x] T002 Add synthetic egui interaction tests and an isolated runtime command sink.
- [x] T003 Fix panel width feedback and implement compact avatar rows.
- [x] T004 Focus the correct composer once after conversation selection.
- [x] T005 Add and test return-to-top in both list layouts.
- [x] T006 Run relevant regression checks and review against the requirements.
- [x] T007 Build and verify a new Windows release installer; record limitations.
- [x] T008 Assess and implement pinned-chat drag reordering with durable per-account ordering.
- [x] T009 Test pinned ordering, rerun affected regressions and review all four requests before delivering the final T007 build.

## 1.0.3 follow-up

- [x] T010 Add and verify active-tab reselect scrolling with preserved selection/draft and navigation restoration.
- [x] T011 Refine the conversation context menu with aligned icons, grouped rows and unchanged actions/submenus; improve active-tab visibility and spacing.
- [x] T012 Verify menu interactions and inspect synthetic renders in dark/light themes and constrained windows; run affected app regressions.
- [x] T013 Review requirements and build/verify the local Windows 1.0.3 installer.

## 1.0.4 density correction

- [x] T014 Assess and fix excessive toolbar and conversation spacing; restore one-row filters while retaining narrow-width access.
- [x] T015 Verify the reported layout and related interactions, review rendered variants, and build/validate the 1.0.4 installer.
- [x] T016 Assess and fix message-menu hover retention; add consistent icon menu rows and put the reaction action first.
- [x] T017 Place reaction pills at the bubble's lower-left and verify message actions/reactions before the final T015 package.

## 2026-12-10 follow-up

- [x] T018 Assess reselected Messages defaults and overlapping narrow-window controls.
- [x] T019 Implement sidebar reset and the upper-divider collapse/expand control, preserving drafts and drag behavior.
- [x] T020 Budget header/composer controls and long conversation titles; retain actions through overflow menus.
- [x] T021 Verify reset, pointer targets, overflow actions and renders across widths/themes; run regressions and record results (376 app library tests passed; actual egui captures inspected).
- [x] T022 Build and verify release 1.0.8, reinstall on request while preserving profile data, and record the user's successful acceptance test.

## Composer More menu icons

- [x] T023 Assess the missing composer-menu icons and reuse shared icon rows, grouping, state indicators and viewport-bounded scrolling.
- [x] T024 Verify action dispatch, toggles, disabled items, submenu access and short-window scrolling; inspect dark/light production egui captures and run affected overflow regressions (4 new + 6 existing tests passed).

## Classification-backed chat folders

- [x] T025 Define folder requirements and reuse existing classification APIs and visual tokens in `spec.md` / `plan.md` (FR-F01–F05).
- [x] T026 Implement the folder column, counts, filter selection and management entry in `conversation_list/folders.rs`; integrate with Messages in `app.rs` and add translations in `i18n.rs`.
- [x] T027 Add production UI coverage in `conversation_list/folder_tests.rs` and update the existing harness for folder/panel measurements.
- [x] T028 Verify membership/filter sync, disabled hidden-chat exposure, create/edit commands, keyboard activation and narrow/short/compact layouts; inspect both themes and run affected regressions (63 conversation-list/UI tests passed).
- [x] T029 Compare implementation against FR-F01–F05 and record final evidence in `verification-folders.md` (no remaining gaps in this follow-up).

Dependencies: T025 → T026 → T027 → T028 → T029. Reuse the active feature artifacts and branch; no scaffolding or branch replacement is needed for this follow-up.

## Filter-tab unread emphasis

- [x] T030 Assess low-contrast inline tab counts and replace them with shared unread badges in `conversation_list.rs`.
- [x] T031 Inspect production tab renders and run existing density/navigation checks; record verification in `.specify/bugs/filter-tab-unread-badge/`.

## Conversation selection loading

- [x] T032 Assess selection latency in personal/group chats and delayed avatar retries; record `.specify/bugs/conversation-load-delay/assessment.md`.
- [x] T033 Separate selection refresh tasks, suppress superseded snapshots, reserve avatar capacity and wake idle image retries.
- [x] T034 Exercise actual history/profile/PNG loading against a loopback fixture, retry-deadline boundaries and transient failure recovery (6 tests passed).
- [x] T035 Run final regression checks and record installed-app verification limits in `.specify/bugs/conversation-load-delay/test.md`.

## Mobile history sync termination

- [x] T036 Assess nonterminating sync and repeated status/deadline resets in `.specify/bugs/mobile-sync-never-finishes/assessment.md`.
- [x] T037 Bound whole-transfer inactivity by persisted batches, guard the active flag and report partial results on interruption.
- [x] T038 Verify status chatter, durable progress, success, cancellation, panic and retained-count results; run existing sync regressions (all passed in the 398-test application suite).

## Windows 1.0.9 delivery (user requested)

- [x] T039 Build Windows release 1.0.9, create the installer/portable ZIP and verify versions, archive contents and hashes (see `verification-1.0.9.md`).
- [x] T040 Uninstall 1.0.8, install verified 1.0.9, verify profile fingerprints and registration, launch the app and report readiness for user testing (six profile files unchanged; responsive AloChat window confirmed).

## Folder rail follow-up

- [x] T041 Keep folder names visible at every width, wrap long names and measure row heights without overlapping fixed controls.
- [x] T042 Add direct folder drag ordering, insertion feedback and edge scrolling using the existing classification persistence command.
- [x] T043 Verify real pointer dragging/cancellation, correct order payloads, filtering/keyboard preservation, and wrapped text across widths/themes/text scales; inspect production renders and record evidence (67 UI tests passed; `.specify/bugs/folder-rail-usability/test.md`).

## Windows 1.0.10 delivery (user requested)

- [x] T044 Build and verify Windows release 1.0.10 with wrapped folder names, direct drag ordering and narrow-composer correction (see `verification-1.0.10.md`).
- [x] T045 Uninstall 1.0.9, install verified 1.0.10 while preserving profile data, and open the app for user testing (eight profile files unchanged; responsive AloChat window confirmed; user confirmed successful testing on 2026-12-10).

## False mobile-sync cancellation follow-up

- [x] T046 Assess the contradictory phone/desktop status and reproduce automatic cancellation from queue saturation and closed input (`.specify/bugs/mobile-sync-false-cancelled/assessment.md`).
- [x] T047 Preserve unique current-session batches, coalesce repeated statuses and separate explicit cancellation from internal/account/session errors.
- [x] T048 Verify both failing-before/passing-after regressions and all affected sync checks (32 passed); record the original account-reproduction and installed-version limits in `.specify/bugs/mobile-sync-false-cancelled/test.md`.

## Windows 1.0.11 delivery (user requested)

- [x] T049 Build and package release 1.0.11 from the committed mobile-sync fix; verify source fingerprints, versions and packaged binary hashes (103 input fingerprints unchanged; release and package match).
- [x] T050 Uninstall the registered old app, install 1.0.11 while preserving profile files, launch and verify a responsive window, then hand off for real-account sync testing (both installers exited 0; eight profile files unchanged; AloChat opened and responding).

## Composer height and custom label colors

- [x] T051 Reproduce the bottom-clipped editor, implement automatic upward sizing and verify narrow/short/popout/draft cases in `.specify/bugs/composer-bottom-clipping/` (four focused tests; actual clip bounds and renders verified).
- [x] T052 Define FR-C01–C05 and the additive custom-color plan, explicitly retaining all eight presets.
- [x] T053 Implement synchronized picker/RGB/HEX controls for label create/edit and invalid-input handling through the existing API commands.
- [x] T054 Verify actual color editing, preset preservation, cancellation/reopening, command payloads and compact/scaled layouts; inspect both themes and reconcile against FR-C01–C05 (five focused tests; final affected UI suite: 78 passed).

## GIF search follow-up

- [x] T055 Assess empty GIF results against request/parser/UI code and available reference response contracts (data_list/nested media fixture failed before fix).
- [x] T056 Fix confirmed parsing/request handling defects and expose retryable load failures separately from successful empty searches.
- [x] T057 Verify GIF parsing, loading/error/retry and result selection with synthetic data; record real-service validation limits (six protocol tests and five app/runtime/decoding tests passed).

## Repeated reactions and Windows 1.0.12 delivery

- [x] T058 Keep quick/extended reaction strips open after clicks and close on pointer leave; verify actual pointer sequences and message-menu regressions (2 focused tests and 70 final UI interaction tests passed; `.specify/bugs/reaction-popover-repeat/`).
- [x] T059 Build and package Windows 1.0.12 with composer sizing, additive custom colors, GIF search and repeated-reaction fixes; verify source fingerprints, versions and package hashes (14m22s build, 123 input hashes unchanged, Windows x64 setup and ZIP validated).
- [x] T060 Uninstall the registered old version, install verified 1.0.12, confirm profile preservation and responsive startup, and hand off for user testing (both installers exited 0; all eight profile files unchanged; responsive AloChat window opened).
