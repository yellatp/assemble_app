# STATUS — Assemble current state (canonical)

Last verified: 2026-12-17 · commit 0748119.

This is the single, tracked, current-state doc. It replaces the former local handover files
(`HANDOVER.md`, `PROGRESS.md`, `NEXT_STEPS.md`, `transfer.md`, `ISSUES.md`), which are now 3-line
pointers back here. History stays in git and the ADRs (`assemble/docs/adr/`); local build/fix
records remain in gitignored working files. `assemble/docs/SPEC.md` remains the product source of
truth; this file only records *where the work currently is*.

## Repo facts (verified 2026-12-17)

- Single git repository at the workspace root; remote `origin → https://github.com/yellatp/assemble_app.git`,
  branch `main`. Latest commit `8e274a6`. There is **no second repository**: content packs live in
  `assemble-packs/` inside this same repo.
- Pinned toolchain: Node `26.13.1` / npm `11.20.0` (`.nvmrc`, engines), Rust `1.100.0`
  (`rust-toolchain.toml`). Rust must be on `PATH`.
- 6 npm workspaces: `app`, `packages/core-ui`, `packages/runners`, `packages/schemas`,
  `tools/pack-cli`, `tests/e2e`. The `mentor` workspace was removed in Phase N4.
- Role catalog (`assemble/starter-pack/roles/catalog.yaml`) is authoritative: **16 families, 32 roles,
  3 available** (`ai.ml-engineer`, `analytics.data-analyst`, `data-science.data-scientist`), 33 sectors,
  6 domain groups. Delivery catalog `assemble-packs/paths.yaml` lists the same 3 roles `available`,
  the rest `coming_later`.

## Current content (2026-12-17)

- Offered roles (entry band): Data Analyst (5 missions), Data Scientist (5 missions), ML Engineer
  (7 missions) = **17 missions**.
- Also authored but not offered: `sde-backend` (3 missions) + the `banking-healthcare` bridge mission.
- Sector packs: `general`, `banking`, `healthcare`, `insurance`.
- Offline first run bundles the three role packs + the `general` sector (no catalog server needed).

## Verified baselines (dated)

- **2026-12-17 — data-loss resilience:** `cargo test --locked --test recovery` → 6 passed (backup/restore
  round-trip, migrations v1–5, interrupted-restore rollback, corrupt-pack quarantine, crash-mid-mission resume).
- **2026-12-17 — signing/updater:** community `npm run build` exit 0; `tauri:build:release` produces signed
  `.sig` for both Windows installers; runtime updater wired (About → "Check for updates"). Dev updater key at
  `~/.assemble/dev/tauri-updater.key` (never committed).
- **2026-12-16 — earlier baselines:** `cargo test --locked` 89 passed / 0 failed; `npm run typecheck` 0;
  `npm run lint` clean; `pack:validate` + `pack:verify` ok; `delivery_http` (ignored) 1 passed.

## Implemented (through 2026-12-17)

- Tauri 2 + React 19 + Rust desktop app; six-page learner shell; role onboarding + offline bundled packs.
- Seven-step mission flow (brief → investigate → decide → build → verify → defend → reflect).
- Sandboxed Pyodide/SQLite WASM runners (no network/host/Tauri access, time limit, output caps).
- Understanding-based scoring (thinking/judgment/practical + critical-test gate) + sub-skill progress.
- Signed pack delivery (Ed25519 + SHA-256) + offline bundle import + versioned catalog.
- Document-intelligence layer (`assemble-core::docs` + migration `0006_documents.sql`) with answer-file exclusion.
- BYOK AI mentor (OpenAI/Anthropic/Gemini/DeepSeek/GLM/Qwen/OpenRouter; keys in OS keychain; hints + rubric only).
- Passport/export, backup/restore, diagnostics, recovery banner, keyboard accessibility, signed updater.

## Open issue

- **ISS-004 (IN_PROGRESS):** system Node `22.20.0` / npm `10.9.3` do not match the pinned `26.13.1` / `11.20.0`.
  Project pins are correct; a system-wide switch needs owner approval. (Closed: ISS-001/002/003/005/006.)

## Next steps

1. Production GitHub Releases: owner adds `TAURI_SIGNING_PRIVATE_KEY` (+ password if set) to Actions secrets;
   `release.yml`/`publish.yml` fire in CI (draft release + `latest.json`).
2. Manual GUI QA: "Check for updates" button, keyboard-only mission completion, recovery banner.
3. Remaining good-first issues (`assemble/docs/GOOD_FIRST_ISSUES.md`): Python memory guard, sandbox-probe
   boundary tests, dead docs references.
4. Content authoring for the remaining roles; validate sector/role/level matrix.
5. Documentation Phase 2: execute `docs/agent-memory/BLUEPRINT.md` §8 change list.

## Not verified

- Live remote AI calls (no real API key exercised).
- Production GitHub Releases + macOS installers (CI-only; needs signing credentials).
- Manual GUI smoke tests of the About updater + keyboard mission flow.
