# Rayburst AppHub — Installer

AppHub installs third-party applications through a format-agnostic `Installer` trait (`src-tauri/src/services/apphub/installer/mod.rs`). The frontend is decoupled from the concrete format; `InstallerRegistry` selects the implementation by package format.

## Contract

- `inspect` — examine asset + downloaded file, produce an `InstallPlan` (no writes).
- `install` — execute the plan: staging → verify → atomic move → write manifest; on failure clean only staging, never delete user data.
- `uninstall` — delete by install manifest; preserve user data by default.
- `supported_formats` — package formats the implementation handles, for frontend capability detection.

## Data

`InstallPlan` carries install directory, source file, asset, platform, architecture, package format, version. `InstallResult` carries install dir, installed version, installed file manifest, and fresh-install flag. `UninstallResult` carries removed files/dirs and a `user_data_preserved` flag.

## Supported formats

| Platform | Portable | Native |
| --- | --- | --- |
| Windows | ZIP (extract + move) | MSI (`msiexec /qn`), EXE (user-visible) |
| macOS | ZIP | PKG (`installer -pkg -target /`) |
| Linux | AppImage (copy + exec bit) | DEB (`dpkg -i`), RPM (`rpm -i`) |

## Safety

All writes pass `path_safety` checks before execution: path traversal, absolute paths, symlink escape, and zip-bomb size budget are rejected. Staging lives in the OS temp dir and is cleaned after install/uninstall.
