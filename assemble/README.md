# Assemble

Assemble is one local-first desktop app that downloads the learner's chosen career path. It is not a coding-puzzle app, a quiz bank or a course platform.

This repository holds the Tauri 2 application, its pack loader, learners' local data stores and the build records. Content packs live in the sibling `assemble-packs/` repository.

## Current state

Phase 9 is implemented and documented, Phase N0 recorded the owner's Part A rules as authoritative with a real-code audit, Phases N1/N2 added the learner shell, settings, empty states, screenshots and on-demand local checks, and Phase N3 (local profile, onboarding and targets) was completed and live-verified on 2026-12-01. Both repositories were re-initialized after their `.git` directories were lost; the N3 completion commit is the new baseline.

- One Tauri 2, React, TypeScript and Vite app in `app/`.
- `app/app.config.yaml` is loaded through the Rust `get_app_config` command.
- The learner shell routes Home, onboarding, targets, Dashboard, Missions, Interview Studio, History, Passport, Profile, Settings and Help; N3 profile/target routes are real, while several other learner routes intentionally remain empty states. The separate core-ui Setup, Downloads, Diagnostic, Mission Board, Workspace and Passport implementations use real pack/core data.
- `packages/schemas` holds shared pack, mission, diagnostic, app-config, path-family, catalog and passport contracts.
- `starter-pack/` is bundled with the app and loaded, validated and sanitized by `assemble-core`.
- SQLite storage with migrations resumes attempts after restart; answer keys stay in Rust until the matching step is submitted.
- `packages/runners` runs Pyodide and SQLite WASM in Web Workers and proves starter code fails critical tests while the reference solution passes.
- Dev and release apps reported the native title `Assemble - starter proof passed (100 practical)`, and local logs recorded `thinking 100, judgment 100, practical 100; 3 checks`.
- A fresh clone of Phase 4 commit `5073daa` passed `npm run setup`, `npm run dev`, `npm test` and `npm run build`.
- Dev builds auto-load the sibling `assemble-packs/` repository and reported `loaded 3 developer-local mission version(s)`; release builds reject unsigned local packs and launched with bundled content only.
- `tools/pack-cli` validates and verifies packs, diagnostics and the canonical mission template; `pack:validate` and `pack:verify` are root scripts.
- `assemble-core` verifies detached Ed25519 catalog signatures, SHA-256 pack hashes, size limits, app-version requirements, dependency ranges and safe ZIP paths before activation.
- Signed pack install/update/remove and offline bundle import stage packs, back up old versions, swap active content atomically, and keep attempts and evidence intact.
- Delivery commands fetch catalogs, install by path, update packs, remove packs, list installed packs and run an offline proof through real core code.
- `app/app.config.yaml` points at the locally signed `.test-release` catalog and public test key; production values remain owner-provided.
- The catalog carries ten generic path families; `maxSectors` is 2 and the SDE Backend path is pack data, not app code.
- Setup selection, five-question diagnostic answers and Mission Board queue entries are owned by `assemble-core` and exposed through Tauri commands.
- Queue planning uses neutral packs first, interleaves primary and secondary sectors, fills from the remaining side and adds bridge missions only when both sectors are selected.
- Passport renders attempts, scores, hints, evidence and installed packs from SQLite and exports printable HTML that can be saved as PDF.
- The app can export and restore a versioned JSON/SQLite backup envelope and export redacted local diagnostics.
- There is no local mentor interface; the Phase 8 Ollama mentor was removed in Phase N4. AI support returns only through approved remote providers.
- Phase 9 added the `close-unauthorized-access` and `fix-slow-search` standard missions plus the Banking plus Healthcare `patient-payment-plan` bridge mission; bridge eligibility stays in pack data.
- Published packs omit `solution/` files and `build.solution`; authoring packs keep solutions for `pack-cli verify`.
- `tauri-plugin-updater` is pinned and registered, `tauri.conf.json` creates signed updater artifacts with a development public key and a placeholder endpoint, and a local signed build produced matching `.sig` files.
- `.github/workflows/release.yml` is a manual, approval-gated draft-release workflow; nothing was pushed or published.
- `docs/RELEASE.md` lists the GitHub, Windows signing and macOS notarization credential names needed before a public release.
- `.github/workflows/security.yml` runs local dependency and secret checks; remote workflow runs remain not verified.
- Versions are pinned in `package.json`, `app/package.json`, `packages/core-ui/package.json`, `packages/runners/package.json`, `packages/schemas/package.json`, `tools/pack-cli/package.json`, `Cargo.toml`, `app/src-tauri/Cargo.toml` and `crates/assemble-core/Cargo.toml`.
- `package-lock.json` and `Cargo.lock` are committed.
- Local GUI validation launched the release app against the signed test catalog, saved a path, fetched the catalog, installed 4 packs with 3 mission keys, and loaded the Mission Board and Workspace; the `set_path_selection` argument mismatch was fixed under FIX-0050.

