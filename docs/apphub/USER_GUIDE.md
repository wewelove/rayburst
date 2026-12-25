# Rayburst AppHub — User guide

Rayburst AppHub helps you discover, download, install, update, and uninstall open-source applications from GitHub releases.

## Discover an app

Open AppHub → Discover. Search a GitHub repository, pick a release, and view its assets. Assets are matched to your platform (Windows/macOS/Linux), architecture (x64/ARM64), and package format (ZIP, AppImage, MSI, EXE, PKG, DEB, RPM).

## Install an app

On the app detail page, choose the matching asset and click Install. The file is downloaded, verified, staged, then moved into the app install directory. Portable apps (ZIP/AppImage) are extracted or copied and made runnable; native packages (MSI/PKG/DEB/RPM) use the system installer and may require your explicit approval.

## Check for updates

Open Library to see installed apps and their versions. Use Check updates to see whether a newer release exists, then Update to download and install it. The engine is stopped before a native update is applied.

## Uninstall an app

In Library, select Uninstall. AppHub removes only the files it installed (per the install manifest) and preserves your user data by default.

## Downloads

The Downloads view shows active and completed AppHub downloads with progress. Failed downloads can be retried.

## Notes

- GitHub access goes through the desktop app (not your browser), respecting your proxy and token settings.
- Install failure never deletes your existing data; only staging is cleaned.
