# Architecture

## Built in Phase 0

- One workspace containing a single Git repository: `assemble/` holds the app and `assemble-packs/` holds the content, both under the same repo and remote (`origin → github.com/yellatp/assemble_app`, `main`).
- `assemble/docs/SPEC.md` is the source of truth; `assemble/AGENTS.md` holds the project rules.
- Build records, fix records, policies, issue templates and prerequisite checks.

## Built in Phase 1

- Blueprint answers and accepted decisions in `docs/DECISIONS.md`.
- ADR-0001 accepted TypeScript/Node with shared runners and schemas for `pack-cli`.
- All Windows prerequisites installed and verified with `RESULT: PASS`.

## Built in Phase 2

- One Tauri 2 app shell with React, TypeScript and Vite in `app/`.
- Root npm workspace for `app` and `packages/core-ui`; root Cargo workspace for `app/src-tauri` and `crates/assemble-core`.
- `app/app.config.yaml` parsed by `assemble-core::config` with `noyalib` and exposed to the frontend by the `get_app_config` Tauri command.
- Local logging through `tauri-plugin-log`, with console forwarding from the frontend and a local LogDir file target.
- `core-ui` skeleton screens for Setup, Downloads, Diagnostic, Mission Board, Workspace and Passport.
- A restrictive CSP: local assets and scripts, local IPC, and no remote origins.
- Pinned npm and Cargo versions with committed lockfiles.
- Local GitHub Actions workflow for tests and Windows/macOS installer builds, plus Dependabot configuration.

## Built in Phase 3

- A third npm workspace, `packages/runners`, owns sandboxed execution.
- Pyodide, Python `sqlite3` and SQLite WASM are copied into `app/dist/runners` from pinned local dependencies at build time.
- Python and SQL workers are module Web Workers created with direct `new Worker(new URL(...), { type: "module" })` so Vite emits production worker chunks.
- Network APIs are removed after local runtime initialization and before learner code runs; Python host-file opens and Tauri globals are probed as blocked.
- Worker requests have timeouts and terminate workers on expiry; the UI heartbeat self-test verifies continued responsiveness.
- `app/src/RunnerSpike.tsx` runs named self-tests and reports pass/fail through the native window title and local log.
- CSP permits local scripts, local WASM and local workers but keeps `connect-src` limited to local IPC.
- `.github/workflows/security.yml` checks dependency audits and secret patterns locally.

## Built in Phase 4

- A fourth npm workspace, `packages/schemas`, holds pack, mission and app-config TypeScript types plus JSON schema files.
- `starter-pack/` is bundled as a Tauri resource and parsed by `assemble-core::packs` with pinned `noyalib`; paths are validated against traversal and absolute paths.
- `assemble-core::packs::view` gives the webview a sanitized mission view; answer keys, scoring weights, reference text and solution files remain in Rust until step submission.
- `assemble-core::scoring` computes thinking, judgment, practical and critical-test outcomes from real submitted payloads.
- `assemble-core::storage` owns the pinned bundled SQLite database, the `0001_init.sql` migration, attempts, submissions, check results, scores and hint use.
- Tauri commands load the starter mission, start and resume attempts, request evidence and hints, save drafts, record checks, submit steps and run a real offline starter proof.
- `packages/runners` gained an in-memory Python project harness that proves starter code fails critical tests and the reference solution passes all tests.
- The first screen opens a real three-pane Workspace with all seven mission steps, evidence requests, line citations, autosave, hints and reveal gating.
- ADR-0002 records the accepted Phase 4 architecture.

## Built in Phase 5

- A fifth npm workspace, `tools/pack-cli`, validates authoring packs and verifies Python projects without exporting Node-only helpers to the browser bundle.
- `packages/schemas` gained diagnostic schemas and pack/mission rules for sector packs, specializations, optional published solutions and `document` missions with zero tests.
- `assemble-core::packs::registry` owns an in-memory list of bundled and developer-local mission versions; sectors and paths stay pack data.
- `assemble-core::packs::load` renders one canonical mission template through sector vocabularies and constraints loaded from sector packs.
- Tauri commands expose generic mission listing, loading and local-pack loading; unsigned local packs are gated by `cfg!(debug_assertions)`.
- `core-ui` Mission Board lists installed mission versions; Workspace opens the selected version through the generic commands.
- `assemble-packs/` contains the MVP foundation, domain, specialization, diagnostic, sector packs, synthetic datasets and `validate.yml` workflow.
- ADR-0003 records the accepted Phase 5 architecture.

## Built in Phase 6

