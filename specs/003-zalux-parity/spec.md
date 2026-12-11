# Feature Specification: Zalux parity
**Branch**: feat/zalux-r-parity · **Created**: 2026-12-10 · **Status**: implementation

User asks to preserve the current version, inspect Zalux, add missing functionality and propose bug/UI/UX improvements. Clarification: prioritize **all** groups.

## User scenarios and acceptance
1. **P1 Preserve daily use.** Installed 1.0.12, original checkout, installer and account profiles remain unchanged. Verify hash and Git state at handoff.
2. **P1 Reuse polls.** Duplicate opens an editable creation form carrying question, choices and policies, but not votes, IDs, participants, pin state or expired deadline. Cancel sends nothing; Create sends a new poll.
3. **P1 Understand local interaction.** Friends/groups can be filtered and sorted by recorded message count and inactivity. Explain incomplete local history. Protect hidden chats. Show load/error/retry. Batch relationship changes require selection, confirmation, sequential results and cancellation.
4. **P1 Control privacy.** Independently disable typing/delivered/seen indicators, including E2EE, without disabling transport ACKs or incoming history. Defaults preserve baseline.
5. **P1 Protect updates/data.** Verify version, platform, filename, size, SHA-256 and Ed25519 before installation. Missing trust anchor fails closed. Optional encrypted DB migration must pass wrong-key/interruption/recovery tests before live opt-in.
6. **P2 Recall archive.** Review locally retained recalled/deleted messages with provenance, without revealing locked hidden threads or resurrecting erased content. Explicit retention controls.
7. **P2 Calls.** Compare/fill 1:1/group voice/video, screen/system audio and decline/reply gaps. Independent media engine needs codec/capture/transport implementation and controlled endpoint tests before claiming parity.
8. **P2 Complete comparison/UX proposal.** Cover rich paste, media/lightbox, cards, stickers, reminders, labels, search, sync, storage, Linux and resource behavior. Disposition each as existing/implemented/proposed/blocked/unverified with evidence.

## Requirements
- FR-01 Keep original release and data untouched; independent feature worktree.
- FR-02 Independently implement behavior without copying GPL reference source into MIT.
- FR-03 Retain Rust/egui, macOS, localization and command/event/account boundaries.
- FR-04 Failures terminate loading with retry; reject stale account responses.
- FR-05 No live messages/calls/relationship mutations/installation/publication in tests.
- FR-06 Track every group; never equate partial tests with complete parity.
- FR-07 Verify native UI at compact size and enlarged text with synthetic renders.

## Edge cases

## Follow-up: merged folder navigation and installation

User now explicitly requests building, uninstalling the old release and installing the new release for testing. This supersedes preservation of the installed executable in US1/FR-01 for this delivery; preserve account/session/history data and the original source checkout. No push/publication is authorized.

US9: Add an explicit collapse/expand control for the navigation rails. Expanded: current avatar/menu rail plus separate classification rail. Collapsed in Messages: one fixed-width rail with existing avatar, expand control, All chats and category folders below; hide ordinary nav/settings/theme/tools buttons and the standalone management footer. Folder names still wrap, counts/filter/reselection/drag order still work. Preserve selected chat, draft and label filters when toggling. Persist preference with default expanded for existing settings. Avatar menu and All-folder context menu retain access to account/settings/folder management. Keep this separate from chat-list avatar-only mode.

Verify native renders at normal/short windows and larger font; toggle both directions, keyboard activation, reload settings, folder filtering/drag, and unchanged draft. Build version 1.0.13, verify package, reinstall while preserving profile files, then open installed app for the user's tests.
Closed/expired/anonymous polls; incomplete history; tied timestamps; account switches; hidden threads; missing/invalid update metadata, wrong platform/version, truncation/timeout; migration interruption; unavailable devices; narrow windows and keyboard focus.

## Success criteria
Full evidence matrix; relevant passing tests and native captures for additions; honest unverified/remaining list. Installed SHA-256 unchanged:
01099C6F53D7D4F0055A62B5EDF689BD07B0680878E1FD1504FD38408FBB9EBC.
