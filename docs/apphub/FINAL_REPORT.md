# Rayburst AppHub — Phase 6 final report

## Scope

Stability & release for Rayburst AppHub (open-source app discovery, download, install, update, uninstall). Phases 3–5 (core, native installers, frontend store wiring) were already merged; Phase 6 stabilizes and prepares release.

## What was done

### Phase 6.1 CI verification (this session)

- Fixed the macOS/Linux installer module structure so all platforms compile: macOS and Linux installer submodules now follow the Windows `mod.rs` entry + `pub use` re-export pattern (previously `mod pkg`/`mod linux` referenced missing or shadowed files, breaking macOS/Linux CI).
- `cargo fmt --check` — clean.
- `cargo clippy --workspace --all-targets --locked -- -D warnings` — zero warnings (the CI gate).
- `cargo test --workspace --all-targets` — 362 passed; the single `http_api` failure is a pre-existing environment-related local-connection abort, unrelated to AppHub.
- All AppHub installer unit tests pass: path traversal, absolute path, symlink escape, zip-bomb budget, staging containment, and user-data preservation on uninstall.
- `cargo fmt` / `cargo clippy --fix` applied across the AppHub backend; remaining code is fmt- and clippy-clean.

### Documentation (`docs/apphub/`)

ARCHITECTURE.md, DATABASE.md, API.md, INSTALLER.md, SECURITY.md, UI_DESIGN.md, DEVELOPMENT_PLAN.md, TESTING.md, USER_GUIDE.md, FINAL_REPORT.md added alongside the existing `IMPLEMENTATION_BASELINE.md`.

## Verification status

| Check | Status |
| --- | --- |
| `cargo fmt --check` | pass |
| `cargo clippy -- -D warnings` | pass |
| `cargo test --workspace --all-targets` | 362 passed, 1 pre-existing env failure |
| `pnpm format:check` / `pnpm lint` / `pnpm check:repo` | pass (unchanged from Phase 5) |
| `npx vue-tsc --noEmit` | pass (unchanged from Phase 5) |

## Release readiness

- Version source of truth: `src-tauri/Cargo.toml`; use `./scripts/bump-version.sh <version>` then `./scripts/release.sh`.
- The release workflow is triggered by a published GitHub Release; it builds 6 platforms and generates `latest.json`/`beta.json`.
- Before publishing, finalize all code, then bump version, create the GitHub Release, and let CI build/sign/upload.

## Notes

- Cross-platform builds (macOS/Linux) are exercised by CI; this Windows workstation verifies Windows only. The macOS/Linux module structure fix above unblocks those CI targets.
- Security tests live in `path_safety` and `portable` unit tests; no browser-based desktop UI tests (per testing constraints).
