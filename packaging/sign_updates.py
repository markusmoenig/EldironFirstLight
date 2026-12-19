"""Build signed portable updates and a flat APT repository in the desktop bundle."""
import base64
import email.utils
import gzip
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parent
WINDOWS = "eldiron-first-light-x86_64-pc-windows-msvc"
LINUX = "eldiron-first-light-x86_64-unknown-linux-gnu"


def portable(binary, platform):
    # Publish only the executable to the in-app updater. Never unpack archives
    # into the user's installation, where projects may also live.
    Path(f"{platform}.gz").write_bytes(gzip.compress(binary, mtime=0))
    return {"size": len(binary), "sha256": hashlib.sha256(binary).hexdigest()}


def run(*args, **kwargs):
    return subprocess.check_output(args, **kwargs)


def sign_portable(work, key):
    with zipfile.ZipFile(WINDOWS + ".zip") as archive:
        windows = portable(archive.read("Eldiron First Light.exe"), "windows")
    with tarfile.open(LINUX + ".tar.gz") as archive:
        linux = portable(archive.extractfile(LINUX + "/bin/eldiron-first-light").read(), "linux")
    version = tomllib.loads((ROOT.parent / "Cargo.toml").read_text())["package"]["version"]
    manifest = {"version": version, "windows": windows, "linux": linux}
    payload = work / "manifest"
    payload.write_bytes(json.dumps(manifest, separators=(",", ":")).encode())
    public = run("openssl", "pkey", "-pubout", "-outform", "DER", input=key)
    pinned = base64.b64decode((ROOT / "update-key.base64").read_text())
    if public != bytes.fromhex("302a300506032b6570032100") + pinned:
        raise ValueError("Unexpected desktop signing key")
    signature = run("openssl", "pkeyutl", "-sign", "-rawin", "-inkey", "/dev/stdin",
                    "-in", payload, input=key)
    (work / "signature").write_bytes(signature)
    (work / "public.der").write_bytes(public)
    run("openssl", "pkeyutl", "-verify", "-rawin", "-pubin", "-keyform", "DER",
        "-inkey", work / "public.der", "-in", payload, "-sigfile", work / "signature")
    Path("update.json").write_text(json.dumps({
        "payload": base64.b64encode(payload.read_bytes()).decode(),
        "signature": base64.b64encode(signature).decode(),
    }) + "\n")
    Path("manifest.json").write_text(json.dumps({"version": version, "automaticUpdates": True}) + "\n")


def sign_apt(work, key, packages):
    if packages.count(b"Package: ") != 1 or not packages.startswith(b"Package: eldiron-first-light\n"):
        raise ValueError("Expected exactly one Eldiron First Light package")
    Path("Packages").write_bytes(packages)
    Path("Release").write_text(
        "Origin: EldironFirstLight\nLabel: Eldiron First Light\nArchitectures: amd64\n"
        f"Date: {email.utils.formatdate(usegmt=True)}\nSHA256:\n"
        f" {hashlib.sha256(packages).hexdigest()} {len(packages)} Packages\n"
    )
    gpg = ("gpg", "--homedir", work, "--batch", "--yes")
    run(*gpg, "--import", input=key)
    run(*gpg, "--digest-algo", "SHA256", "--output", "InRelease", "--clearsign", "Release")
    run("gpgv", "--keyring", ROOT / "linux/eldiron-first-light.gpg", "InRelease")


if __name__ == "__main__":
    desktop = os.environ.pop("FL_UPDATE_SIGNING_KEY").encode()
    apt = os.environ.pop("FL_APT_SIGNING_KEY").encode()
    os.chdir(sys.argv[1])
    with tempfile.TemporaryDirectory() as tmp:
        sign_portable(Path(tmp), desktop)
        sign_apt(Path(tmp), apt, run("dpkg-scanpackages", ".", "/dev/null"))
