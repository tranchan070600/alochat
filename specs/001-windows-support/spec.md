# Feature Specification: Windows distribution

**Feature Branch**: `feat/windows-support`
**Created**: 2026-12-08
**Status**: Ready for implementation
**Input**: Review AloChat and contribute Windows support, using phucnguyentvp1/zalorust as a reference where helpful.

## User Scenarios & Testing

### User Story 1 - Run AloChat on Windows (Priority: P1)

Windows x64 users can build, launch and install AloChat without macOS tools.
**Why this priority**: The public project currently documents and packages only macOS.
**Independent Test**: Build on Windows, launch to the login screen, produce a ZIP and installer.

**Acceptance Scenarios**:
1. Given a Windows development machine with documented prerequisites, building produces a runnable app.
2. Given the packaged app, extracting the ZIP or running the per-user installer makes AloChat available without administrator access.
3. Given an existing profile, packaging and installation do not delete its data.

### User Story 2 - Receive a compatible update (Priority: P2)

Users checking updates see only an artifact compatible with their OS and architecture.
**Why this priority**: The current updater prefers macOS and discards downloaded bytes on Windows.
**Independent Test**: Mixed release fixtures select the right artifact, and saved download contents match the response.

**Acceptance Scenarios**:
1. Given a release containing macOS and Windows assets, each platform selects its compatible package.
2. Given no compatible asset, no install action is offered.
3. Given a Windows download, its bytes are saved and its folder opens with clear instructions to close the app and run the installer.

### User Story 3 - Review a reproducible contribution (Priority: P2)

Maintainers can validate both platforms and produce Windows release artifacts from the root workflows.
**Why this priority**: Workflows inside vendor directories are not the root project's CI.
**Independent Test**: Inspect the workflow matrix, run local checks, and review documented results.

**Acceptance Scenarios**:
1. Pull requests run Windows and macOS checks.
2. An authorized release builds both platforms before publishing their packages together.
3. The local contribution includes build instructions and a factual MR draft without pushing or publishing.

### Edge Cases

- Missing binary, wrong binary architecture, invalid version, missing installer compiler, paths containing spaces or Unicode.
- Release with unrelated ZIPs, wrong architecture, path traversal in an asset name, or no assets.
- Existing account data and upstream application identity remain compatible.

## Requirements

### Functional Requirements

- **FR-001**: Support Windows 10/11 x64 build and launch with documented prerequisites.
- **FR-002**: Produce AloChat-branded ZIP and per-user installer, including license and notices.
- **FR-003**: Select updates by OS and architecture, without falling back to an incompatible archive.
- **FR-004**: Save Windows downloads safely and provide honest manual installation guidance.
- **FR-005**: Include Windows in root CI and release packaging, preserving macOS checks.
- **FR-006**: Preserve existing session encryption, profile paths and macOS behavior.
- **FR-007**: Record executable verification, limitations and MR text locally; no remote publication.

## Success Criteria

### Measurable Outcomes

- **SC-001**: Windows build starts to a visible login window without a fatal error.
- **SC-002**: ZIP and installer contain the app and required attribution, with zero personal profile files.
- **SC-003**: All compatible/incompatible release fixtures pass, including missing-asset cases.
- **SC-004**: Relevant storage, protocol, runtime, sync and packaging checks have recorded results.

## Assumptions

- Initial Windows release is x64; native ARM64 packaging is outside this contribution.
- Preserve existing Windows platform integrations and account storage identity.
- Installer and downloaded updates require a user-initiated install; no unattended self-replacement.
- Login and real messaging require the user's account and are not performed automatically.
- macOS execution checks run on its CI runner; this workstation is Windows.
