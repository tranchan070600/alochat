# Implementation Plan: Windows distribution

**Branch**: `feat/windows-support` | **Date**: 2026-12-08 | **Spec**: [spec.md](spec.md)

## Summary

Reuse existing Windows native integrations; close packaging, CI and updater gaps. Build first to discover real regressions. Add a Python packaging entry point and Inno Setup installer, and extract release selection/download persistence into a small Rust module.

## Technical Context

**Language/Version**: Rust 2024, minimum 1.95; Python 3.11+ for packaging.
**Primary Dependencies**: Existing eframe/egui 0.37, windows 0.62, Inno Setup 6.
**Storage**: Existing SQLite and DPAPI session files, unchanged.
**Testing**: cargo test, Python unittest, actual Windows build, installer compile and GUI smoke check.
**Target Platform**: Windows 10/11 x64; preserve macOS 14+.
**Project Type**: Native desktop app.
**Performance Goals**: No new runtime dependency or background process.
**Constraints**: No remote publishing; unsigned local installer; use existing MSVC toolchain.
**Scale/Scope**: Root CI/release, packaging, resource metadata, updater selection and persistence.

## Constitution Check

Pre-design and post-design: PASS. Preserve profile identity and OS encryption; synthetic test data only; keep attribution; record platform-specific verification limits; no push or remote MR.

## Project Structure

- `scripts/package-windows.py`, `scripts/test-package-windows.py`: isolated deterministic packaging and tests.
- `packaging/windows/AloChat.iss`: per-user installer with unique product GUID.
- `vendor/zalo-rust/crates/zalo-app/src/updater.rs`: platform asset selection and safe saved updates.
- `vendor/zalo-rust/crates/zalo-app/{build.rs,windows.manifest,src/runtime.rs,src/state.rs}`: integration and metadata.
- `.github/workflows/{ci,release}.yml`: root platform matrix and aggregated release.
- `specs/001-windows-support/`: specification, decisions, tasks, verification and MR draft.

## Complexity Tracking

No constitution violations. Keep the internal `ZaloRust.exe`, data directory, AUMID and COM identities for compatibility; display AloChat in distribution and resource metadata.