## Implemented by phase

### Phase N3 — local profile, onboarding and targets

- Added migration `0004_profile_targets.sql`: profile `status`, `avatar_color`, `weekly_hours`, `updated_at`; `target` and `app_setting` tables; selection rows copied into targets; orphan attempts attached to the first profile; UUID v4 IDs, ISO 8601 UTC times and `PRAGMA foreign_keys = ON`.
- Added `assemble-core::profile_targets` validation (name 1–40 after trim, hours 1–40, status/avatar enums, band/sector checks against the role catalog, exact duplicate message "You already have this target.") and storage CRUD: `get_profile`, `save_profile`, `list_targets`, `add_target`, `update_target`, `archive_target` (history kept), `reorder_targets`, `set_active_target` via `app_setting` key `active_target_id`.
- Bundled `starter-pack/roles/catalog.yaml`, `sde-backend.yaml` and `sectors.yaml`; `assemble-core::roles` validates skill weights total 100; app code names no role, skill or sector.
- Added the nine profile/target Tauri commands, four-step first-launch onboarding with progress and Back/Continue, the Profile page with add/edit/reorder/remove-with-confirmation/make-active target management, and top-bar target switching.
- Added the `@assemble/e2e` npm workspace (real `pack-cli validate`/`verify` smoke tests), the repeatable live proof `tests/e2e/uia/n3-onboarding-proof.ps1`, and `cargo fmt`/`cargo clippy` steps in CI.
- Closed FIX-0060 (WebView2 popup/ListItem harness root cause; no app code change), recorded FIX-0061 (workspace junction repair) and FIX-0062 (e2e timeout); `npm audit fix` removed the critical cross-spawn advisory (now 7.1.2, 0 vulnerabilities).
- Regenerated the local development updater keypair outside the repositories and committed only the new public key (FIX-0049 procedure); production keys remain owner-supplied.

### Phase N1/N2 — learner shell and local checks

- Replaced the first screen with the clean learner Home: Rivet, `Initiate. Gradient. Propagate.`, the exact promise and the three `Initiate`, `Gradient`, `Propagate` cards.
- Added the sidebar and top bar with navigation, a disabled `+ Add target` control and route-aware active states.
- Added empty states for Dashboard, Missions, Interview Studio, History, Passport, Profile and Help.
- Added Appearance, Diagnostics and About settings sections with a persisted theme control.
- Added on-demand diagnostics that run sandbox self-tests and the starter proof only after `Run checks` is selected.
- Fixed runner asset resolution so checks work from nested settings routes.
- Saved both-theme 1024x700 screenshots in `docs/screens/` and recorded UI Automation proof in `docs/ACCEPTANCE.md`.

### Phase N0 — Part A alignment

- Recorded Part A rules as authoritative in `docs/SPEC.md`, covering product identity, learner-facing UI, interviews, AI providers, local STT, network scope, safety and phase process.
- Created `docs/AUDIT.md` from the real code paths for navigation, screens, AI, microphone/STT, network, safety, sandbox and stale documents.
- Added the 2026-11-28 Part A decisions to `docs/DECISIONS.md`.
- Changed documentation only; no application code or dependency was added.

### Phase 0 — project setup

- Established the `assemble/` and `assemble-packs/` repositories and work-only-inside-workspace rules.
- Added `docs/SPEC.md`, project rules, policies, issue templates, ADR template, fix records and build records.
- Added prerequisite checks for Windows and macOS; the initial Windows check failed and was fixed in Phase 1.

### Phase 1 — blueprint review

- Recorded blueprint answers and accepted decisions in `docs/DECISIONS.md`.
- Accepted ADR-0001 for the TypeScript/Node `pack-cli` direction.
- Installed and verified the Windows toolchain with `RESULT: PASS`.

