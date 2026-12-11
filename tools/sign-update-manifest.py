"""Sign local release artifacts. Never uploads artifacts or modifies GitHub secrets.

Requires Python cryptography. Private key is an explicitly supplied Ed25519 PEM file.
The public key printed by this tool is the ALOCHAT_UPDATER_PUBLIC_KEY build value.
"""
import argparse
import base64
import hashlib
import json
from pathlib import Path

from cryptography.hazmat.primitives import serialization
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey


def signed_bytes(item):
    fields = [item[k] for k in ("version", "os", "arch", "filename", "url", "size", "sha256")]
    return ("AloChat update manifest v1\n" + "\n".join(map(str, fields)) + "\n").encode("utf-8")


def build_entry(key, version, os_name, arch, path, url):
    allowed = {("windows", "x86_64"): {"AloChat-windows-x86_64-setup.exe", "AloChat-windows-x86_64.zip"},
               ("macos", "aarch64"): {"AloChat-macOS.zip"}, ("macos", "x86_64"): {"AloChat-macOS.zip"}}
    if path.name not in allowed.get((os_name, arch), set()):
        raise ValueError("Unsupported platform or filename")
    if not url.startswith("https://") or any(ord(c) < 32 or ord(c) == 127 for s in (version, url) for c in s):
        raise ValueError("Invalid version or HTTPS URL")
    size = path.stat().st_size
    if not 0 < size <= 512 * 1024 * 1024:
        raise ValueError("Package must be between 1 byte and 512 MiB")
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    item = dict(schema=1, version=version, os=os_name, arch=arch, filename=path.name,
                url=url, size=size, sha256=digest)
    item["signature"] = base64.b64encode(key.sign(signed_bytes(item))).decode("ascii")
    return item


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--key", required=True, type=Path, help="Ed25519 private PEM key; never committed")
    parser.add_argument("--version", required=True, help="Exact release tag, e.g. v1.1.0")
    parser.add_argument("--artifact", required=True, action="append", nargs=4,
                        metavar=("OS", "ARCH", "FILE", "HTTPS_URL"))
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    key = serialization.load_pem_private_key(args.key.read_bytes(), password=None)
    if not isinstance(key, Ed25519PrivateKey):
        parser.error("Expected an Ed25519 key")
    entries = [build_entry(key, args.version, os_name, arch, Path(path), url)
               for os_name, arch, path, url in args.artifact]
    identities = [(item["filename"], item["os"], item["arch"]) for item in entries]
    if len(set(identities)) != len(identities):
        parser.error("Duplicate artifact identity")
    args.output.write_text(json.dumps(entries, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    public = key.public_key().public_bytes(serialization.Encoding.Raw, serialization.PublicFormat.Raw)
    print("ALOCHAT_UPDATER_PUBLIC_KEY=" + base64.b64encode(public).decode("ascii"))
    print(f"Wrote {len(entries)} signed artifacts to {args.output}")


if __name__ == "__main__":
    main()
