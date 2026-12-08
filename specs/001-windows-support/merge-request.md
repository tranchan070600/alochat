# Add Windows x64 distribution and platform-aware updates

AloChat already contains native Windows integrations, but the root project only builds/releases macOS packages. Its updater selects macOS ZIPs on Windows and discards the downloaded bytes.

This contribution adds an AloChat Windows x64 ZIP and per-user Inno Setup installer, extends root CI/release workflows to Windows, and makes update selection platform-specific. Windows downloads are saved to a fresh directory with instructions to close the app and install manually. The existing executable/profile/notification identities and macOS update path remain compatible.

Windows executable metadata now includes the application icon, AloChat name and release version. The reminder ledger regression test uses an injected notification boundary so it runs deterministically without displaying real notifications or depending on workstation permissions.

## Validation

- Windows MSVC workspace tests: 638 passed, 2 existing live-auth tests ignored.
- Packaging fixture tests: 8 passed, covering Unicode/space paths, architecture validation, required inputs and archive contents.
- Inno Setup 6.7.4 compiled the installer successfully; CI compiler bootstrap executed successfully with Authenticode verification.
- Optimized Windows release build passed. Silent install/uninstall passed with a matching binary hash and preserved profile. DirectX 12 startup passed; the user confirmed both the login/QR screen and successful installation/startup.
- Root workflow YAML and PowerShell syntax parsed successfully; `git diff --check` passed.
- See [verification.md](verification.md) for final release build, package and launch results and remaining manual checks.

## Review notes

- Initial release target is Windows x64. Artifacts are unsigned.
- Microsoft Visual C++ Redistributable x64 is a runtime prerequisite; the download link is documented. The installer does not bundle that runtime.
- Real-account login, messaging, calls, toast delivery/click-through and macOS execution need platform/account acceptance checks.
- The reference fork was inspected but no application modules were copied: its ctdozlite/egui 0.29 architecture differs from this workspace.
- Prepared on `feat/windows-support`; the user authorized committing and pushing this branch to `tranchan070600/alochat`. Remote PR/MR creation and release publication are outside this handoff.
