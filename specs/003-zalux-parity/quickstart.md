# Synthetic verification
Use this worktree and cached Rust toolchain. Never launch a dev build with the installed user's profile.
1. cargo test --manifest-path vendor/zalo-rust/Cargo.toml with focused package/test filters.
2. Run existing ui::conversation_list::interaction_tests harness with fake commands; set ALOCHAT_UI_PREVIEW_DIR to isolated capture directory.
3. Verify poll cancel sends nothing, activity says local history, hidden threads stay excluded, unsigned/tampered updates fail.
4. Check installed hash and original checkout state.

## Repeatable Windows commands

```powershell
$env:RUSTUP_HOME='C:/Users/Admin/.codex/tools/zalorust-windows/rustup'
$env:CARGO_HOME='C:/Users/Admin/.codex/tools/zalorust-windows/cargo'
$env:PATH="$env:CARGO_HOME\bin;C:\Program Files\Microsoft Visual Studio\2022\Community\Common7\IDE\CommonExtensions\CMake\CMake\bin;$env:PATH"
$env:CARGO_TARGET_DIR='C:/Users/Admin/.codex/tools/zalorust-windows/target'
$env:CARGO_PROFILE_DEV_DEBUG='0'
$env:CARGO_PROFILE_TEST_DEBUG='0'
$env:CARGO_INCREMENTAL='0'
cargo test --offline --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib -- --test-threads=1
cargo test --offline --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-proto --lib
cargo test --offline --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-store --lib
cargo test --offline --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-store --features sqlcipher --lib
```

For only the new UI captures, set `ALOCHAT_UI_PREVIEW_DIR` to this worktree's `dist/parity-preview` and use the `parity_` test filter with `--test-threads=1`. The UI harness uses shared font-scale state; parallel UI tests are not deterministic. Unset the preview variable before running the complete suite if no other captures are needed.

New entry points when a separate test build is eventually launched with an isolated test profile:
- Contacts → Tương tác: local friend/group stats and selected management.
- Tools menu → Tin đã thu hồi / đã xóa: retained local archive and explicit cleanup.
- Poll detail → Nhân bản bình chọn: editable draft, cancel safely.
- Privacy settings → Đã nhận / Đã xem: two independent toggles.
- Incoming call → Từ chối và soạn trả lời: creates a draft for manual sending.

SQLCipher is opt-in at compile time and is not an installed-app migration UI. The `encrypt_profile_copy` example takes an existing **offline** source DB and a **new** destination. It does not run schema migration on the source. Keep destination `.db` and `.db.key` together; the key is bound to the OS account/vault. This is not a portable cross-machine backup or a recovery-key solution. Missing keys and interrupted copies fail closed. Do not replace a daily-use DB with this experimental copy.

Signed update setup is documented in `signing.md`. The test fixture seed is public test-only data and must never be used for real releases.
