# Assemble

Assemble is one privacy-conscious desktop app that runs a learner's chosen career path. It is not a
coding-puzzle app, a quiz bank, or a course platform.

This repository holds the Tauri 2 application, its pack loader, learners' local data stores, the
build records and the documentation. Content packs live in `assemble-packs/`, a subdirectory of
this same repository (there is no second repo). See the repository root `README.md` for the product
overview and feature status, and `docs/STATUS.md` for the current state.

## Layout

- `app/` — the Tauri 2 + React 19 + TypeScript + Vite desktop app.
- `crates/assemble-core/` — the Rust core: packs, scoring, storage, skills, docs, roles, queue,
  passport, AI, diagnostics.
- `packages/` — shared npm workspaces: `core-ui`, `runners` (Pyodide/SQLite WASM), `schemas`.
- `tools/pack-cli/` — validate, verify, publish and sign content packs.
- `starter-pack/` — bundled starter mission and the role/skill catalog.
- `docs/` — the source of truth: SPEC, architecture, security, testing, authoring and ADRs.

## Current state

Three roles are offered at entry level — Data Analyst, Data Scientist, ML Engineer — each with
five missions (17 total). The app:

- Onboards a profile and target, and installs the three role packs plus the `general` sector
  offline from bundled resources (no catalog server needed on first run).
- Runs the seven-step mission flow (brief → investigate → decide → build → verify → defend →
  reflect) with synthetic datasets and planted flaws.
- Sandboxes learner Python/SQL in Pyodide and SQLite WASM Web Workers (no network, no host
  files, no Tauri commands, a time limit).
- Scores understanding, not ticked boxes: thinking (citations + root cause), judgment (decision),
  and practical (tests). Self-ticked checklists are self-review only.
- Shows per-sub-skill progress and a next-mission recommendation from the skill map and recorded
  attempts.
- Provides a bring-your-own-key AI mentor (hints + rubric feedback) with a preview of what is
  sent; answer files are excluded from the AI document index.
- Exports a Passport (code, reasoning, test results, hints and mentor use) and backup/diagnostics.

See the root `README.md` "Feature status" table for the working / partial / planned split, and
`docs/ROADMAP.md` for what is next.

## Commands

All run from `assemble/`:

```powershell
npm run setup          # npm ci + cargo fetch --locked
npm run dev            # Vite + Tauri dev window
npm test               # all npm workspaces + cargo test --locked
npm run typecheck      # tsc --noEmit in every workspace
npm run lint           # eslint + prettier --check
npm run pack:validate ../assemble-packs
npm run pack:verify ../assemble-packs
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked
```

Node `>=20 <27` (npm `>=10 <12`) and Rust `1.100` are supported; see `.nvmrc` and
`rust-toolchain.toml`.

## Documentation

- `docs/SPEC.md` — product and build specification.
- `docs/ARCHITECTURE.md` — system architecture.
- `docs/SECURITY_MODEL.md` + `docs/TESTING.md` — security model and test workflow.
- `docs/PACK_AUTHORING.md`, `docs/AUTHORING_GUIDE.md`, `docs/MISSION_QUALITY.md` — how to author
  missions and the quality standard.
- `docs/GOOD_FIRST_ISSUES.md` — small, self-contained tasks for new contributors.
- `docs/adr/` — architecture decision records.

## License

See `LICENSE` in this directory for the application source; content packs are CC BY-SA 4.0
(see `assemble-packs/LICENSE`).
