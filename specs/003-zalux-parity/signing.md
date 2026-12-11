# Signed updates

No production key has been generated or installed, and no release was published in this task.
Release owner supplies an Ed25519 private PEM key to `tools/sign-update-manifest.py`. Keep the private key outside Git.
Build the application with the corresponding base64 raw public key in `ALOCHAT_UPDATER_PUBLIC_KEY`.

Example (placeholders, not executed):
```powershell
python tools/sign-update-manifest.py --key C:/secure/release-private.pem --version v1.1.0 --artifact windows x86_64 dist/AloChat-windows-x86_64-setup.exe https://github.com/OWNER/REPO/releases/download/v1.1.0/AloChat-windows-x86_64-setup.exe --output dist/alochat-update-manifest.json
```

Upload the exact package and manifest together only when publication is authorized. The client checks signed version, platform, architecture, filename, URL, size and digest. Missing key/manifest, altered data, timeout and oversized responses fail closed. Existing unsigned releases remain available manually from their release page; the built-in path does not claim they are verified.

The signature's canonical byte sequence is UTF-8: domain `AloChat update manifest v1`, then version, OS, arch, filename, URL, decimal size and lowercase SHA-256, each separated and terminated by LF. schema must be 1. Private keys are never present in client binaries or source.
