"""Check packaging with synthetic PE files; never touch a real user profile."""
import importlib.util
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile


SCRIPT = Path(__file__).with_name("package-windows.py")


class WindowsPackagingTest(unittest.TestCase):
    def setUp(self):
        spec = importlib.util.spec_from_file_location("package_windows", SCRIPT)
        self.packaging = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.packaging)
        self.tmp = tempfile.TemporaryDirectory(prefix="alochat packaging Việt ")
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.target = self.root / "build cache"
        self.binary = self.target / "release/ZaloRust.exe"
        self.binary.parent.mkdir(parents=True)
        data = bytearray(256)
        data[:2] = b"MZ"
        struct.pack_into("<I", data, 0x3C, 0x80)
        data[0x80:0x84] = b"PE\0\0"
        struct.pack_into("<H", data, 0x84, 0x8664)
        self.binary.write_bytes(data)
        vendor = self.root / "vendor/zalo-rust"
        vendor.mkdir(parents=True)
        (vendor / "Cargo.toml").write_text('[workspace.package]\nversion = "1.2.3"\n')
        (vendor / "LICENSE").write_text("MIT fixture license")
        (self.root / "README.md").write_text("AloChat fixture")
        (self.root / "THIRD_PARTY_NOTICES.md").write_text("upstream attribution")
        (self.binary.parent / "session.dat").write_text("must not be packaged")

    def package(self, **kwargs):
        with patch.dict(os.environ, {}, clear=True):
            return self.packaging.package(self.root, target_dir=self.target, **kwargs)

    def test_zip_contains_only_binary_and_notices(self):
        archive, installer = self.package()
        self.assertIsNone(installer)
        self.assertEqual(archive.name, "AloChat-windows-x86_64.zip")
        with zipfile.ZipFile(archive) as zip_file:
            self.assertEqual(set(zip_file.namelist()), {
                "ZaloRust.exe", "README.md", "LICENSE", "THIRD_PARTY_NOTICES.md"
            })
            self.assertEqual(zip_file.read("ZaloRust.exe"), self.binary.read_bytes())

    def test_explicit_target_and_environment_directory(self):
        destination = self.target / "x86_64-pc-windows-msvc/release/ZaloRust.exe"
        destination.parent.mkdir(parents=True)
        self.binary.rename(destination)
        with patch.dict(os.environ, {"CARGO_TARGET_DIR": str(self.target)}, clear=True):
            archive, _ = self.packaging.package(self.root, target="x86_64-pc-windows-msvc")
        self.assertTrue(archive.is_file())

    def test_missing_binary_fails_without_archive(self):
        self.binary.unlink()
        with self.assertRaises(FileNotFoundError):
            self.package()
        self.assertFalse((self.root / "dist/AloChat-windows-x86_64.zip").exists())

    def test_non_pe_or_arm_binary_rejected(self):
        for payload in (b"not an executable", b"MZ" + bytes(80)):
            self.binary.write_bytes(payload)
            with self.assertRaises(ValueError):
                self.package()

    def test_wrong_machine_rejected(self):
        data = bytearray(self.binary.read_bytes())
        struct.pack_into("<H", data, 0x84, 0xAA64)
        self.binary.write_bytes(data)
        with self.assertRaises(ValueError):
            self.package()

    def test_version_validation(self):
        self.assertEqual(self.packaging.normalize_version("v1.2.3"), "1.2.3")
        for version in ("", "1.2", "1.2.3-beta", "1.2.70000", "../1.2.3", '1.2.3"'):
            with self.assertRaises(ValueError, msg=version):
                self.packaging.normalize_version(version)

    def test_installer_arguments_keep_space_paths_intact(self):
        compiler = self.root / "Inno Setup/ISCC.exe"
        compiler.parent.mkdir()
        compiler.write_bytes(b"fixture")
        def compile_fixture(args, **kwargs):
            self.assertIn(f"/DBinaryPath={self.binary.resolve()}", args)
            self.assertIn("/DAppVersion=1.2.3", args)
            self.assertTrue(kwargs["check"])
            (self.root / "dist/AloChat-windows-x86_64-setup.exe").write_bytes(b"installer")
            return subprocess.CompletedProcess(args, 0)
        with patch.object(self.packaging.subprocess, "run", side_effect=compile_fixture):
            _, installer = self.package(installer=True, iscc=compiler)
        self.assertTrue(installer.is_file())

    def test_requested_installer_cannot_silently_succeed_without_compiler(self):
        with self.assertRaises(FileNotFoundError):
            self.package(installer=True, iscc=self.root / "missing.exe")


if __name__ == "__main__":
    unittest.main()
