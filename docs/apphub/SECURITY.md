# Rayburst AppHub — Security

AppHub installs third-party artifacts, so every write is validated before execution.

## Path safety

`src-tauri/src/services/apphub/installer/path_safety.rs` rejects, before any write:
- path traversal (`..` segments),
- absolute paths,
- symlink escape out of the staging/install root,
- zip-bomb: uncompressed size budget per archive and per entry.

## Staging

Installs use an OS temp staging directory. On failure only staging is cleaned; existing user data is never deleted. Staging entries are canonicalized to confirm they stay within staging before being moved to the install directory.

## Uninstall data preservation

Uninstall deletes only files recorded in the install manifest, from the inside out, and preserves the user data directory by default (`user_data_preserved: true`). Non-AppHub-managed applications are not uninstalled by AppHub.

## GitHub access

The frontend is CSP-forbidden from calling `api.github.com`. All GitHub access goes through Rust `reqwest` + Tauri commands (`src-tauri/src/services/apphub/github.rs`), with ETag/304 caching, optional token, proxy support, and explicit 403/404/429 handling.

## Tests

`services::apphub::installer::path_safety::tests` covers absolute path rejection, parent traversal rejection, entry size budget, budget exceeded, symlink escape, and staging containment. `portable::tests` covers install/uninstall user-data preservation.
