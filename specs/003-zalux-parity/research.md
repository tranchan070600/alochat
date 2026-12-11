# Zalux parity research

Date: 2026-12-10. Baseline: AloChat 1.0.12, commit `0aa78c08c9b679688bd5a3a9cc61680e1cbd75ba`.
Reference: https://github.com/todo-laterx/zalux-r/tree/2bf9efbcdc8ce21a76f57f797795a8038cd17167

## Preservation

Implementation checkout: `C:/Users/Admin/.codex/worktrees/zalux-r-parity/ZALO_RUST`, branch `feat/zalux-r-parity`.
Keep the installed executable, account profiles, baseline checkout and installer untouched.
Reference is GPL-3.0-only; current project is MIT. Compare behavior and independently implement equivalents. Do not copy reference source into the MIT tree or change the application identity/framework.

## Evidence matrix

| Area | AloChat evidence | Gap / disposition |
|---|---|---|
| QR login, sessions | store/session.rs; DPAPI and Keychain | Present; preserve |
| Text, rich text, attachments, GIF, animated stickers | ui/chat_view.rs, modals.rs, runtime.rs | Present; inspect paste/lightbox edge cases; retain 1.0.12 fixes |
| Polls and reminders | state.rs CreatePoll, modals.rs draw_create_poll_modal | Poll duplication missing; editable draft before sending |
| Contact/group management | ui/contacts_view.rs | Local message-count/inactivity filtering and sorting missing |
| Typing privacy | state.rs AppSettings.send_typing_enabled | Present |
| Delivered/seen privacy | runtime.rs receipt emission paths | Dedicated opt-outs missing; must cover normal and E2EE paths, preserve protocol transport ACKs |
| Hidden chats | state.rs hidden_pin_md5; runtime.rs Hidden PIN commands | Present with server-compatible MD5; local slow hash differs from reference Argon2id |
| Recalled messages / trash | db.rs mark_recalled retains fields; UI hides body | Archive navigation missing; must not expose locked hidden conversations or resurrect erased content |
| Database protection | zalo-store/Cargo.toml rusqlite bundled; session.rs | Session is protected; message database is not SQLCipher encrypted |
| Offline Vietnamese search | db.rs messages_fts and fold_vietnamese | Present; reference's <50 ms claim not benchmarked |
| Storage management | modals.rs storage settings; db.rs get_storage_breakdown_by_thread | Present; validate cache/history distinction |
| Mobile sync | message_sync module | Present with recent Android fixes; no fresh account/device validation in this comparison |
| Updating | updater.rs; runtime.rs DownloadAndInstallAppUpdate | Missing artifact digest/signature verification; implement fail-closed path and signing tooling |
| 1:1/group calling, video, screen/system audio | voip_bridge.rs ZaloCall sidecar; proto/api/voip.rs | Existing integration is not an independent Rust media engine; verify UI and bridge capabilities separately |
| Quick reply when declining call | pending source verification | Track separately from native engine |
| Cross-platform packaging | Windows/macOS build scripts | Linux distribution is a gap; no Linux runtime available here |
| Resource use | no representative measurement | Do not repeat reference RAM/latency claims as verified results |

## Verification constraints

Use synthetic data, fake runtime command channels and temporary DBs. Do not send real messages, call contacts, change relationships, migrate the live account, publish signing keys or replace the installed release. Device-dependent checks remain explicitly unverified until executed.