- Fixed-install config names the root pack, band and sectors; app code still names no path or sector.
- `assemble-core::packs::catalog` parses catalog version 1 and wraps exact catalog bytes with a detached hex signature.
- `assemble-core::packs::verify` checks Ed25519 signatures, SHA-256 hashes, archive and unpack limits, app versions, dependency ranges and unsafe ZIP entries.
- `assemble-core::packs::install` owns HTTP/file transports, disk-space preflight, staging, backup, active-directory swaps, rollback, update deferral and confirmed removal.
- `assemble-core::storage` migration `0002_pack_delivery.sql` persists catalog version, delivery state and installed packs while leaving attempts and evidence intact.
- `assemble-core::packs::registry` gives installed packs precedence over bundled content without changing mission-loading commands.
- Tauri commands expose catalog fetch, path install, update, removal, bundle import, pack listing and an offline delivery proof.
- The app config uses a locally signed catalog and public test key for proof; production values remain owner-provided and no live HTTPS proof was run.
- ADR-0004 records the accepted Phase 6 signed-delivery architecture.

## Built in Phase 7

- `paths.yaml` in `assemble-packs/` declares path families, availability, domains, specializations, bands and required capabilities; app code still names no path or sector.
- `assemble-core::packs::catalog` parses catalog path families and pack metadata; `pack-cli publish` serializes them into the signed catalog.
- `assemble-core::queue` validates path/domain/specialization/sector choices, computes download size, validates five-question diagnostic answers and plans neutral-first interleaved queues with bridge eligibility and preserved attempts.
- `assemble-core::storage` migration `0003_path_selection.sql` stores active path selection and diagnostic answers; migrations now skip versions already recorded in `schema_migration`.
- Tauri commands expose setup options, selection, selected-path install, diagnostic questions/answers and queue views to the webview.
- `core-ui` Setup, Diagnostic and Mission Board screens render those generic commands; Downloads installs the selected path.
- ADR-0005 records the accepted Phase 7 architecture.

## Built in Phase 8

- `assemble-core::passport` reads attempts, submissions, scores, hints, path selection and installed packs from learner storage, then renders an HTML report with print CSS for saving as PDF.
- `assemble-core::storage::backup` wraps a schema-versioned JSON envelope around base64 SQLite bytes and selected-path/installed-pack state; restore rebuilds those rows in a clean profile.
- `assemble-core::diagnostics` exports redacted local JSON with app/runtime versions, non-secret config, pack/install state and bounded recent error summaries; diagnostics are user-triggered and stay local.
- Tauri commands expose passport, printable HTML, backup, restore and diagnostics; the frontend wrappers and Passport screen use those commands.
- Phase 8 backup and diagnostics decisions are recorded in `docs/DECISIONS.md`. The Phase 8 Ollama mentor was removed in Phase N4.

## Built in Phase 9

- `assemble-packs/specializations/sde-backend/missions/close-unauthorized-access` and `fix-slow-search` use the canonical mission template with sector-provided vocabulary and constraints; app code still names no mission or sector.
- `assemble-packs/bridges/banking-healthcare/missions/patient-payment-plan` is a bridge pack with `requires_sectors`; `assemble-core::packs::load` keeps bridge eligibility in pack metadata and `view` omits optional solution files unless the authoring verifier requests them.
- `pack-cli publish` omits `solution/` files and `build.solution` from catalog ZIPs, while `pack-cli verify` still checks starter failures and solution passes from authoring packs.
- `tauri-plugin-updater` is pinned and registered in the app. The base `tauri.conf.json` commits the public key and sets `bundle.createUpdaterArtifacts: false` (community builds need no key); `tauri.release.conf.json` flips that flag and the release build (`tauri:build:release`) produces the signed `.sig` artifacts. See `docs/SIGNING.md`.
- `.github/workflows/release.yml` builds three targets on manual dispatch under a release-approval environment, creates a draft release and uploads `latest.json` plus `.sig` signatures. Production keys and endpoint remain owner-provided.
- Windows code-signing and macOS notarization credential names are documented in `docs/RELEASE.md`; neither method is wired without owner-selected secrets.
- Phase 9 validation includes Rust formatting, all workspace checks/tests, pack validate/verify, a signed local build and diff checks; remote CI and release runs remain not verified.

## Built in Phase N0

- Owner Part A rules recorded as authoritative in `docs/SPEC.md`; `docs/AUDIT.md` maps the real code paths for navigation, screens, AI, speech, network, safety and sandbox work.
- Documentation-only phase; no application code changed.

## Built in Phase N1/N2

- Learner shell in `app/src/App.tsx` and `app/src/screens/LearnerScreens.tsx`: Dashboard with the tagline and Choose-a-target / Work-tasks / Track-progress cards; sidebar and top bar; settings sections; persisted theme.
- On-demand technical checks only under Settings > Diagnostics (`app/src/screens/DiagnosticsChecks.tsx`); runner asset resolution fixed for nested routes.
- Local fonts (`@fontsource/*`) and `lucide-react` icons bundled; no remote origins.

