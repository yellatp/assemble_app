# BLUEPRINT — Assemble documentation & agent-navigation audit

**Phase 1 only: audit and blueprint. No existing file was modified.** This is the single new
file produced by Phase 1. It is written for the owner to review before any Phase 2 edits.

- Workspace root: `C:\Users\prudh\Desktop\GitHub_Manager\Assemble_App\Assemble_App` (single git
  repo, remote `https://github.com/yellatp/assemble_app.git`, branch `main`).
- Method: every path/symbol below was opened (`read`) or listed (`git ls-files`, `git check-ignore -v`,
  `ls`, `grep`). Anything not directly opened is marked **INFERRED**. Dates are weak evidence here:
  the repo history is ~2 days old (Dec 16–17) and was rewritten once to purge internal docs, so
  staleness is judged by **content vs. code**, not by `git log` date.

---

## 1. Existing docs inventory

### 1.1 Published vs. local-only (the split that shapes everything)

`assemble/.gitignore` (lines 47–68) explicitly keeps a set of "internal working docs" local and
unpublished. Exact rules (from `git check-ignore -v`):

| `.gitignore` line | Pattern | Effect |
| --- | --- | --- |
| 48–54 | `HANDOVER.md`, `NEXT_STEPS.md`, `PROGRESS.md`, `ISSUES.md`, `AUDIT.md`, `Summon.md`, `transfer.md` | root state/handover files local-only |
| 55–56 | `CLAUDE.md`, `AGENTS.md` | root agent entry files local-only |
| 57–59 | `assemble/AGENTS.md`, `assemble/CLAUDE.md`, `assemble-packs/AGENTS.md` | sub-repo agent entry files local-only |
| 60–68 | `assemble/docs/fixes/`, `BUILD_LOG.md`, `ACCEPTANCE.md`, `AUDIT.md`, `DECISIONS.md`, `DEVELOPMENT.md`, `MONITORING.md`, `RELEASE.md`, `TROUBLESHOOTING.md` | records + runbooks local-only |

Consequence: the "state/handover" files **and the agent entry files** (`AGENTS.md`, `CLAUDE.md`)
are **not in the public repo**. A fresh clone sees only the *published* docs (`README.md`,
`CONTRIBUTING.md`, `SECURITY.md`, `llms.txt`, `roles-sectors.md`, `assemble/**` minus the
gitignored set). That means an external agent or CI has no routing doc at all — see §1.4/§1.5.

### 1.2 Inventory

Legend: **current** = matches code; **stale** = contradicts current code; **dup** = overlaps
another doc; **contra** = contradicts another doc or itself. "Tracked" = `git ls-files` reports it;
"local" = `git check-ignore -v` matched a rule. Last-mod is git `%ad --date=short` or
`untracked`/`gitignored`.

