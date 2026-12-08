# Distribution contract

- `python scripts/package-windows.py [debug|release] [--target x86_64-pc-windows-msvc] [--target-dir PATH] [--installer] [--iscc PATH]`.
- Default profile: release. Resolve target directory from `--target-dir`, `CARGO_TARGET_DIR`, or `vendor/zalo-rust/target`. Explicit `--target` selects its target subdirectory.
- Version: `ALOCHAT_VERSION` (optional leading v), falling back to workspace version. Require three numeric components, each <=65535.
- Validate a Windows x64 PE binary before packaging.
- Output: `dist/AloChat-windows-x86_64.zip`; optional `dist/AloChat-windows-x86_64-setup.exe`.
- ZIP includes `ZaloRust.exe`, root README, vendored MIT LICENSE and THIRD_PARTY_NOTICES.md. No wildcard inclusion of runtime/profile data.
- Installer uses a stable AloChat GUID, `%LOCALAPPDATA%/Programs/AloChat`, lowest privileges, and preserves user data on uninstall.
- Release uploader waits for all platform builds, then attaches both platforms' artifacts together.
