<!-- Sync impact: initial constitution 1.0.0; five principles and workflow added; no deferred items. -->
# AloChat Constitution

## Core Principles

### I. Preserve platform behavior
Reuse the existing Rust workspace and platform modules. Windows changes MUST preserve macOS behavior and existing account data formats.

### II. Protect local data
Sessions MUST retain native OS protection (Windows DPAPI, macOS Keychain). Tests MUST use synthetic accounts and temporary directories. Never commit personal data or proprietary binaries.

### III. Verify actual behavior
Build and run relevant tests on the target platform before claiming support. Record checks that could not run and distinguish them from passing checks.

### IV. Keep changes reviewable
Implement the requested scope with focused modules and reproducible packaging. Preserve upstream license and attribution. Do not replace the existing application with a reference fork.

### V. Respect release ownership
Do not push, publish, deploy, or create remote review requests without explicit authorization. Preparing local packages and MR text is permitted.

## Constraints

Windows x64 is the initial distribution target. Keep existing native Rust/egui architecture and dependencies unless a verified failure requires a change.

## Development Workflow

Record feature requirements, plan, tasks, and verification in this project. Follow specification, planning, implementation, convergence, and actual verification. Existing authorization carries across stages.

## Governance

User instructions take precedence. Amend principles with an explicit rationale and semantic version update. Review changes against these principles before handoff.

**Version**: 1.0.0 | **Ratified**: 2026-12-08 | **Last Amended**: 2026-12-08
