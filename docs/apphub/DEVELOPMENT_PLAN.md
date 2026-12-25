# Rayburst AppHub — Development plan

## Prerequisites

- Node.js + pnpm (version pinned in `package.json` `packageManager`)
- Rust toolchain

## Run dev

```bash
pnpm install
pnpm dev          # Vite dev server + Tauri
```

## Verify

```bash
pnpm format:check   # Prettier
pnpm lint           # ESLint
pnpm check:repo     # Locale parity + i18n keys
pnpm test           # Vitest
npx vue-tsc --noEmit # TypeScript

cargo fmt --check                       # Rust fmt
cargo clippy --workspace --all-targets --locked -- -D warnings  # Rust clippy (CI: -D warnings)
cargo test --workspace --all-targets    # Rust tests
```

## Version / release

- `src-tauri/Cargo.toml` is the version source of truth; bump with `./scripts/bump-version.sh <version>` (updates `package.json` too).
- Never edit version strings manually.
- Locale files are updated only via the Python batch script, never by hand.

## Locale rule

Never edit the 27 `messages.json` files manually; always use `scripts/update_apphub_locales.py` / `scripts/add_apphub_keys.py`, then run `pnpm check:repo`.