### Phase 2 — app skeleton

- Created the Tauri 2 app shell with React, TypeScript and Vite in `app/`.
- Created root npm and Cargo workspaces for `app`, `packages/core-ui`, `app/src-tauri` and `crates/assemble-core`.
- Added typed app config parsing with `noyalib`, the `get_app_config` Tauri command and local logging.
- Added six navigation routes and skeleton screens for Setup, Downloads, Diagnostic, Mission Board, Workspace and Passport.
- Added a restrictive local-only CSP, pinned versions, committed lockfiles, local CI workflow and Dependabot configuration.

### Phase 3 — sandboxed runners

- Added `packages/runners` for sandboxed Python and SQL execution.
- Bundled pinned Pyodide, Python `sqlite3` and SQLite WASM assets locally.
- Created module Web Workers with timeouts and termination for learner code.
- Added isolation probes for network APIs, host files, Tauri globals, SQLite WASM and worker isolation.
- Added `RunnerSpike` proof reporting through the native window title and local log.
- Added `.github/workflows/security.yml` for local dependency audits and secret checks.

### Phase 4 — starter mission

- Added `packages/schemas` for pack, mission and app-config TypeScript types and JSON schemas.
- Bundled `starter-pack/` as a Tauri resource and added typed YAML loading, path validation and sanitized webview views.
- Added scoring, SQLite migrations, attempt storage, submissions, check results and hint tracking in `assemble-core`.
- Added Tauri commands for config, starter mission, evidence requests, hints, drafts, step submission and the offline proof.
- Added the Python project harness that proves starter code fails critical tests and the reference solution passes all tests.
- Replaced the Workspace skeleton with a real three-pane, seven-step mission flow with citations, autosave and reveal gating.
- Accepted ADR-0002 and recorded FIX-0011 through FIX-0019 in `docs/fixes/FIXLOG.md`.

### Phase 5 — content packs

- Added the five-workspace `pack-cli` with `validate` and `verify`, strict pack/mission/diagnostic schemas and broken-fixture tests.
- Generalized the Rust pack loader into an in-memory mission registry with sector rendering driven by pack vocabulary; app code names no path or sector.
- Added generic Tauri commands for listing/loading missions and developer-only unsigned local pack loading gated by `cfg!(debug_assertions)`.
- Added Mission Board version listing and starter Workspace wiring for selected mission versions.
- Accepted ADR-0003 and recorded FIX-0017 and FIX-0020 through FIX-0023.
- Authored `foundation.software`, `domain.sde`, `sde.backend`, the five-question Entry diagnostic, one `stop-duplicate-writes` mission template and General, Banking and Healthcare sector packs in `assemble-packs/`.
- Added `assemble-packs/.github/workflows/validate.yml`; remote workflow execution has not been verified.

### Phase 6 — signed pack delivery

- Added fixed-install config (`rootPack`, `band`, `sectors`) with snake_case aliases.
- Added migration `0002_pack_delivery.sql` for catalog version, delivery state and installed-pack indexes.
- Added signed catalog parsing, Ed25519 signature verification, SHA-256/size checks, version checks and safe ZIP unpacking.
- Added HTTP and file transports, disk-space preflight, staged atomic activation, rollback, update deferral for open attempts and confirmed removal with dependent checks.
- Added offline bundle import and installed-pack precedence over bundled content in the mission registry.
- Added Tauri commands for catalog fetch, path install, update, removal, bundle import, pack listing and delivery proof.
- Added 15 offline delivery tests covering every Phase 6 failure row and accepted ADR-0004.

### Phase 7 — path setup, diagnostic and queue

- Added catalog path families, pack display names, neutral markers and provided capability lists.
- Added migration `0003_path_selection.sql` and idempotent migration tracking for path selection and diagnostic answers.
- Added `assemble-core::queue` with two-sector validation, unmet-capability checks, download size, diagnostic validation, neutral-first interleaving, bridge eligibility and path switching that preserves attempts.
- Added Tauri commands for setup options, selection, selected-path install, diagnostic questions/answers and queue views.
- Replaced Setup, Diagnostic and Mission Board skeletons with real screens and connected Downloads to the selected path.
- Added 10 Rust queue tests and UI/API tests; accepted ADR-0005 and recorded FIX-0038 through FIX-0044.

### Phase 8 — passport, backup and mentor

