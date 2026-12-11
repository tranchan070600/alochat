"""Local signing contract tests with disposable, synthetic keys and packages."""
import base64
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

spec = importlib.util.spec_from_file_location("signer", Path(__file__).with_name("sign-update-manifest.py"))
signer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(signer)


class ManifestSigningTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="alochat-signing-test-")
        self.addCleanup(self.temp.cleanup)
        self.asset = Path(self.temp.name) / "AloChat-windows-x86_64-setup.exe"
        self.asset.write_bytes(b"package")
        self.key = Ed25519PrivateKey.from_private_bytes(bytes([42] * 32))  # Public test fixture only.

    def entry(self, version="v9.0.0", os="windows", arch="x86_64", url="https://example.invalid/setup.exe"):
        return signer.build_entry(self.key, version, os, arch, self.asset, url)

    def test_signature_covers_canonical_metadata_and_tampering_fails(self):
        entry = self.entry()
        payload = signer.signed_bytes(entry)
        expected = (f"AloChat update manifest v1\nv9.0.0\nwindows\nx86_64\n{self.asset.name}\n"
                    f"https://example.invalid/setup.exe\n7\n{entry['sha256']}\n").encode()
        self.assertEqual(payload, expected)
        signature = base64.b64decode(entry["signature"])
        self.key.public_key().verify(signature, payload)
        entry["size"] += 1
        with self.assertRaises(InvalidSignature):
            self.key.public_key().verify(signature, signer.signed_bytes(entry))

    def test_rejects_unsupported_platform_invalid_url_and_empty_package(self):
        for kwargs in ({"os": "linux"}, {"arch": "arm64"}, {"url": "http://example.invalid/a"},
                       {"version": "v1\nother"}):
            with self.assertRaises(ValueError):
                self.entry(**kwargs)
        self.asset.write_bytes(b"")
        with self.assertRaises(ValueError):
            self.entry()

    def test_python_fixture_matches_the_rust_verifier_fixture(self):
        fixture = Path(__file__).parents[1] / "vendor/zalo-rust/crates/zalo-app/src/updater/test-manifest.json"
        self.assertEqual(self.entry(), json.loads(fixture.read_text(encoding="utf-8")))


if __name__ == "__main__":
    unittest.main()
