# Rayburst AppHub — Architecture

Rayburst AppHub is Rayburst's open-source application discovery, download, install, update, and uninstall subsystem. It reuses the backend's existing aria2 download engine, the SQLite database (`history.db`), and the Tauri command layer. The frontend never calls GitHub directly; all GitHub access goes through Rust `reqwest` + Tauri commands.

## Layers

| Layer | Responsibility | Key files |
| --- | --- | --- |
| Command layer | Tauri commands, frontend entry point | `src-tauri/src/commands/apphub.rs` |
| Service layer | GitHub client, asset matching, download records, installer dispatch | `src-tauri/src/services/apphub/` |
| Data layer | Single SQLite owner `history.db`, Schema 8 | `src-tauri/src/database/` |
| Frontend | Vue 3 + Pinia stores, 4 views | `src/views/apphub/`, `src/stores/apphub.ts` |

## Data flow

1. User searches GitHub repos in DiscoverView → `apphub_search_repositories` → Rust `GitHubClient` → repo list.
2. Open app detail → fetch Releases and assets → `asset_matcher` recommends an asset by platform/architecture/package format.
3. User clicks Install → `apphub_install` → `InstallerRegistry` selects the installer by package format → `inspect` produces an `InstallPlan` → `install` executes (staging → verify → atomic move → write manifest) → record `apphub_installed_apps`.
4. Uninstall → delete by install manifest, default preserves user data directory.

## Platform and package formats

| Platform | Portable format | Native installer |
| --- | --- | --- |
| Windows | ZIP | MSI, EXE (user-visible) |
| macOS | ZIP | PKG |
| Linux | AppImage | DEB, RPM |

## Constraints

- Frontend must not call `api.github.com` (CSP forbids it); GitHub API goes through Rust `reqwest` + Tauri commands.
- Install failure cleans only staging and never deletes existing user data; uninstall preserves user data by default.
- No second database: AppHub tables share `history.db` with existing tables.
