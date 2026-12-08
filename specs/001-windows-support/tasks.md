# Tasks: Windows distribution

## Phase 1: Setup
- [x] T001 Inspect root and reference code, record decisions in specs/001-windows-support/research.md.
- [x] T002 Initialize local Spec Kit and record spec, plan and contracts in specs/001-windows-support/.

## Phase 2: Foundation
- [x] T003 Prepare isolated Rust/MSVC build environment for vendor/zalo-rust/Cargo.toml.

## Phase 3: US1 - Run and install Windows app
Independent check: build, launch login window, compile installer and inspect ZIP contents.
- [x] T004 [US1] Add packaging regression cases in scripts/test-package-windows.py.
- [x] T005 [US1] Implement scripts/package-windows.py and packaging/windows/AloChat.iss.
- [x] T006 [US1] Correct Windows resource/compatibility metadata and compile failures in vendor/zalo-rust/crates/zalo-app/.
- [x] T007 [US1] Build and launch Windows app; record evidence in specs/001-windows-support/verification.md.

## Phase 4: US2 - Compatible updates
Independent check: mixed-platform fixtures and safe download persistence tests.
- [x] T008 [US2] Implement and test asset selection/persistence in vendor/zalo-rust/crates/zalo-app/src/updater.rs.
- [x] T009 [US2] Wire Windows update save flow and release version into runtime.rs, state.rs and build.rs.

## Phase 5: US3 - Reproducible contribution
Independent check: root workflows cover both OS families and artifacts agree with updater names.
- [x] T010 [US3] Add Windows checks and aggregate release artifacts in .github/workflows/ci.yml and release.yml.
- [x] T011 [US3] Document Windows prerequisites, install/update steps and limits in README.md.

## Phase 6: Verification and handoff
- [x] T012 Run appropriate Rust and packaging checks and review git diff; record specs/001-windows-support/verification.md.
- [x] T013 Run convergence review and prepare specs/001-windows-support/merge-request.md.

## Dependencies and execution
T001–T003 precede implementation. T004 precedes T005; T005/T006 precede T007.
T008 precedes T009. T010 depends on packaging names and updater contract. T012/T013 follow all changes.
Independent reads and checks can run concurrently; edits are sequential. MVP is US1, followed by US2 and US3.
