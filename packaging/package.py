"""Package the Windows or Linux standalone release built by Cargo."""

import argparse
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import tomllib
import zipfile


ROOT = Path(__file__).resolve().parents[1]
APP_ID = "com.moenig.EldironFirstLight"
TITLE_FONT_LICENSE = ROOT / "assets/fonts/Cinzel-OFL.txt"
BODY_FONT_LICENSE = ROOT / "assets/fonts/Roboto-OFL.txt"
WINDOWS = "x86_64-pc-windows-msvc"
LINUX = "x86_64-unknown-linux-gnu"

# winit and wgpu load display and GPU libraries dynamically.
LINUX_RUNTIME = [
    "fontconfig", "fonts-dejavu-core", "libegl1", "libvulkan1",
    "libwayland-client0", "libwayland-cursor0", "libwayland-egl1",
    "libx11-6", "libx11-xcb1", "libxcb1", "libxcursor1", "libxi6",
    "libxkbcommon0", "libxkbcommon-x11-0", "libxrandr2",
]


def package_linux(binary, output, name, deb):
    with tempfile.TemporaryDirectory(prefix="eldiron-first-light-package-") as temporary:
        work = Path(temporary)
        package = work / "package"
        usr = package / "usr"
        executable = usr / "bin/eldiron-first-light"
        for source, destination, mode in [
            (binary, executable, 0o755),
            (ROOT / f"packaging/linux/{APP_ID}.desktop",
             usr / f"share/applications/{APP_ID}.desktop", 0o644),
            (ROOT / "apple/Assets.xcassets/AppIcon.appiconset/Mac-256@1x.png",
             usr / f"share/icons/hicolor/256x256/apps/{APP_ID}.png", 0o644),
            (TITLE_FONT_LICENSE, usr / "share/doc/eldiron-first-light/Cinzel-OFL.txt", 0o644),
            (BODY_FONT_LICENSE, usr / "share/doc/eldiron-first-light/Roboto-OFL.txt", 0o644),
        ]:
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, destination)
            destination.chmod(mode)

        with tarfile.open(output / f"{name}.tar.gz", "w:gz") as archive:
            archive.add(usr, arcname=name)

        if not deb:
            return

        debian = work / "debian"
        debian.mkdir()
        (debian / "control").write_text(
            "Source: eldiron-first-light\n"
            "Maintainer: Eldiron First Light\n\n"
            "Package: eldiron-first-light\n"
            "Architecture: any\n"
            "Description: Eldiron First Light\n",
            encoding="utf-8",
        )
        result = subprocess.check_output(
            ["dpkg-shlibdeps", "-O", f"-e{executable}"], cwd=work, text=True,
        )
        linked = next(
            line.removeprefix("shlibs:Depends=")
            for line in result.splitlines()
            if line.startswith("shlibs:Depends=")
        )
        dependencies = ", ".join(dict.fromkeys(linked.split(", ") + LINUX_RUNTIME))
        version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
        metadata = package / "DEBIAN"
        metadata.mkdir()
        # Keep the repository key scoped to this source. APT owns /usr/bin.
        conffiles = []
        for source, path in [
            ("eldiron-first-light.gpg", "etc/apt/keyrings/eldiron-first-light.gpg"),
            ("eldiron-first-light.sources", "etc/apt/sources.list.d/eldiron-first-light.sources"),
            ("eldiron-first-light.pref", "etc/apt/preferences.d/eldiron-first-light.pref"),
        ]:
            dest = package / path
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / "packaging/linux" / source, dest)
            dest.chmod(0o644)
            # Keep the source and its key together until the package is purged.
            conffiles.append("/" + path)
        (metadata / "conffiles").write_text("\n".join(conffiles) + "\n")
        (metadata / "control").write_text(
            f"Package: eldiron-first-light\n"
            f"Version: {version.replace('-', '~', 1)}\n"
            "Architecture: amd64\n"
            "Section: games\n"
            "Priority: optional\n"
            "Maintainer: Eldiron First Light\n"
            f"Depends: ca-certificates, {dependencies}\n"
            "Recommends: xdg-desktop-portal | zenity\n"
            "Description: Eldiron First Light\n"
            " Build and explore first-person role-playing games.\n",
            encoding="utf-8",
        )
        subprocess.run(
            ["dpkg-deb", "--build", "--root-owner-group", package, output / "eldiron-first-light_amd64.deb"],
            check=True,
        )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", choices=[WINDOWS, LINUX], required=True)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--output", type=Path, default=ROOT / "target/dist")
    parser.add_argument("--deb", action="store_true", help="Also build a Debian package on Linux")
    args = parser.parse_args()
    if args.deb and args.target != LINUX:
        parser.error("--deb requires the Linux target")

    binary = args.binary.resolve(strict=True)
    args.output.mkdir(parents=True, exist_ok=True)
    name = f"eldiron-first-light-{args.target}"
    if args.target == WINDOWS:
        with zipfile.ZipFile(args.output / f"{name}.zip", "w", zipfile.ZIP_DEFLATED) as archive:
            archive.write(binary, arcname="Eldiron First Light.exe")
            archive.write(TITLE_FONT_LICENSE, arcname="licenses/Cinzel-OFL.txt")
            archive.write(BODY_FONT_LICENSE, arcname="licenses/Roboto-OFL.txt")
    else:
        package_linux(binary, args.output, name, args.deb)


if __name__ == "__main__":
    main()
