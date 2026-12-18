# AGENTS — Assemble workspace

Read this file before anything else. It routes you to the right doc and the right checks.

**Verify before you reference.** Before writing any path, symbol, command, or role/family/sector
count, open or list it (`read`, `ls`, `grep`, `git ls-files`, `cargo test --list`). If you cannot
verify, write `UNCONFIRMED` — never guess a path.

## Read this first (in order)

1. `docs/STATUS.md` — canonical current state (replaces the old `HANDOVER.md` / `PROGRESS.md` /
   `NEXT_STEPS.md` / `transfer.md` / `ISSUES.md`, which are now pointers to it).
2. `assemble/docs/SPEC.md` — product source of truth + hard rules.
3. `assemble/AGENTS.md` — app-boundary rules (Tauri IPC, folders, tests).
4. `assemble-packs/AGENTS.md` — pack-boundary rules (manifests, missions, signing).

## Repo map

- `assemble/` — Tauri 2 desktop app: `app/` (React 19 + TS + Vite shell, `src-tauri/` Rust),
  `crates/assemble-core/` (business rules), `packages/` (core-ui, runners, schemas),
  `tools/pack-cli/`, `starter-pack/`, `tests/e2e/`, `docs/`.
- `assemble-packs/` — versioned content packs (paths, specializations, sectors, bridges, missions).
  Lives in this same repo — there is no second repository.
- `docs/` — workspace docs: `docs/STATUS.md` (current state) and `docs/agent-memory/BLUEPRINT.md` (audit).

## Task → read first → verify with

| I need to… | Read first | Verify with |
| --- | --- | --- |
| Change the app shell / screens | `assemble/AGENTS.md` + `assemble/app/src/routes.tsx` | `npm test --workspace @assemble/app` |
| Author a mission / pack | `CONTRIBUTING.md` + `assemble/docs/MISSION_QUALITY.md` + `assemble/tools/mission-template/` | `npm run pack:validate ../assemble-packs` + `npm run pack:verify ../assemble-packs` |
| Change scoring | `assemble/crates/assemble-core/src/scoring.rs` + `SPEC.md` §Scoring | `cargo test --locked` |
| Change the sandbox | `assemble/packages/runners/src/` + `assemble/docs/SECURITY_MODEL.md` | `npm test --workspace @assemble/runners` |
| Change delivery/signing | `assemble/crates/assemble-core/src/packs/{catalog,verify,install}.rs` + `assemble/docs/SIGNING.md` + `assemble/docs/VERSIONING.md` | `cargo test --test pack_delivery` |
| Change roles/sectors/queue | `assemble/crates/assemble-core/src/{roles,queue}.rs` + `assemble/starter-pack/roles/` + `assemble-packs/paths.yaml` | `node tools/check-availability.mjs` |
| Change storage/migrations | `assemble/crates/assemble-core/src/storage/mod.rs` + `migrations/` | `cargo test --test recovery` |

## Verified commands (run from `assemble/`)

```powershell
npm run setup      # npm ci + cargo fetch --locked
npm run dev        # Vite + Tauri dev window
npm test           # all npm workspaces + cargo test
npm run build      # native bundles (community build needs no signing key)
npm run typecheck  # tsc --noEmit in every workspace
npm run lint       # eslint + prettier --check
npm run pack:validate ../assemble-packs
npm run pack:verify ../assemble-packs
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked
```

Pinned: Node 26.13.1 / npm 11.20.0 (`.nvmrc`, engines), Rust 1.100.0 (`rust-toolchain.toml`).
Rust must be on `PATH` (`%USERPROFILE%\.cargo\bin`).

## Hard rules

1. Privacy-conscious by design. No accounts, telemetry, or network calls beyond the SPEC.
2. API keys live only in the OS keychain — never in files, logs, backups, or the repo.
3. Learner code runs only in sandboxed Web Workers (Pyodide / SQLite WASM).
4. Packs are verified against the signed Ed25519 catalog before activation.
5. Business rules live in Rust + pack data; the UI only displays and collects input.
6. Migrations are append-only: add a new numbered migration, never edit an old one.

## Definition of done

Run the relevant checks and record real output before marking anything done. Anything not run is
written "not verified" with the reason. Commit only when the owner asks (Conventional Commits;
fix commits name the FIX ID). Update `docs/STATUS.md` when state changes.
