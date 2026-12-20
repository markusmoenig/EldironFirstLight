---
title: Downloads and updates
description: Install First Light on macOS, Windows or Linux, check for updates, restart safely or update through APT on Debian and Ubuntu.
---

Choose a [desktop download](/#downloads) for your platform. The Mac build supports Apple silicon and Intel. Windows and Linux require a 64-bit Intel or AMD processor. These are early development builds. Keep backup copies of your `.efl` projects as the file format evolves.

**On Linux, we recommend the portable .tar.gz for automatic update checks and in-app installation.** This works on Arch Linux, Debian and Ubuntu too. Choose the .deb if you prefer to manage updates with [APT](#debian-and-ubuntu).

## Windows and portable Linux

**Upgrading from 0.3.0 or earlier?** The update service moved to eldiron.com. Download version 0.3.1 or later once from [Downloads](/#downloads) and extract it into a new folder. Open the new copy to resume automatic checks.

- **Windows** — Extract the ZIP to a folder you can write to. Open **Eldiron First Light.exe**.
- **Linux** — Extract the portable archive in your home directory. Open the extracted folder and run `./bin/eldiron-first-light`.

First Light checks for updates in the background when you open it. Click **Update available** in the top right, or choose **File → Check for Updates…** (**Ctrl+U**) while editing. If you’re playing, stop Play first. Apply or cancel any pending style changes before checking.

<Screenshot file="desktop-menu.png" alt="File menu with Check for Updates highlighted and an example Update available button on the right." />

Choose **Update & Restart** to download the new editor. First Light checks the signed release information, file size and checksum before replacing the executable. If you have unsaved changes, choose **Save** to keep them. **Cancel** leaves the current version running. After the restart, First Light reopens your saved project.

Choose **Later** to keep working. If the check fails, you can still use the editor and try again from the File menu.

## Debian and Ubuntu

Download the `.deb` and open a terminal in the folder where you saved it. Install it with APT so it can fetch any missing dependencies.

```sh
sudo apt install ./eldiron-first-light_amd64.deb
```

The package adds a signed First Light repository. Use your system’s software updater for future versions, or run the following commands.

```sh
sudo apt update
sudo apt install --only-upgrade eldiron-first-light
```

Save your work and reopen First Light after upgrading. **Check for Updates…** points you to APT for this installation.

To stop checking this repository while keeping the editor installed, add `Enabled: no` to `/etc/apt/sources.list.d/eldiron-first-light.sources`. Purging the package also removes the repository configuration and its public key.

## Other Linux packages

If you installed First Light through another package manager, update it there. For in-app updates on distributions such as Arch Linux, use the [portable archive](#windows-and-portable-linux) in your home directory.

## macOS

For macOS 14 or later, download the universal disk image from [Downloads](/#downloads). Open it and drag **Eldiron First Light** to **Applications**. Eject the disk image and open the app from Applications.

The website edition uses Sparkle. You can opt in to automatic checks or choose **Eldiron First Light → Check for Updates…** (**⌘U**). Save your project before installing an update. The editor verifies the signed feed and disk image before installation.

If **Check for Updates…** is dimmed in Mac version 0.1.1, quit First Light and replace the app in Applications with the latest download. Version 0.1.2 fixes the menu and its keyboard shortcut.

## iPad

The iPad version is in development. It does not use the desktop updater.
