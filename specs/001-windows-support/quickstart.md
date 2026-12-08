# Validation guide

Prerequisites: Windows x64, Rust stable >=1.95, Visual Studio Desktop development with C++, Windows SDK and CMake, Python >=3.11; Inno Setup 6 for installer.

From repository root:

```powershell
cargo build --locked --release --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app
cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-proto -p zalo-store
cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app
python scripts/test-package-windows.py
python scripts/package-windows.py release --installer
```

Check ZIP contents, launch the app to the login screen, and confirm installer metadata and default per-user destination. Do not log into a real account automatically. Run macOS build/tests through the macOS CI job before merge. See verification.md for actual results on this workstation.
