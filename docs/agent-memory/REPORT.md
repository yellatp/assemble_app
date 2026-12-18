# Phase 4 report — code index + agent navigation

## Final architecture

One deterministic generator + one validator, both zero-dependency Node `.mjs` under `assemble/tools/`,
writing a committed index under `docs/index/` (6 data files + `README.md`). The index is *derived*:
source code and `catalog.yaml` are authoritative; the index is a search aid, never a source of truth.

- `gen-code-index.mjs` → `docs/index/{files.jsonl, symbols.jsonl, missions.json, tests-map.json, commands.json, deps.json}`
- `check-code-index.mjs` → freshness (regenerate + byte-diff), cited-path existence, pack/mission
  coverage, mission-file completeness
- `package.json` `docs:index` / `docs:check`; wired into `.github/workflows/validate.yml`
- Root `AGENTS.md` routes agents to the index and states its operating rules

## Files created / modified this phase

Created: `assemble/tools/README.md` (rewritten), `assemble/app/src/README.md` (rewritten),
`assemble/tests/e2e/uia/README.md`, `assemble/scripts/README.md`, `docs/agent-memory/REPORT.md`.

Modified: root `AGENTS.md` (index routing + rules), `assemble/tools/gen-code-index.mjs`
(tests-map hardening), `docs/index/tests-map.json` (regenerated).

## How the index is generated and checked

- Generate: `npm run docs:index` (deterministic; sorted; no timestamps; `_header` records
  `{commit, generator, version, command}`).
- Check: `npm run docs:check` regenerates to a temp dir and diffs byte-for-byte, ignoring only
  `_header.commit` (the stamped hash can never equal the commit that contains the index).
- Every entry is `VERIFIED` (traced to a file) or `INFERRED` (heuristic — the whole `tests-map`).

## How state is tracked

- `docs/STATUS.md` — canonical current state (replaces HANDOVER/PROGRESS/NEXT_STEPS/transfer/ISSUES,
  now local pointer stubs).
- `docs/agent-memory/BLUEPRINT.md` — the audit + decisions (Phase 1).
- Router `AGENTS.md`/`CLAUDE.md` at three levels — tracked; nested files add only boundary specifics.
- History: git + ADRs; local records stay gitignored (`BUILD_LOG`, `DECISIONS`, `fixes/`).

## Operating rules (from AGENTS.md)

1. Source code and `catalog.yaml` win over prose docs and over the index.
2. Never hand-edit `docs/index/` — regenerate it.
3. `_header.commit` is informational; only `docs:check` proves freshness.
4. Symbols are regex-extracted; a missing symbol means "verify with `rg`", not "absent".
5. `crates/assemble-core/tests/fixtures/` is intentionally broken; do not fix.

## Simulation (fresh agent, only AGENTS.md + boundary docs + index)

7 tasks answered, then verified against source. First pass: **7/7 correct; 1 query-example bug fixed**.

| # | Task | Verdict | Evidence |
| --- | --- | --- | --- |
| 1 | MissionsScreen → Rust data flow | correct | `commands.json` (get_mission_queue/start_attempt), `mission-api.ts` invoke wrappers |
| 2 | scoring.rs purpose + tests | correct | `symbols.jsonl`, `tests-map.json` → 5 test files |
| 3 | one mission end to end | correct | `missions.json` → `campaign-proof/mission.yaml` + files |
| 4 | production vs starter-pack vs fixtures | correct | `missions.json` packs + fixtures exclusion rule |
| 5 | authoring → signed catalog | correct | `tools/README.md` + `assemble-packs/AGENTS.md` |
| 6 | tests to run for queue.rs | correct | `tests-map.json` → `cargo test --test queue` |
| 7 | new Tauri command + collateral | correct | `commands.rs` + `lib.rs` + `capabilities/default.json` |

**Failure found + fixed:** the AGENTS.md `rg` examples used `"key":"value"` (no space) against
pretty-printed `.json` files (`"key": "value"`), so three of four queries returned nothing. Corrected.

## tests-map hardening

Opened (imports/uses of) all 14 Rust integration tests + all 19 TS test files. Rewrote
`collectTestsMap` to add: Rust naming + longest-prefix import resolution (e.g.
`packs::install::install_bundled_packs` → `packs/install.rs`), TS relative-import + naming, an
explicit `smoke.test.ts → pack-cli/main.ts` edge, and a `no_derivable_test` list.

Edges: **17 → 38**. `no_derivable_test`: `skills.rs` (only untested top-level module).

## Remaining limitations

- Symbols are regex-extracted (single-line `pub`/`export`); multi-line signatures can be missed.
- `deps.json` uses basic TOML parsing (no workspace-inheritance resolution).
- `tests-map` edges are INFERRED (import/naming); import-based mapping attributes a module's
  sub-files to the parent module (e.g. `backup.rs` shows under `storage/mod.rs`, not `backup.rs`).
- Check #4 excludes `tests/fixtures/` by design; check #2 skips directory/glob/brace tokens.
- `no_derivable_test` covers top-level `assemble-core` modules only.

## Maintenance guide

| After changing | Run |
| --- | --- |
| any source / doc file | `npm run docs:index` then `npm run docs:check` |
| a Rust/TS test or source import | `docs:index` + `docs:check` (tests-map may shift) |
| a mission / pack | `npm run pack:validate ../assemble-packs` + `pack:verify` + `docs:index` |
| a role / sector / availability | `node tools/check-availability.mjs` + `docs:index` |
| a Tauri command | `docs:index` (commands.json) + `npm run typecheck` + `cargo test` |
| Markdown links | `node tools/check-links.mjs` |
| the generator itself | regenerate twice; `diff` must be empty; `docs:check` must pass |

## New infrastructure tree

```
docs/
  index/                    generated (committed); never hand-edit
    README.md  files.jsonl  symbols.jsonl  missions.json  tests-map.json  commands.json  deps.json
  STATUS.md                 canonical current state
  agent-memory/             BLUEPRINT.md (audit) + REPORT.md (this)
assemble/tools/
  gen-code-index.mjs  check-code-index.mjs  check-{links,tracked,availability,app-version,contrast}.mjs
  README.md  pack-cli/
assemble/{app/src,scripts,tests/e2e/uia}/README.md   boundary docs
```