## Built in Phase N3

- Migration `0004_profile_targets.sql`: profile status/avatar_color/weekly_hours/updated_at columns (skipped when already present), `target` and `app_setting` tables, selection-to-target copy, active-target setting, orphan attempts attached to the first profile; UUID v4 text IDs and ISO 8601 UTC times; `PRAGMA foreign_keys = ON` at open.
- `crates/assemble-core/src/profile_targets.rs`: name 1–40 after trim, weekly hours 1–40, status/avatar enums, band/sector validation against the role catalog, exact duplicate message "You already have this target.", ISO date validation.
- `crates/assemble-core/src/storage/mod.rs`: `get_profile`, `save_profile`, `list_targets`, `add_target`, `update_target`, `archive_target` (history kept), `reorder_targets`, `set_active_target` stored in `app_setting` key `active_target_id`; `set_path_selection`/`path_selection` now read/write targets.
- `crates/assemble-core/src/roles.rs` loads bundled `starter-pack/roles/catalog.yaml`, `sde-backend.yaml` and `sectors.yaml`; skill weights must total 100; app code names no role, skill or sector.
- Tauri commands `get_profile`, `save_profile`, `get_role_catalog`, `list_targets`, `add_target`, `update_target`, `archive_target`, `reorder_targets`, `set_active_target` in `app/src-tauri/src/commands.rs`.
- `app/src/screens/LearnerSetupScreens.tsx`: four-step onboarding (Welcome/Profile/First target/Finish) with progress indicator and Back/Continue, first-launch routing when no profile exists, Profile page with target management (add/edit/reorder/remove-with-confirmation/make active), and top-bar `TargetTabs` switching.
- `tests/e2e` is now the `@assemble/e2e` npm workspace: cross-repository smoke tests run real `pack-cli validate`/`verify`; `tests/e2e/uia/n3-onboarding-proof.ps1` is the repeatable live GUI proof (keyboard combo selection, ListItem-prefix row scoping).
- CI test job additionally runs `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --locked`.

## Module boundaries

| Module | Owns | Current state |
| --- | --- | --- |
| app | Tauri shell, config command, updater plugin, routes and generic pack/core wiring | Implemented |
| core-ui | Screens and interaction (generic boards; the active learner shell lives in `app/src/screens/`) | Setup, Downloads, Diagnostic, Mission Board, Workspace and Passport implemented |
| runners | Sandboxed execution | Pyodide, SQLite WASM and Python project harness implemented |
| schemas | Shared pack, mission, diagnostic, app-config, path-family, catalog and passport contracts | Implemented |
| core: packs | Pack parsing, registry, bridge loading, optional solutions, path metadata, signed delivery and sanitized views | Bundled/local loading, authored bridge, published solution omission and signed install/update/remove/import implemented |
| core: queue and scoring | Mission scores, path selection, diagnostic validation and queue planning | Starter scoring and Phase 7 queue implemented |
| core: storage | Learner database, profile/targets, delivery state, pack state, path selection, passport, backup and restore | N3 profile/target CRUD, archive-with-history and active-target setting implemented |
| core: diagnostics and passport | Local redacted export and printable evidence report | Implemented |
| pack-cli | Validate, verify, sign, publish without solutions | Implemented |

Only storage writes learner data. Pack files are read-only after activation.

## Trust boundaries

- Paths and sectors are packs; app code never names one.
- Developer-local unsigned packs load only in debug builds; release builds also accept signed catalog-delivered packs after verification.
- Downloaded packs are data. They are unpacked with path and size checks before activation; pack starter files and tests run only in the sandbox.
- Answer keys, reference answers and solution files are trusted core data and are revealed only after the matching step submission. Published catalog assets never include `solution/` files or `build.solution`.
- Updater artifacts are signed with a private key outside both repositories and verified against the committed public key; the production key and endpoint remain owner-managed, and the release workflow creates drafts only.
- Language runtimes will ship inside the app, never inside packs.
- Learner code will get no Tauri commands, file system or network access; each run will have a time limit and can be terminated.
- Logs stay local; no accounts, telemetry or unapproved network calls.
- There is no local mentor in the app (removed in Phase N4). Any future AI support uses approved remote providers, carries whitelisted context without answer keys or reference answers, and never scores learner work.
- Passport, backup and diagnostics exports are user-triggered local files; diagnostics redaction removes keys, tokens, secrets, passwords and bearer credentials.

`README.md` describes the current command status and stays aligned with this document as phases are added.
