# Research

- Baseline: `phucph1998/alochat`, commit `6b0bc99`. Existing Windows DPAPI, tray, COM toast activation, media, clipboard and build resources already exist. Root CI/release are macOS only.
- Reference inspected locally: `phucnguyentvp1/zalorust`, commit `73849bde5e5ffff21537e92886891db510e9c857`. This is a different ctdozlite application with egui 0.29/glow, rather than this workspace's egui 0.37/wgpu. Replacing modules would regress AloChat-specific functionality. Reuse the existing Windows implementation instead.
- Decision: Windows x64 ZIP plus Inno Setup 6 installer. It matches native MSVC builds and per-user distribution; ARM64 expansion is separate.
- Decision: preserve `ZaloRust.exe` and storage/AUMID identities. Branding is changed only for the AloChat distribution, avoiding account migration and notification regressions.
- Decision: explicit compatible release names; Windows installer preferred, ZIP fallback; macOS retains its existing ZIP name. Reject unrelated artifacts.
- Decision: save the Windows update and open its containing folder, prompting the user to close the app and install. Avoid implementing a new privileged self-update process.
- Verified issues: root updater prefers any macOS ZIP, non-macOS downloads are discarded, and the vendored installer uses upstream branding. Its GUID and the Windows 10 supportedOS manifest were verified programmatically as valid (tool output masks GUIDs); no manifest correction is needed. AloChat receives its own stable installer GUID.
- Local prerequisites: MSVC 2022 Community installed; Rust absent from PATH. Isolated Rust stable 1.100.1 installed under the Codex tools directory without modifying user PATH.
