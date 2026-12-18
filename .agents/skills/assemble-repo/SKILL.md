---
name: assemble-repo
description: Work in the Assemble repository (Tauri/React + Rust core + versioned content packs). Use for any task that touches this repo's code, docs, missions, packs, checks, or the generated code index.
---

# Assemble repository skill

Use this skill for work in **this repository**. It is a router, not a reference: it points to the
tracked docs and the generated index; it never restates facts (facts live in one place).

## Progressive discovery (do this before editing)

1. **Task → subsystem.** Read root `AGENTS.md` (repo map + "Task → read first → verify with" table)
   to find the owning subsystem.
2. **Subsystem → boundary doc.** Read the boundary doc for that subsystem (`assemble/AGENTS.md`
   for the app, `assemble-packs/AGENTS.md` for content, `assemble/tools/README.md` for tooling,
   `assemble/app/src/README.md` for the frontend, the `assemble/packages/*` / `crates/*` READMEs).
3. **Boundary doc → index query.** Query `docs/index/` with `rg` using simple substrings (no
   embedded double quotes — they break in PowerShell 5.1):
   ```sh
   rg 'build_hint_messages' docs/index/symbols.jsonl        # find a symbol (file:line)
   rg 'scoring.rs' docs/index/tests-map.json                # tests for a module
   rg 'ai.ml-engineer' docs/index/missions.json             # missions by role
   rg 'start_attempt' docs/index/commands.json              # find a Tauri command
   ```
4. **Index → source.** Open the `path`/`file`/`source` the index gives you and read the real code.

**Verify before you reference.** Before writing any path, symbol, command, or role/family/sector
count, open or list it (`read`, `ls`, `rg`, `git ls-files`, `cargo test --list`). If you cannot
verify, write `UNCONFIRMED`. Source code and `catalog.yaml` always win over the index and prose.

## Playbooks

Each names the files to read and the checks to run; details live in those files.

- **Add a Tauri command** — read `assemble/AGENTS.md` (IPC boundaries); add the `#[tauri::command]`
  fn in `commands.rs`, register it in `lib.rs`, wrap it in `assemble/app/src/mission-api.ts` (or
  `ai-api.ts`).
  Then `docs:index` (picks up `commands.json`) + `npm run typecheck` + `cargo test`.
- **Add a mission** — read `CONTRIBUTING.md` + `docs/MISSION_QUALITY.md`; copy
  `assemble/tools/mission-template/`, author `mission.yaml` + files, then
  `pack:validate` + `pack:verify` + `docs:index` + `docs:check`.
- **Add a pack (new package/crate)** — add **one line** to `assemble/tools/code-index.config.json`
  (`subsystems[]`); the index auto-discovers it. Then `docs:index` + `docs:check`.
- **Change a shared interface** — find its consumers via `docs/index/symbols.jsonl` (the symbol)
  and `docs/index/tests-map.json` (its tests); run those tests plus `npm test`.
- **Finish a task** — run the checks named in `AGENTS.md` "Definition of done", update
  `docs/STATUS.md` (its `last verified` line), then `npm run docs:index` + `npm run docs:check`.

Never hand-edit `docs/index/`; regenerate it. `crates/assemble-core/tests/fixtures/` is
intentionally-broken test data — do not "fix" it.