- Added `assemble-core::passport` with real attempt evidence, score, hint, submission, path and installed-pack views plus printable HTML export with `@media print` CSS.
- Added a versioned backup envelope with base64 SQLite bytes, selected-path and installed-pack state, and restore into a clean profile.
- Added redacted diagnostics export from app/runtime versions, non-secret config, pack/install state and local error summaries.
- Added Tauri commands and frontend wrappers for passport, printable HTML, backup, restore and diagnostics.
- Replaced the Passport skeleton with a real evidence screen with print/export, backup export, diagnostics export and restore controls.
- Added `packages/mentor` with `none` as the default provider and configurable Ollama on localhost using the official `/api/chat` endpoint.
- Mentor requests use a whitelisted context, reject non-local URLs and return unscored hint results; stopped Ollama becomes a handled unavailable error.
- Added Phase 8 core, config, schema, API, UI and mentor tests; recorded FIX-0045 and FIX-0046.

### Phase 9 — content and release

- Authored `close-unauthorized-access` and `fix-slow-search` under `sde.backend` and the `patient-payment-plan` bridge under `bridges/banking-healthcare`.
- Added Rust bridge loading and optional solution handling so bridge constraints and solution files stay in pack data.
- Added `pack-cli` published-pack omission so catalog ZIPs contain no answer keys or solution files.
- Pinned and registered `tauri-plugin-updater`, added updater config and committed only the development public key; production keys remain owner-supplied.
- Added `.github/workflows/release.yml` for manual approval-gated signed draft releases with updater JSON and signatures.
- Listed Windows code-signing and macOS notarization credentials without wiring secrets into the workflow.
- Recorded full MVP acceptance and closed FIX-0047, FIX-0048 and FIX-0049; reopened and re-closed the Cargo PATH issue under FIX-0043.

## Verification status

