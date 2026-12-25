# Rayburst AppHub — Testing

## Strategy

Tests cover download ownership, data integrity, protocol boundaries, and confirmed regressions. Tests for fixed branding, simple forwarding, or facts already checked elsewhere are avoided.

## Backend (Rust)

- `cargo test --workspace --all-targets`
- `services::apphub::installer::path_safety::tests` — path traversal, absolute path, symlink escape, entry size budget, staging containment.
- `services::apphub::installer::portable::tests` — install/uninstall, user-data preservation.
- `services::apphub::asset_matcher::tests` — platform/architecture/format matching, cross-platform rejection, alias handling.
- `services::apphub::github::tests` — rate limit defaults, max search pages cap.
- Real SQLite behavior for schema, paging, persistence, receipts; no mocked SQL strings.

## Frontend (Vitest)

- `pnpm test`
- AppHub store, API, views; no browser-based desktop UI testing (`localhost:1420` lacks IPC/tray/sidecar).

## What is not tested

Packaging, native UI acceptance, and cross-store identities are acceptance-level and verified by the user, not unit tests.
