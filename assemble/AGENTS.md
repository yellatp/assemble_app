# AGENTS — assemble/ (app repo boundary)

The root `AGENTS.md` is the router — read that first. This file only adds what is specific to the
app repository; it does not repeat the root guardrails or commands.

## Tauri IPC boundaries

- Commands live in `app/src-tauri/src/commands.rs` and are registered in `lib.rs`.
- The frontend calls commands only through `app/src/mission-api.ts` / `ai-api.ts` (`invoke`).
- Rust never reaches into React; React never writes storage directly. `AppState` owns
  `Storage`, `DeliveryState`, and `RoleCatalog`.
- Sensitive values (API keys) flow through the keychain command (`set_ai_api_key`), never normal state.

## Folder structure

- `app/src/` — React shell: `routes.tsx`, `App.tsx`, `screens/`, `components/`, `styles.css`, `tokens.css`.
- `app/src-tauri/src/` — Tauri commands + setup (`commands.rs`, `lib.rs`).
- `crates/assemble-core/src/` — business logic: `packs/` (catalog, load, install, verify), `storage/`,
  `scoring.rs`, `queue.rs`, `profile_targets.rs`, `roles.rs`, `docs.rs`, `ai.rs`, `skills.rs`.
- `packages/` — `schemas/` (contracts), `runners/` (Pyodide + SQLite WASM), `core-ui/`.
- `tools/pack-cli/` — `validate`, `verify`, `publish`, `sign`.

## Running tests

- Frontend: `npm test --workspace @assemble/app` (Vitest). Typecheck: `npm run typecheck`. Lint: `npm run lint`.
- Rust: `cargo test --locked`. Format: `cargo fmt --all -- --check`. Clippy: `cargo clippy --workspace --all-targets --locked`.
- Full: `npm test` (npm workspaces + cargo test).

Commit only when the owner asks; Conventional Commits.
