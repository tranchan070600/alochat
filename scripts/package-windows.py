"""Package the native Windows x64 build without collecting any profile data."""
import argparse
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import tempfile
import tomllib
import zipfile


def normalize_version(raw):
    version = raw.strip().removeprefix("v")
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        raise ValueError("Version must be three numbers, for example v1.2.3")
    if any(int(part) > 65535 for part in version.split(".")):
        raise ValueError("Windows version components must be <= 65535")
    return version


def validate_binary(binary):
    with binary.open("rb") as source:
        header = source.read(64)
        if len(header) != 64 or header[:2] != b"MZ":
            raise ValueError(f"Not a Windows PE executable: {binary}")
        source.seek(struct.unpack_from("<I", header, 0x3C)[0])
        pe = source.read(6)
    if len(pe) != 6 or pe[:4] != b"PE\0\0" or struct.unpack_from("<H", pe, 4)[0] != 0x8664:
        raise ValueError(f"Expected a Windows x64 PE executable: {binary}")


def find_iscc(explicit=None):
    if explicit:
        compiler = Path(explicit)
    else:
        found = shutil.which("ISCC.exe") or shutil.which("iscc")
        compiler = Path(found) if found else Path(os.environ.get("ProgramFiles(x86)", "C:/Program Files (x86)")) / "Inno Setup 6/ISCC.exe"
    if not compiler.is_file():
        raise FileNotFoundError("Inno Setup 6 compiler missing; install it or pass --iscc PATH")
    return compiler.resolve()


def package(root, profile="release", target=None, target_dir=None, installer=False, iscc=None):
    root = Path(root).resolve()
    if profile not in ("debug", "release"):
        raise ValueError("Profile must be debug or release")
    if target not in (None, "x86_64-pc-windows-msvc"):
        raise ValueError("Only the x86_64-pc-windows-msvc target is packaged")
    vendor = root / "vendor/zalo-rust"
    manifest = tomllib.loads((vendor / "Cargo.toml").read_text(encoding="utf-8"))
    version = normalize_version(os.environ.get("ALOCHAT_VERSION", manifest["workspace"]["package"]["version"]))
    build_dir = Path(target_dir or os.environ.get("CARGO_TARGET_DIR", vendor / "target"))
    if not build_dir.is_absolute():
        build_dir = root / build_dir
    if target:
        build_dir /= target
    binary = (build_dir / profile / "ZaloRust.exe").resolve()
    validate_binary(binary)
    compiler = find_iscc(iscc) if installer else None
    files = {
        "ZaloRust.exe": binary,
        "README.md": root / "README.md",
        "LICENSE": vendor / "LICENSE",
        "THIRD_PARTY_NOTICES.md": root / "THIRD_PARTY_NOTICES.md",
    }
    for source in files.values():
        if not source.is_file():
            raise FileNotFoundError(source)
    output = root / "dist"
    output.mkdir(exist_ok=True)
    archive = output / "AloChat-windows-x86_64.zip"
    with tempfile.TemporaryDirectory(prefix="alochat-package-", dir=output) as temporary:
        staged = Path(temporary) / archive.name
        with zipfile.ZipFile(staged, "w", zipfile.ZIP_DEFLATED) as zip_file:
            for name, source in files.items():
                zip_file.write(source, name)
        staged.replace(archive)
    setup = None
    if compiler:
        subprocess.run([
            str(compiler), f"/DProjectRoot={root}", f"/DBinaryPath={binary}",
            f"/DAppVersion={version}", f"/DOutputDir={output}",
            str(root / "packaging/windows/AloChat.iss"),
        ], check=True)
        setup = output / "AloChat-windows-x86_64-setup.exe"
        if not setup.is_file():
            raise FileNotFoundError(f"Installer compiler did not produce {setup}")
    return archive, setup


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", nargs="?", choices=("debug", "release"), default="release")
    parser.add_argument("--target", choices=("x86_64-pc-windows-msvc",))
    parser.add_argument("--target-dir", type=Path)
    parser.add_argument("--installer", action="store_true", help="Also compile the Inno Setup installer")
    parser.add_argument("--iscc", type=Path, help="Path to Inno Setup 6 ISCC.exe")
    args = parser.parse_args()
    try:
        artifacts = package(Path(__file__).resolve().parent.parent, **vars(args))
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Windows packaging failed: {error}\n")
    for artifact in artifacts:
        if artifact:
            print(artifact)


if __name__ == "__main__":
    main()