- Verified in Phase N3 (2026-12-01, Node 26.13.1 / npm 11.20.0 / Rust 1.100.0): `npm run typecheck`, `npm run lint`, `npm test` (app 43, core-ui 9, mentor 5, runners 6, schemas 8, pack-cli 20, e2e 2 and 62 Rust tests), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked` (exit 0; one pre-existing too-many-arguments warning in `packs/install.rs`), `pack-cli validate/verify`, signed `npm run build` (MSI, NSIS, two matching `.sig` files, no key-mismatch warning) and the 11-step live UIA proof on a fresh first launch: onboarding, role keyboard selection, Banking primary, second target Backend + Healthcare, exact duplicate rejection, top-bar switching both ways, remove-with-confirmation and restart persistence. Full outputs: `docs/fixes/logs/N3-FINAL-TEST-2.log`, `N3-FINAL-BUILD.log`, `N3-UIA-PROOF-2.log`.
- Verified in Phase N1/N2: `npm run typecheck`, `npm run lint`, `npm test` (28 app, 9 core-ui, 5 mentor, 6 runners, 8 schemas, 20 pack-cli and 48 Rust tests), signed `npm run build`, release app launch, settings navigation, theme values, both on-demand checks and Home card routes. Full outputs: `docs/fixes/logs/N2-TYPECHECK-3.log`, `docs/fixes/logs/N2-LINT-4.log`, `docs/fixes/logs/N2-TEST-4.log`, `docs/fixes/logs/N2-BUILD-2.log`, `docs/fixes/logs/N2-UIA-POLL.log` and `docs/fixes/logs/N2-UIA-ROUTES-2.log`.
- Verified in Phase N0: `npm run typecheck`, `npm run lint`, `npm test` (20 app, 9 core-ui, 5 mentor, 5 runners, 8 schemas, 20 pack-cli and 48 Rust tests), signed `npm run build`, `git diff --check` and release app launch. Full outputs: `docs/fixes/logs/N0-TYPECHECK.log`, `docs/fixes/logs/N0-LINT.log`, `docs/fixes/logs/N0-TEST.log` and `docs/fixes/logs/N0-BUILD.log`.
- Verified in Phase 9: `cargo fmt --all -- --check`, `cargo check --workspace --all-targets --locked`, `npm run typecheck`, `npm run lint`, `npm test` (20 app, 9 core-ui, 5 mentor, 5 runners, 8 schemas, 20 pack-cli and 48 Rust tests), `pack-cli validate`, `pack-cli verify`, signed `npm run build` and `git diff --check` in both repositories. The local catalog had already been regenerated earlier in Phase 9 with published solution omission.
- Verified in Phase 9 local GUI validation: local catalog HTTP 200, signed catalog fetch, 4-pack install with 3 activated mission keys, path save, diagnostic answers, Mission Board load and Workspace starter-mission load after FIX-0050. Full outputs: `docs/fixes/logs/FIX-0050-VERIFY.log`, `docs/fixes/logs/FIX-0050-BUILD.log` and `docs/fixes/logs/FIX-0050.log`.
- Verified in Phase 8: `cargo check --workspace --all-targets --locked`, `npm run typecheck`, `npm run lint`, `npm test` (20 app, 9 core-ui, 5 mentor, 5 runners, 8 schemas, 19 pack-cli and 48 Rust tests), `npm run build`, `pack-cli validate`, `pack-cli verify` and `git diff --check` in both repositories. No local catalog republish was needed.
- Verified in Phase 7: `cargo check --workspace`, `npm run typecheck`, `npm run lint`, `npm test` (19 app, 9 core-ui, 5 runners, 8 schemas, 19 pack-cli and 43 Rust tests), `npm run build`, `pack-cli validate`, `pack-cli verify`, local catalog republish and `git diff --check` in both repositories.
- Verified in Phase 6: `cargo check --workspace`, `npm run typecheck`, `npm run lint`, `npm test` (16 app, 9 core-ui, 5 runners, 8 schemas, 18 pack-cli and 33 Rust tests), `npm run build`, local signed publish, clean install and local-server-offline play.
- Verified in Phase 5: `npm run typecheck`, `npm run lint`, `npm test`, `npm run build`, `pack-cli validate`, `pack-cli verify`, dev launch with 3 local mission versions, release launch with bundled content only, starter proof and sandbox self-tests.
- Verified in Phase 4: `npm ci`, `cargo check -p assemble`, `npm run typecheck`, `npm run lint`, `npm test`, `npm run build`, dev launch, release launch and fresh-clone proof.
- Not verified: Part B workshop blueprint tokens, Rivet mascot, sidebar/top-bar layout and path/sector availability were received after N0 and were not implemented or verified in N0.
- Not verified: live HTTPS delivery with production keys, remote CI and release workflow runs, production updater endpoint/key, Windows code signing, macOS notarization, macOS installers or app launch, clean-machine installer execution, OS-level network-disable runs and fresh GUI play of the Phase 9 missions.
- No commit was requested for Phase 5 through N2; that work is included in the 2026-12-01 baseline/N3 completion commit after the owner approved repository re-initialization (workspace ISS-001).

## Documentation

- Source of truth: [`docs/SPEC.md`](docs/SPEC.md)
- Real code audit: [`docs/AUDIT.md`](docs/AUDIT.md)
- Project rules: [`AGENTS.md`](AGENTS.md)
- Contributing rules: [`CONTRIBUTING.md`](CONTRIBUTING.md)
- Setup status and pinned versions: [`docs/SETUP.md`](docs/SETUP.md)
- Build history: [`docs/BUILD_LOG.md`](docs/BUILD_LOG.md)
- Changelog: [`CHANGELOG.md`](CHANGELOG.md)
- Architecture: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
- Acceptance proof: [`docs/ACCEPTANCE.md`](docs/ACCEPTANCE.md)
- Fixes: [`docs/fixes/FIXLOG.md`](docs/fixes/FIXLOG.md)
- Decisions: [`docs/DECISIONS.md`](docs/DECISIONS.md)
- Release: [`docs/RELEASE.md`](docs/RELEASE.md)
- ADRs: [`docs/adr/README.md`](docs/adr/README.md)

## Commands

Run these from `assemble/`. Rust must be available in `PATH`.

```powershell
npm run setup
npm run dev
npm test
npm run build
```

- `npm run setup` runs `npm ci` and `cargo fetch --manifest-path Cargo.toml --locked`.
- `npm run dev` starts Vite and the Tauri development window.
- `npm test` runs Vitest in all seven npm workspaces and `cargo test --manifest-path Cargo.toml --locked`.
- `npm run build` builds the web app and native release bundles in `target/release/bundle`.

The prerequisite check is also available:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/check-tools.ps1
```

On macOS:

```sh
sh scripts/check-tools.sh
```

## License

MIT. See [`LICENSE`](LICENSE).