| Path | Purpose | Audience | Tracked | Last-mod | Status |
| --- | --- | --- | --- | --- | --- |
| `README.md` (root) | Product overview, feature status, download, repo layout | Public/learners | yes | 2026-12-17 | current (feature table is the most accurate single status source) |
| `CONTRIBUTING.md` (root) | How to add a role / author a mission | Contributors | yes | 2026-12-17 | current; documents `solution/service.py` (flat) |
| `SECURITY.md` (root) | Reporting + security summary | Public | yes | 2026-12-17 | current |
| `llms.txt` | LLM docs index (13 links) | Agents/LLMs | yes | 2026-12-17 | current |
| `roles-sectors.md` | Role × sector cardinality matrix | Content authors | yes | 2026-12-16 | **stale/contra** — see C3 |
| `AGENTS.md` (root) | Workspace guardrails, commands, DoD | Local agents | **no** (`.gitignore:56`) | gitignored | current; correctly routes to HANDOVER/PROGRESS/ISSUES |
| `CLAUDE.md` (root) | one-liner `@assemble/AGENTS.md` | Agents | **no** (`.gitignore:55`) | gitignored | current |
| `HANDOVER.md` | Cross-IDE entry point + full state | Local agents | **no** (`.gitignore:48`) | gitignored | **stale in spots** ("14 path families, 25 roles") |
| `PROGRESS.md` | Session progress + completed milestones | Local agents | **no** (`.gitignore:50`) | gitignored | current-ish; overlaps HANDOVER/NEXT_STEPS |
| `NEXT_STEPS.md` | Resume point | Local agents | **no** (`.gitignore:49`) | gitignored | **stale** (resume point is 2026-12-16; N13/N14 + later happened after) |
| `ISSUES.md` | Workspace issue tracker (ISS-*) | Local agents | **no** (`.gitignore:51`) | gitignored | current (ISS-004 open) |
| `AUDIT.md` (root) | Quality review checklist | Local agents | **no** (`.gitignore:52`) | gitignored | current (a checklist, not the code map) |
| `Summon.md` | ML-integration pilot prompt | Agents | **no** (`.gitignore:53`) | gitignored | **stale** (describes G1-M00 pilot as next step; it's done) |
| `transfer.md` | ML→Assemble transfer runbook | Agents | **no** (`.gitignore:54`) | gitignored | **stale** (see table) |
| `assemble/README.md` | App repo overview, current state, commands | Public | yes | 2026-12-17 | mostly current; one stale "sibling repository" phrase |
| `assemble/AGENTS.md` | Tauri IPC boundaries, folders, tests | Local agents | **no** (`.gitignore:57`) | gitignored | current |
| `assemble/CLAUDE.md` | one-liner `@AGENTS.md` | Agents | **no** (`.gitignore:58`) | gitignored | current |
| `assemble/CHANGELOG.md` | Phase/N changelog | Public | yes | 2026-12-17 | current |
| `assemble/docs/SPEC.md` | **Source of truth** | All | yes | 2026-12-17 | current in hard rules; **stale** in career catalog, repo layout, MVP, scoring weights, SQLite table list |
| `assemble/docs/ARCHITECTURE.md` | Phase-by-phase build + module map | Public | yes | 2026-12-17 | **stale** (Phase 0 "two repos"; module table stops at N3; updater config) |
| `assemble/docs/ROADMAP.md` | Working/partial/planned | Public | yes | 2026-12-17 | current |
| `assemble/docs/CURRICULUM.md` | Curriculum + simulation redesign | Public | yes | 2026-12-17 | **contra** (Phase 2.1 "16 active roles" vs catalog) |
| `assemble/docs/MISSION_QUALITY.md` | Quality standard | Public | yes | 2026-12-17 | current |
| `assemble/docs/PACK_AUTHORING.md` | Pack/mission authoring | Public | yes | 2026-12-17 | current in Data-missions/Role/Skill sections; **stale** "MVP types" table + "Nothing is verified yet" |
| `assemble/docs/AUTHORING_GUIDE.md` | 15-min data-mission walkthrough | Public | yes | 2026-12-17 | current; documents `solution/service.py` |
| `assemble/docs/TESTING.md` | Test layout + CI | Public | yes | 2026-12-17 | current |
| `assemble/docs/SECURITY_MODEL.md` | Security model | Public | yes | 2026-12-17 | current |
| `assemble/docs/SIGNING.md` | Signing/build split | Public | yes | 2026-12-17 | current |
| `assemble/docs/VERSIONING.md` | Versioning | Public | yes | 2026-12-17 | current |
| `assemble/docs/SETUP.md` | Toolchain setup | Public | yes | 2026-12-17 | current |
| `assemble/docs/DOCUMENT_LAYER.md` | Document-intelligence design | Public | yes | 2026-12-16 | **contra** (migration 0005 vs 0006) |
| `assemble/docs/GOOD_FIRST_ISSUES.md` | 3 open good-first issues | Public | yes | 2026-12-17 | current |
| `assemble/docs/DECISIONS.md` | Decision log | Local | **no** (`.gitignore:64`) | gitignored | current |
| `assemble/docs/AUDIT.md` | N0 real-code map + stale-doc list | Local | **no** (`.gitignore:63`) | gitignored | current as history; line numbers frozen at N0 |
| `assemble/docs/BUILD_LOG.md` | Build/fix records | Local | **no** (`.gitignore:61`) | gitignored | current |
| `assemble/docs/ACCEPTANCE.md` | Acceptance records | Local | **no** (`.gitignore:62`) | gitignored | current |
| `assemble/docs/DEVELOPMENT.md` | Dev narrative | Local | **no** (`.gitignore:65`) | gitignored | referenced by tracked `DOCUMENT_LAYER.md` → broken ref for fresh clones |
| `assemble/docs/MONITORING.md` | Stub | Local | **no** (`.gitignore:66`) | gitignored | 570-byte stub |
| `assemble/docs/RELEASE.md` | Release runbook | Local | **no** (`.gitignore:67`) | gitignored | referenced by tracked `SIGNING.md` → broken ref for fresh clones |
| `assemble/docs/TROUBLESHOOTING.md` | Stub | Local | **no** (`.gitignore:68`) | gitignored | 969-byte stub |
| `assemble/docs/adr/0001..0007` | Decision records | Public | yes | 2026-12-16/17 | current; 0007 is spec-only (runtime staged) |
| `assemble-packs/AGENTS.md` | Pack rules (delegates to assemble/AGENTS.md) | Local agents | **no** (`.gitignore:59`) | gitignored | current |
| `assemble-packs/README.md` | Content-pack overview | Public | yes | 2026-12-16 | **stale** ("sibling repo", "no remote", Phase 5/6/7/9 only) |
| `assemble-packs/CHANGELOG.md` | Content changelog | Public | yes | 2026-12-16 | **stale** ("Not built yet"; stops at Phase 7; missing 3 role packs) |
| `assemble-packs/specializations/README.md` | "other specializations are later phases" | Public | yes | 2026-12-16 | **stale** |
| `assemble-packs/specializations/{data-analyst,data-scientist,ml-engineer,sde-backend}/README.md` | Per-role mission lists | Public | yes | 2026-12-17 | current (the three role READMEs; sde-backend is a 1-liner) |

### 1.3 Contradiction table

| # | Claim | Where | Reality (verified source) | Type |
| --- | --- | --- | --- | --- |
| C1 | "one workspace containing two independent Git repositories" / "content packs live in the sibling `assemble-packs/` repository" | `assemble/docs/ARCHITECTURE.md` (Phase 0), `assemble/README.md` (Layout), `assemble-packs/README.md` | Single repo at root; remote `github.com/yellatp/assemble_app`, `main` (`git remote -v`, `HANDOVER.md`, root `README.md`) | stale |
| C2 | "No remote has been created and nothing has been pushed" | `assemble-packs/README.md`, `assemble-packs/CHANGELOG.md` | Pushed to `origin/main` (13+ commits, latest `7339d37`→`8e274a6`) | stale |
| C3 | Role/family counts: "16 families, 31 roles"; "15 active roles (+1 unconfirmed 16th)" | `roles-sectors.md` | `assemble/starter-pack/roles/catalog.yaml` = 16 families, **32** specializations, **3** `available: true` (`ai.ml-engineer`, `analytics.data-analyst`, `data-science.data-scientist`) | contra |
| C4 | "Sixteen active roles (applied)" | `assemble/docs/CURRICULUM.md` Phase 2.1 | catalog.yaml has 3 available; `paths.yaml` lists 3 available, rest `coming_later` | contra |
| C5 | "16 families, 32 roles (3 available)" | `assemble/docs/CURRICULUM.md` Phase 1 table | matches catalog.yaml | current (agrees) |
| C6 | "14 path families, 25 roles" | `HANDOVER.md` | 16 families / 32 roles | stale |
| C7 | Career catalog: "eight planned career domains with 50 specializations", ids `fde`, `netsre`, `devops` | `assemble/docs/SPEC.md` §Career path catalog | catalog.yaml families = `sde, ai, analytics, data-science, data-engineering, cloud-devops, cyber, qa, design, product, blockchain, mobile, embedded, solutions, sales, gtm` | stale |
| C8 | "MVP is SDE Backend + Banking + Healthcare" | `assemble/docs/SPEC.md` §MVP, `transfer.md`, `Summon.md` | MVP = Data Analyst + Data Scientist + ML Engineer (entry), 17 missions, `general` sector (root `README.md`, `assemble/README.md`) | stale |
| C9 | "7 npm workspaces (… `mentor` …)" | `transfer.md` §3 | 6 workspaces: `app, core-ui, runners, schemas, pack-cli, e2e` (`assemble/docs/TESTING.md`); `mentor` removed Phase N4 | stale |
| C10 | Document migration "`0005_documents.sql`" | `assemble/docs/DOCUMENT_LAYER.md` §2 | migrations are `0005_attempt_n4.sql` + `0006_documents.sql`; §1/D1 correctly say 0006 | contra (self) |
| C11 | Scoring weights `judgment: {decision:70, defense_checklist:15, report_checklist:15}` | `assemble/docs/SPEC.md` §Mission template | `scoring.rs::judgment_score` is decision-only; real `mission.yaml` uses `judgment: {decision: 100}` | stale |
| C12 | SQLite tables list `selection`, `catalog_state`, `competency_state` (no `target`/`app_setting`/`documents`) | `assemble/docs/SPEC.md` §SQLite tables | migrations `0003_path_selection.sql` (selection→target), `0004_profile_targets.sql` (target, app_setting), `0006_documents.sql` | stale |
| C13 | "`tauri.conf.json` commits the development public key … and enables updater artifacts" | `assemble/docs/ARCHITECTURE.md` Phase 9 | base `tauri.conf.json` sets `createUpdaterArtifacts: false`; `tauri.release.conf.json` flips it; `docs/SIGNING.md` documents this split | stale |
| C14 | "MVP types … `foundation.software`, `domain.sde`, `sde.backend`, `general/banking/healthcare` … Nothing is verified yet." | `assemble/docs/PACK_AUTHORING.md` §MVP types + closing line | active packs are `ai.ml-engineer`, `analytics.data-analyst`, `data-science.data-scientist` + `general` + `insurance` sector; validate/verify are CI-enforced | stale |
| C15 | "specializations … other specializations are later phases" / "Not built yet: … remaining two SDE Backend missions" | `assemble-packs/specializations/README.md`, `assemble-packs/CHANGELOG.md` | data-analyst (5), data-scientist (5), ml-engineer (7) missions authored; SDE missions `close-unauthorized-access`/`fix-slow-search` done | stale |
| C16 | Solution layout: `solution/src/service.py` (nested) vs `solution/service.py` (flat) | sde-backend + bridge + starter-pack tutorial + fixtures (nested) vs data-analyst/data-scientist/ml-engineer + `mission-template` + `CONTRIBUTING.md` + `AUTHORING_GUIDE.md` (flat) | see §4.4 — **tolerated, not enforced, not a bug**; both are accepted per Decisions §6 | doc drift |
| C17 | "assemble-packs/ CONTENT REPOSITORY" (separate repo) in repo layout tree | `assemble/docs/SPEC.md` §Repository layout | single repo | stale (same as C1) |

**Bottom line:** the published docs that are stale (C1, C2, C7, C8, C11, C12, C13, C14, C15, C17)
cluster around one root cause — the transition from "two repos + SDE Backend MVP + Phase-0..9 plan"
to "one repo + three-role MVP + N-phases" was applied to `README.md`/`CHANGELOG.md`/`SPEC.md`
hard rules but **not** to the phase-narrative sections of `SPEC.md`, `ARCHITECTURE.md`, and the
`assemble-packs/` docs. The role-count contradiction (C3/C4/C6) is a second root cause: three docs
each carry a different active-role count, and only `catalog.yaml` is authoritative.

### 1.4 Local-only intent: private note vs. accident

For each gitignored doc, classified by whether local-only is the right place for its *function*.

| Doc (gitignored) | Classification | Reason |
| --- | --- | --- |
| `AGENTS.md` / `CLAUDE.md` (root) | **Accident** (functionally) | These are the agent router/guardrails. A fresh clone + CI never see them; the public repo has no routing doc. Deliberately in the ignore list, but wrong for their purpose. |
| `assemble/AGENTS.md` / `assemble/CLAUDE.md` | **Accident** (functionally) | The binding project rules (IPC boundaries, folders, tests). Same routing gap. |
| `assemble-packs/AGENTS.md` | **Accident** (functionally) | Pack authoring conventions; a contributor authoring packs never sees them. |
| `HANDOVER.md`, `PROGRESS.md`, `NEXT_STEPS.md`, `ISSUES.md` | **Meant to be local** | Private session state + owner-specific absolute paths (`C:\Users\prudh\...`) + decisions. Correctly local. |
| `AUDIT.md` (root) | **Meant to be local** | Review checklist (not the code map). |
| `Summon.md`, `transfer.md` | **Meant to be local** | Owner's ML-transfer prompts containing absolute cross-machine paths; also now stale (C8/C9). |
| `assemble/docs/DECISIONS.md` | **Meant to be local** | Owner decision log (private decisions). |
| `assemble/docs/AUDIT.md` | **Meant to be local** | N0 code map with frozen line numbers + owner-only direction. |
| `assemble/docs/BUILD_LOG.md`, `ACCEPTANCE.md` | **Meant to be local** | Build/acceptance records. |
| `assemble/docs/DEVELOPMENT.md`, `RELEASE.md` | **Meant-local but broken-ref** | Tracked `DOCUMENT_LAYER.md` says "Full narrative: `docs/DEVELOPMENT.md`" and tracked `SIGNING.md` says "the local runbook `docs/RELEASE.md`"; a fresh clone gets a dead reference. Either track them or fix the tracked cross-references. |
| `assemble/docs/MONITORING.md`, `TROUBLESHOOTING.md` | **Meant to be local** | Stubs (570 B / 969 B); no public value. |

### 1.5 Where agent-critical docs must live so a fresh clone and CI see them

Rule of thumb: **routing, current-state, and conventions must be tracked; private state and
records may stay local.** Concretely:

| Category | Files | Must be tracked? | Proposed disposition |
| --- | --- | --- | --- |
| Router (agent entry) | `AGENTS.md`, `CLAUDE.md` (root, `assemble/`, `assemble-packs/`) | **yes** | Track a sanitized version (strip owner absolute paths / ISS-* links). The `CLAUDE.md` one-liners (`@AGENTS.md`) must stay so editor agents route. |
| Current-state | root `README.md` "Feature status" | **yes** | Already tracked — make it the single published current-state source. |
| Current-state (private) | `HANDOVER.md`, `PROGRESS.md`, `NEXT_STEPS.md`, `ISSUES.md` | no | Stay local; consolidate (§8) but do not publish. |
| Conventions | `CONTRIBUTING.md`, `MISSION_QUALITY.md`, `PACK_AUTHORING.md`, `AUTHORING_GUIDE.md` | **yes** | Already tracked. |
| Records | `BUILD_LOG.md`, `ACCEPTANCE.md`, `DECISIONS.md`, `AUDIT.md`, `Summon.md`, `transfer.md` | no | Stay local. |
| Referenced-by-tracked | `DEVELOPMENT.md`, `RELEASE.md` | **either track or delink** | Fix the tracked cross-references (lowest risk: change the prose to point at a tracked doc). |

**No ignore rules are changed in Phase 1** (per instruction). The tracking changes above are a
proposal recorded here and gated behind the owner in §10 (Q2).

---

## 2. Search noise (what an agent should exclude)

Tracked file census (excluding `node_modules`/`target`/`dist`): 205 `.md`, 96 `.py`, 90 `.yaml`,
51 `.png`, 43 `.ts`, 39 `.rs`, 30 `.tsx`, 23 `.json`, 23 `.csv`, 19 `.sql`, 16 `.log`, 10 `.yml`
— total ~3.2 MB.

Already ignored (correctly) by `.gitignore`: `node_modules/`, `target/`, `dist/`, `.out/`,
`.vite/`, `app/src-tauri/gen/`, `.test-release/` (signed delivery artifacts), `*.db*`/`*.sqlite*`,
secrets (`*.pem`, `*.key`, …), `*.log` (with authored-evidence exceptions), and the local working
docs listed in §1.1.

Noise that is **not** tracked but exists on disk and should be excluded from agent context:

- `assemble/dev-run.log` — local dev log (gitignored by `*.log`; not in the evidence exception list).
- `structure.txt`, `structure_mini.txt` — untracked scratch trees I generated this session.
- `.pi/` — the agent harness's own directory.
- `logo.png` (root, tracked, referenced by README) — binary, not searchable.

Tracked `.log` files are all **authored mission evidence / test fixtures** (16 files under
`assemble-packs/**/logs/`, `assemble/starter-pack/missions/**/logs/`,
`assemble/crates/assemble-core/tests/fixtures/**/logs/`), so the `*.log` ignore + three exception
rules are already correct. No stray `.zip`/`.sig` is tracked (verified empty).

**Proposed ignore strategy (Phase 2):** (1) keep `.gitignore` as the single source for build
artifacts; (2) add the generated doc index (§8) to the same repo-layout convention so the index
lists only *tracked* docs; (3) add `structure*.txt` and any `dev-run.log` to `.gitignore` (or just
delete the scratch trees). No new tool is needed — `git ls-files` already distinguishes
tracked/ignored/untracked, and `check-tracked.mjs` already fails on untracked references.

---

## 3. Subsystem map (verified against source)

### 3.1 `assemble/app/` — React 19 + TS + Vite shell

- Files: `App.tsx`, `routes.tsx`, `main.tsx`, `config.ts`, `theme.ts`, `styles.css`, `tokens.css`,
  `screens/` (10 files incl. `LearnerScreens.tsx`, `LearnerSetupScreens.tsx`, `MissionsScreen.tsx`,
  `MissionResultScreen.tsx`, `PassportScreen.tsx`, `ProgressScreen.tsx`, `AiSettings.tsx`,
  `DiagnosticsChecks.tsx`, `DocsScreen.tsx`), `components/` (LogoMark, Mascot, ChatbotMark,
  QuoteFooter, ReadinessPanel, captions, mascots).
- API wrappers (the only way the webview calls Rust): `mission-api.ts`, `ai-api.ts`,
  `document-api.ts`, `update-api.ts` (`checkForAppUpdate()`), `logging.ts`, `readiness.ts`.
- There is **no URL router**: `routes.tsx` uses `activeRouteId` state (**INFERRED** — confirmed by
  `assemble/docs/AUDIT.md` N0 "There is no URL router; route state is `activeRouteId`").
- Consumers: Tauri commands via `invoke`. Tests: `app/tests/*` (routes, learner-setup,
  mission-result, readiness, home).

### 3.2 `assemble/app/src-tauri/` — Rust shell + command surface

- `main.rs`, `lib.rs` (`AppState` owns `Storage`, `DeliveryState`, `RoleCatalog`; registers ~50
  commands), `commands.rs` (the command implementations).
- Command surface (verified names in `commands.rs`): `get_app_config`, `get_passport`,
  `export_passport_html`, `export_backup`, `restore_backup`, `get_profile`, `save_profile`,
  `get_role_catalog`, `get_skill_progress`, `list_targets`, `reset_profile`, `add_target`,
  `update_target`, `archive_target`, `reorder_targets`, `set_active_target`, `export_diagnostics`,
  `document_index_status`, `reindex_documents`, `reindex_installed_documents`, `get_document_map`,
  `get_document_section`, `get_document_diagram`, `ask_ai_hint`, `preview_ai_hint`, `assess_text`,
  `save_ai_config`, `get_ai_config`, `set_ai_api_key`, `get_startup_recovery`, `fetch_catalog`,
  `get_setup_options`, `set_path_selection`, `install_selected_path`, `install_target`,
  `install_bundled`, `get_diagnostic`, `answer_diagnostic`, `get_mission_queue`, `install_path`,
  `update_pack`, `remove_pack`, `import_bundle`, `list_packs`, `run_delivery_proof`,
  `list_missions`, `get_mission`, `load_local_packs`, `get_starter_mission`, `run_starter_proof`,
  `start_attempt`, `resume_attempt`, `get_attempt_progress`, `request_evidence`, `request_hint`,
  `save_draft`, `record_check_results`, `submit_step`, (+ more after line 1391).
- Tests: `crates/assemble-core/tests/*` (the Tauri app has no separate unit-test dir; business
  logic is in assemble-core).

### 3.3 `assemble/crates/assemble-core/` — Rust business rules (the authority)

| Module | Responsibility | Key public symbols (verified) |
| --- | --- | --- |
| `config.rs` | `app.config.yaml` parsing | `AppConfig`, `FixedInstall`, `parse`, `load` |
| `roles.rs` | role/sector/domain catalog | `RoleCatalog`, `RoleSpecialization`, `load`, `load_role_catalog`, `load_from_starter_pack`, `view`, `specialization`, `sector`, `domain_for` |
| `queue.rs` | setup options, selection validation, diagnostic, queue plan | `build_setup`, `validate_selection`, `selection_pack_ids`, `selection_download_size`, `load_diagnostic`, `validate_diagnostic_answer`, `plan_queue`, `merge_attempts` |
| `scoring.rs` | deterministic scoring | `thinking_score`, `decision_points`, `judgment_score`, `practical_score`, `critical_tests_passed`, `mission_scores` |
| `skills.rs` | sub-skill maps + progress | `SubSkill`, `SkillMap`, `SkillStatus`, `load_skill_maps`, `compute_progress` |
| `profile_targets.rs` | profile/target validation | `normalize_profile`, `validate_target`, `validate_iso_date` |
| `passport.rs` | evidence report | (HTML report from attempts/submissions/scores) |
| `diagnostics.rs` | redacted export | `DiagnosticsExport`, `export_json` |
| `ai.rs` | remote AI, hint context, rubric | `AiProvider`, `AiConfig`, `HintContext`, `AiTransport`, `HttpAiTransport`, `build_hint_messages`, `preview_hint_messages`, `compose_system_prompt`, `assess_rubric`, `request_hint`, `RubricAssessment` |
| `docs.rs` | document index/map/diagram | `parse_markdown`, `extract_section`, `render_ascii_diagram`, `DocumentIndex` (`reindex_roots`, `get_document_map`, `get_document_section`, `diagram_from_sections`, `document_index_status`) |
| `error.rs` | error enum | `Error` |
| `packs/mod.rs` | module wiring | (re-exports) |
| `packs/load.rs` | pack + mission model | `PackType`, `PackManifest`, `MissionDocument`, `MissionBundle`, `MissionKey`, `RuntimeKind`, `SimulationType`, `ExperienceBand`, `SectorScenario`, `LevelAdjustment`, `load_starter_pack`, `load_content_packs`, `quarantine_corrupt_packs`, `load_all_pack_manifests`, `read_pack_manifest` |
| `packs/catalog.rs` | signed catalog model | `Catalog`, `SignedCatalog`, `CatalogPack`, `CatalogPathFamily`, `parse`, `find`, `new`, `from_dir` |
| `packs/verify.rs` | signature/hash/unpack safety | `verify_signature`, `verify_checksum`, `verify_pack_bytes`, `verify_app_version`, `safe_unpack`, `compare_versions` |
| `packs/install.rs` | delivery + atomic install | `Transport`, `HttpTransport`, `FileTransport`, `fetch_signed_catalog`, `install_path`, `update_pack`, `import_bundle`, `install_bundled_packs`, `install_signed`, `remove_pack`, `resolve_selection`, `download_size`, `DiskSpaceProbe` |
| `packs/registry.rs` | in-memory mission registry | `MissionRegistry`, `MissionOrigin`, `insert_bundled`, `replace_local`, `replace_installed`, `get`, `summaries` |
| `packs/view.rs` | sanitized mission view + reveal gating | `MissionView`, `MissionSummary`, `mission_view`, `mission_summary`, `evidence_request_view`, `hints_levels`, `reveal_for_step` |
| `storage/mod.rs` | SQLite store (only writer of learner data) | `Storage`, `InstalledPack`, `Attempt`, `PathSelectionRecord`, `ScoreRecord`, `open`, `catalog_version`, `set_installed_packs`, `ensure_profile`, `get_profile`, `save_profile`, `get_mission_queue`, `start_attempt`, `submit_step`, `record_check_results`, … |
| `storage/backup.rs` | backup/restore envelope | (schema-versioned JSON + base64 SQLite) |

Migrations (append-only): `0001_init.sql`, `0002_pack_delivery.sql`, `0003_path_selection.sql`,
`0004_profile_targets.sql`, `0005_attempt_n4.sql`, `0006_documents.sql`.

Tests: `crates/assemble-core/tests/{ai,config,content_packs,delivery_http,docs,pack_delivery,
phase8,phase_n4,profile_targets,queue,recovery,rubric_samples,security_boundaries,starter_pack}.rs`.

### 3.4 `assemble/packages/`

| Package | Responsibility | Public interface | Tests |
| --- | --- | --- | --- |
| `core-ui` | screens + Monaco editor | `screens/{Setup,Downloads,Diagnostic,MissionBoard,Workspace,Passport,ScreenFrame}.tsx`, `components/MonacoCodeEditor.tsx`, `index.ts` | `packages/core-ui/tests/{screens,a11y}.test.tsx` |
| `runners` | sandboxed Pyodide/SQLite execution | `index.ts` (`buildPythonProjectSource`, `parsePythonProjectResult`, run APIs), `isolation-check.ts` (`blockWorkerNetwork`, `sandboxSetup`), `python-project.ts`, `workers/{python,sqlite,isolation}.worker.ts` | `packages/runners/tests/{isolation,python-project}.test.ts` |
| `schemas` | shared contracts | `json/{app-config,catalog,diagnostic,mission,pack}.schema.json`, `src/index.ts` (TS types) | `packages/schemas/tests/schemas.test.ts` |

**Discrepancy flagged (not verified end-to-end):** `assemble/docs/ARCHITECTURE.md` module table
still lists `core-ui` as owning "Setup, Downloads, Diagnostic, Mission Board, Workspace and
Passport" and implies those are the active screens, but the active learner shell lives in
`app/src/screens/` (Learner/Missions/Progress/Passport/etc.). `PROGRESS.md` already warns "code
presence alone does not prove they are wired into the active learner route." This is a doc-vs-code
correctness risk for any agent editing the UI.

### 3.5 `assemble/tools/`

| Path | Responsibility |
| --- | --- |
| `pack-cli/` | `main.ts` (subcommands `validate`, `verify`, `publish`, `sign`), `validate.ts` (schema/structural), `verify.ts` (starter-fails/solution-passes via Pyodide), `publish.ts` + `catalog.ts` (catalog build, solution stripping, Ed25519), `sign.ts`, `schema.ts`, `diagnostics.ts`, `fs-utils.ts` |
| `check-links.mjs` | Markdown relative links resolve |
| `check-tracked.mjs` | mission/pack refs are git-tracked |
| `check-availability.mjs` | `catalog.yaml` ↔ `paths.yaml` agree on available roles |
| `check-app-version.mjs` | app version agreement |
| `check-contrast.mjs` | WCAG AA contrast |
| `setup-signing.mjs` / `tauri-release.mjs` | fork/self-publish signing + release build wrapper |

### 3.6 `assemble/scripts/`, `assemble/tests/e2e/`, `assemble/starter-pack/`

- `scripts/`: `check-tools.ps1`/`.sh` (prereq checks). **INFERRED** (not opened).
- `tests/e2e/`: `smoke.test.ts` (spawns real `pack-cli validate`/`verify`), `uia/n3-onboarding-proof.ps1` (live GUI proof).
- `starter-pack/`: `roles/{catalog,sectors,domain-groups,skill-maps,*.yaml}` + `missions/tutorial/`
  — bundled Tauri resource; installed offline on first run.

---

## 4. Mission architecture (from source)

### 4.1 The three content sources and how they differ

| Tree | Role | Evidence |
| --- | --- | --- |
| `assemble-packs/` | **Published** versioned content packs (authored, verified, signed, delivered) | `specializations/{data-analyst,data-scientist,ml-engineer,sde-backend}`, `sectors/{general,banking,healthcare,insurance}`, `foundations/software`, `domains/sde`, `bridges/banking-healthcare`, `paths.yaml` |
| `assemble/starter-pack/` | **Bundled** offline content (role catalog + one tutorial mission) as a Tauri resource | `roles/*.yaml`, `missions/tutorial/`; loaded by `load_starter_pack` + `install_bundled_packs` |
| `assemble/tools/mission-template/` | **Authoring scaffold** (not shipped) — the copy-from template for a new data mission | `brief.md`, `hints.md`, `reference.md`, `src/`, `solution/`, `tests/`, `data/generate.mjs` |
| `assemble/crates/assemble-core/tests/fixtures/{content,unresolved,unsafe}/` | **Test fixtures** for load/verify behavior (content = valid, unresolved = missing refs, unsafe = bad paths) | `fixtures/content/{bridge,specialization}/missions/*` |

### 4.2 Pack types

`packs/load.rs::PackType` and the manifests: `foundation`, `domain`, `specialization`, `sector`,
`bridge`, `starter`. `paths.yaml` (`catalog_version` + `path_families[]`) is the **delivery
catalog**; `starter-pack/roles/catalog.yaml` + `roles/*.yaml` is the **bundled role picker**;
`check-availability.mjs` enforces they agree.

### 4.3 Lifecycle (implementing file per step)

1. **Authoring** — `mission.yaml` (+ `brief.md`, `hints.md`, `reference.md`, `src/`, `solution/`,
   `tests/`, optional `data/`, `evidence/`) per `tools/mission-template/` and `CONTRIBUTING.md`.
   Schema contract: `packages/schemas/json/mission.schema.json`.
2. **Discovery** — `packs/load.rs::load_all_pack_manifests` + `load_content_packs`; `load_starter_pack`
   for bundled. Registry: `packs/registry.rs`.
3. **Loading/rendering** — `packs/load.rs` (`MissionDocument`, `MissionBundle`, `MissionKey`);
   sector pairing via capabilities; `packs/view.rs` renders the sanitized `MissionView`.
4. **Validation** — `tools/pack-cli/src/validate.ts` (schema, citations vs `raise NotImplementedError`,
   scoring weights, 3 hint levels, `why_right`/`why_wrong`, private `._` attribute ban, ≥2 asserts,
   skill-map/prerequisite order).
5. **Verification** — `tools/pack-cli/src/verify.ts` runs starter + solution through Pyodide
   (`buildPythonProjectSource`) asserting **starter fails critical tests, solution passes all**.
6. **Publish/sign** — `tools/pack-cli/src/publish.ts` + `catalog.ts` + `sign.ts`: builds catalog,
   strips `solution/`, Ed25519-signs. `packs/catalog.rs` (`Catalog`, `SignedCatalog`).
7. **Delivery/install** — `packs/install.rs` (`fetch_signed_catalog`, `install_path`,
   `install_bundled_packs`, `import_bundle`) + `packs/verify.rs` (Ed25519 + SHA-256 + `safe_unpack`).
8. **Execution** — `packages/runners` (Pyodide worker, `assemble_data.rows()` / `.connection()` for
   data missions; `runtime: sql` runs via Python `sqlite3`).
9. **Evaluation** — `scoring.rs` (thinking/judgment/practical + critical-test gate); reveals via
   `packs/view.rs::reveal_for_step` + `commands.rs::submit_step`.
10. **Evidence/passport** — `passport.rs`; AI context excludes answer files via `docs.rs`
    (excludes `reference.md`, `hints.md`, `solution/`).

### 4.4 The solution-layout inconsistency (the specific question asked)

Verified state:

- `build.solution` is **always** `solution/` (a directory) in every `mission.yaml` (e.g.
  `stop-duplicate-writes/mission.yaml` and `campaign-proof/mission.yaml` both say `solution: solution/`).
- The **files inside** differ:
  - `solution/service.py` (flat): all 5 data-analyst, all 5 data-scientist, all 7 ml-engineer
    missions, and `tools/mission-template/solution/`.
  - `solution/src/service.py` (nested, mirrors the starter `src/`): all 3 sde-backend missions,
    `bridges/banking-healthcare/missions/patient-payment-plan`, `starter-pack/missions/tutorial`,
    and `fixtures/content/{bridge,specialization}`.
- **Enforced?** No. `validate.ts` only requires `build.solution` to name an existing directory
  (`assertDirExists`). `verify.ts::readPythonDir` walks **recursively**, so both layouts verify
  (see §5c for the exact lines).
- **Tolerated?** Yes — deliberately and safely. `catalog.ts:328`
  (`if (name.split("/").includes("solution")) continue;`) strips any ZIP path with a `solution`
  component, and `catalog.ts:362` deletes `build.solution`, so **both** layouts are correctly
  withheld from published packs. The Rust `view.rs` likewise never exposes the solution directory.
- **Conclusion (updated per owner decision §6):** it is **not a bug and not enforced** — both
  layouts are **accepted** authoring conventions. **Do not normalize**; document both in
  `CONTRIBUTING.md`/`PACK_AUTHORING.md` (Phase 2 item 9). No engine change and no content migration.

---

## 5. Evidence check

The three quotes requested, verbatim (`file:line`), and whether they contradict this blueprint.

### 5a. catalog.yaml → 16 families / 32 roles / 3 available

`assemble/starter-pack/roles/catalog.yaml`:

- `catalog.yaml:1` — `families:` opens the family block (16 `- id:` entries; first `- id: sde` at
  line 2, last `- id: gtm` at line 47).
- The `specializations:` block holds 32 entries, each with a `role_file:` — verified by
  `grep -c 'role_file:' assemble/starter-pack/roles/catalog.yaml` → **32**.
- Three roles are `available: true`, with their family context:
  - `catalog.yaml:86-89` — `- id: ai.ml-engineer` / `family_id: ai` / `available: true`
  - `catalog.yaml:106-109` — `- id: analytics.data-analyst` / `family_id: analytics` / `available: true`
  - `catalog.yaml:121-124` — `- id: data-science.data-scientist` / `family_id: data-science` / `available: true`

**Blueprint is consistent** (C3/C5 stand). Note: "3 available" is the **roles** (specializations);
three *families* (`ai`, `analytics`, `data-science`) are also `available: true` (lines 7, 10, 13),
which is consistent with those roles.

### 5b. catalog.ts ~328 strips solution paths

`assemble/tools/pack-cli/src/catalog.ts:328`:

```ts
if (name.split("/").includes("solution")) continue;
```

and `catalog.ts:362` (inside `publishMission`):

```ts
delete (build as Record<string, unknown>).solution;
```

**Blueprint is consistent** (the §4.4 "catalog.ts:328 / :362" citations were exact).

### 5c. verify.ts walks the solution directory recursively

`assemble/tools/pack-cli/src/verify.ts:148-155`:

```ts
function readPythonDir(dir: string): Record<string, string> {
  const out: Record<string, string> = {};
  const walk = (current: string, prefix: string) => {
    for (const entry of readdirSync(current, { withFileTypes: true })) {
      const full = join(current, entry.name);
      if (entry.isDirectory()) {
        walk(full, prefix ? `${prefix}/${entry.name}` : entry.name);
        continue;
```

called at `verify.ts:77-78`:

```ts
const starterFiles = readPythonDir(starterDir);
const solutionFiles = readPythonDir(solutionDir);
```

**Blueprint is consistent** — `readPythonDir` recurses into subdirectories, so both
`solution/service.py` and `solution/src/service.py` are read and verified identically.

**No contradiction found in any of the three quotes.** No correction to the blueprint's substance
was required; the exact lines are now recorded here.

---

## 6. Decisions (owner's answers, recorded)

1. **Roles — `catalog.yaml` is authoritative.** Docs must distinguish **"available" (3)** —
   `ai.ml-engineer`, `analytics.data-analyst`, `data-science.data-scientist` — from
   **"planned / catalog scope" (16 families / 32 roles)**. Planned-role content in
   `CURRICULUM.md` is **not deleted**; it is **relabelled** (e.g. "catalog scope / not yet
   activated" instead of "active"/"applied").
2. **Contradiction policy — source code and `catalog.yaml` win over prose docs.** Fix the docs,
   never the code. (This resolves C3/C4/C5/C6/C7/C8/C11/C12 in the "fix docs" direction.)
3. **Solution layout — both `solution/service.py` and `solution/src/service.py` are accepted.**
   Document both; **do not normalize** (no migration, no validator that rejects the nested form).
   (Resolves C16; §4.4 updated accordingly.)
4. **Remaining open questions —** not answered by the owner; the agent proposes defaults below and
   marks them **UNCONFIRMED** (§10).

---

## 7. Existing automation (so new checks extend, not duplicate)

| Check | What it enforces | Wired into |
| --- | --- | --- |
| `pack-cli validate` | schema + citations (no `raise NotImplementedError` citations) + scoring weights + 3 hint levels + `why_right`/`why_wrong` + private `._` ban + ≥2 asserts + skill maps/prerequisite order | `validate.yml` |
| `pack-cli verify` | starter fails critical tests, solution passes | `validate.yml` |
| `pack-cli publish` / `sign` | catalog build + Ed25519 signature + solution stripping | `publish.yml` (manual, gated) |
| `check-tracked.mjs` | mission/pack refs are git-tracked | `validate.yml` |
| `check-availability.mjs` | `catalog.yaml` ↔ `paths.yaml` role availability agreement | `validate.yml` |
| `check-links.mjs` | Markdown relative links resolve | `validate.yml` |
| `check-app-version.mjs` | app version agreement | CI (version check) |
| `check-contrast.mjs` | WCAG AA contrast | CI/a11y |
| `ci.yml` | `npm test` + typecheck + lint + `cargo fmt`/`clippy`, Node `[22,26]` matrix + installer smoke builds | every push/PR |
| `security.yml` | `npm audit` + local secret-pattern scan | push/PR |

**Gap:** nothing checks *documentation staleness against code* (e.g. "does any doc claim two repos
or 14 families or 15 active roles?"). Nothing generates or verifies a navigation index. Those are
the two additions proposed in §8.

---

## 8. Phase 2 change list (ordered by value per line changed)

Each row: file, action, contradiction fixed, risk, and the mistake it prevents. Rows touching a
gitignored/local-only file are marked **[local]**.

| # | File | Action | Fixes | Risk | Mistake prevented |
| --- | --- | --- | --- | --- | --- |
| 1 | `assemble/docs/ARCHITECTURE.md` | edit (Phase 0 "two repos" → single repo; module table "through N3" → current; updater config → `createUpdaterArtifacts` split) | C1, C13 | low | An agent treating `assemble/` and `assemble-packs/` as two git remotes, or enabling updater artifacts in the base config |
| 2 | `assemble/docs/SPEC.md` | edit (repo layout tree, career catalog → 16 families, MVP → 3-role, scoring weights → decision-only, SQLite table list → add `target`/`app_setting`/`documents`) | C7, C8, C11, C12, C17 | med | The source-of-truth describing a product that no longer exists (wrong MVP, wrong role counts, wrong schema) |
| 3 | `assemble-packs/README.md` + `assemble-packs/CHANGELOG.md` + `assemble-packs/specializations/README.md` | edit (remove "sibling repo"/"no remote"/"not built yet"; add the 3 role packs) | C2, C15 | low | A contributor authoring packs against a "Phase 5/6/7 only" description |
| 4 | `roles-sectors.md` | edit (relabel header: "catalog scope 16 families / 32 roles; 3 available" — not "15 active") | C3 | low | A content author authoring against 31 roles / 15 active instead of the catalog |
| 5 | `assemble/docs/CURRICULUM.md` | edit (Phase 2.1 "Sixteen active roles (applied)" → "catalog scope, not yet activated"; keep planned-role content) | C4 | low | Deleting or trusting the planned-role list as "active" |
| 6 | `assemble/docs/DOCUMENT_LAYER.md` | edit (fix `0005_documents.sql` → `0006_documents.sql`) | C10 | low | A migration author adding a `0005` doc migration that collides with `0005_attempt_n4.sql` |
| 7 | `assemble/README.md` | edit ("sibling repository" phrase; point "Current state" at root `README.md` feature table) | C1 | low | Two published "current state" sections drifting apart |
| 8 | `assemble/docs/PACK_AUTHORING.md` | edit ("MVP types" table → 3 active packs + `general`/`insurance`; remove "Nothing is verified yet") | C14 | low | Authoring against `foundation.software`/`domain.sde` as if they were the current MVP |
| 9 | `CONTRIBUTING.md` + `assemble/docs/PACK_AUTHORING.md` | edit (document **both** `solution/service.py` and `solution/src/service.py` as accepted) | C16 | low | Re-litigating the layout, or "fixing" a non-bug by normalizing |
| 10 | `assemble/docs/DOCUMENT_LAYER.md` + `assemble/docs/SIGNING.md` | edit (delink `docs/DEVELOPMENT.md` / `docs/RELEASE.md` → point at a tracked doc) | — (broken-ref) | low | A fresh clone hitting a dead reference to a gitignored doc |
| 11 | `HANDOVER.md` **[local]** | edit ("14 path families, 25 roles" → 16/32) | C6 | low | Continuing work with the wrong role/family counts |
| 12 | `HANDOVER.md` + `PROGRESS.md` + `NEXT_STEPS.md` **[local]** | merge (fold `NEXT_STEPS.md` + PROGRESS "next tasks" into HANDOVER's "Resume"; mark NEXT_STEPS superseded/stub) | — (dup) | low | Three local files disagreeing on the resume point |
| 13 | `assemble/README.md` (or `ARCHITECTURE.md`) | edit (add per-subsystem "read this first" routing table) | — (nav) | low | An agent editing the wrong half of a boundary (e.g. `core-ui` vs `app/src/screens`) |
| 14 | `assemble/tools/gen-doc-index.mjs` + `docs/agent-memory/INDEX.md` | new (generated index: path → purpose → git blob hash; `--check` mode) | — (staleness) | med | An agent trusting a stale index after a doc edit |
| 15 | `assemble/tools/check-doc-index.mjs` + `validate.yml` | new + edit (wire `--check` into CI) | — (staleness) | low | Shipping a PR that changes docs without re-indexing |
| 16 | `.gitignore` | edit (add `structure*.txt`; optionally `dev-run.log`) | — (noise) | low | Scratch trees / local logs leaking into a future `git add -A` |

**Deliberately deferred (owner-gated, not a Phase 2 edit):** the §1.5 tracking proposal (track a
sanitized `AGENTS.md`/`CLAUDE.md`; decide on `DEVELOPMENT.md`/`RELEASE.md`) — no ignore rules
change until the owner approves (see §10 Q2).

---

## 9. Rejected ideas

- **Build a new documentation system / site.** Existing docs are high-signal; the problem is
  drift, not absence. Rejected as scope creep.
- **Per-mission-folder READMEs.** Mission structure is one convention; documenting it once in
  `CONTRIBUTING.md` + `MISSION_QUALITY.md` is enough. Rejected (duplication).
- **A RAG/search index over docs.** `docs.rs` + `DOCUMENT_LAYER.md` already provide the AI document
  map; a second search index duplicates it. Rejected.
- **Deleting or publishing the gitignored state docs.** They contain owner-only paths/decisions and
  are local by design; the fix is consolidation, not publication. Rejected (kept as proposal).
- **Rewriting `SPEC.md` wholesale.** It is the source of truth; the stale sections should be
  surgically corrected or marked "superseded by ARCHITECTURE.md", not replaced. Rejected.
- **Adding a dependency (doc linter/`lychee`/`markdownlint`).** `check-links.mjs` already covers
  links; the new index/checks reuse Node + `git`. Rejected (no new deps).
- **A "one doc to rule them all".** Different audiences (public contributor vs. local agent vs.
  content author) genuinely need different entry points. Rejected.
- **Normalizing the solution layout.** Rejected per owner decision §6.3 — both layouts are accepted.

## 10. Open questions (owner answers pending; agent defaults are UNCONFIRMED)

1. **Publish or keep-local the state docs.** Agent default: keep `HANDOVER.md`/`PROGRESS.md`/
   `ISSUES.md`/`DECISIONS.md`/`BUILD_LOG.md`/`ACCEPTANCE.md` gitignored (they contain owner paths),
   and publish only a sanitized router (`AGENTS.md`/`CLAUDE.md`) + rely on the tracked root
   `README.md` feature table as the public current-state. **UNCONFIRMED.**
2. **Track the agent router?** Agent default: track a sanitized `AGENTS.md`/`CLAUDE.md` (root +
   `assemble/` + `assemble-packs/`), stripping owner absolute paths and ISS-* references. This is
   the single highest-value fix for "fresh clone + CI see the routing." **UNCONFIRMED** — blocked on
   the owner approving a `.gitignore` change.
3. **`DEVELOPMENT.md` / `RELEASE.md`** — agent default: delink them from tracked docs (Phase 2 item
   10) rather than publish them. **UNCONFIRMED.**
4. **Index location.** Agent default: generate `docs/agent-memory/INDEX.md` and keep `llms.txt` as a
   separate hand-maintained pointer list (they serve different readers — humans vs. LLM context).
   **UNCONFIRMED.**
5. **`structure.txt` / `structure_mini.txt`** (untracked scratch trees I generated this session) —
   agent default: gitignore them as generated artifacts (Phase 2 item 16). **UNCONFIRMED.**

---

*Phase 1 complete. No source/docs were modified (this blueprint is the only new file). Awaiting
owner review before any Phase 2 edits.*
