# Changelog

All notable changes to this repository are documented here. Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Self-publishing for forks/non-developers: `npm run setup:signing` generates a local key and a gitignored `tauri.signing.local.json` override, and the `tauri:build:release` wrapper merges it and signs automatically. The developer key remains in GitHub Secrets only.
- Signed updater verified end-to-end: a signing key pair was generated (public key committed in `tauri.conf.json`), and `tauri:build:release` produces `.sig` signatures for the Windows installers.
- README `Download` section pointing at the releases page (`.exe` / `.msi` / `.dmg`).
- Runtime update check wired: `updater:default` capability, `@tauri-apps/plugin-updater`, and a "Check for updates" action in the About screen (`app/src/update-api.ts`), with a corrected updater endpoint.
- Signing/build separation (`docs/SIGNING.md`): community builds no longer require a signing key (`bundle.createUpdaterArtifacts: false` by default), official releases opt in via `tauri.release.conf.json` + the `tauri:build:release` script, and forks can generate their own key and endpoint.
- Versioning defined (`docs/VERSIONING.md`): app SemVer with a CI agreement check (`tools/check-app-version.mjs`), pack SemVer + `min_app_version` + dependency ranges, and `catalog_version` as a monotonic delivery counter sourced from `assemble-packs/paths.yaml`.
- Keyboard-only mission flow: a skip link, a focus-managed step heading, polite live regions for hints/checks/answer reviews, a WCAG AA contrast fix (section-title accent), and automated checks (`core-ui/tests/a11y.test.tsx`, `tools/check-contrast.mjs` wired into CI).
- Supported operating systems clarified as Windows 11 + macOS 13+ across README and the CI test matrix (tests now run on both OS).

### Changed

- Product terminology: `Local-first` → `Privacy-conscious by design` across README, SPEC, AGENTS, CONTRIBUTING, ADRs, `llms.txt`, tests, and the UI badge.
- Updater endpoint now points at `github.com/yellatp/assemble_app` (was the `OWNER` placeholder).
- `bundle.createUpdaterArtifacts` is `false` in `tauri.conf.json` (community/CI builds succeed unsigned) and `true` in the new `tauri.release.conf.json`, which `release.yml` passes via `--config`.
- `catalog_version` is now a monotonic delivery counter (`minimum: 1` instead of `const: 1`) so the app's "reject an older catalog" guard can actually advance past 1; `pack-cli publish` reads it from `assemble-packs/paths.yaml`.
- Data-loss resilience proof: full backup/restore round-trip, migration from every earlier schema version (1–5), interrupted-restore rollback, crash-mid-mission resume, and startup quarantine of corrupt installed packs with a recovery notice in the shell.
- Phase 0: repository skeleton, rules, policies, source-of-truth spec, issue forms, tool checks and build records.
- Phase 1: blueprint review, accepted decisions and ADR-0001 for the TypeScript `pack-cli`.
- Phase 2: Tauri 2 React TypeScript Vite app shell, app config loader, six skeleton routes, local logging, pinned dependencies, lockfiles, CI workflow and Dependabot configuration.
- Phase 3: sandboxed `runners` workspace with Pyodide, Python `sqlite3`, SQLite WASM, Web Worker isolation, timeout/termination, local runtime assets, sandbox self-tests and a local security workflow.
- Phase 4: bundled `starter-pack/`, typed schemas workspace, Rust pack loader, answer-key gating, scoring, SQLite migrations, starter attempt storage, Python project harness, three-pane Workspace, seven mission steps and a real offline starter proof.
- Phase 5: generalized pack registry, developer-only local pack loading, Mission Board version listing, five-workspace `pack-cli` with `validate`/`verify`, diagnostic schema and the Phase 5 authoring/mission content.
- Phase 6: signed catalog schema and verification, HTTP/file transports, checksum and size checks, safe ZIP unpacking, disk-space preflight, atomic pack install/update/removal, offline bundle import, delivery-state migrations and Tauri delivery commands.
- Phase 7: path families with a two-sector limit, five-question diagnostic answers, neutral-first interleaved queue planning, bridge eligibility, path switching with preserved attempts, catalog pack metadata and Setup/Diagnostic/Queue commands and screens.
- Phase 8: evidence passport with printable HTML export, versioned backup/restore, redacted diagnostics export and a localhost mentor interface that is disabled by default.
- Phase 9: two remaining SDE Backend mission templates, the Banking plus Healthcare bridge mission, optional solution omission from published packs, bridge loading, signed Tauri updater artifacts and a manual signed draft-release workflow.
- Phase N0: authoritative Part A rules in `SPEC.md`, a real-code audit in `docs/AUDIT.md`, and recorded owner decisions.
- Phase N1/N2: learner Home, sidebar/top-bar shell, settings sections, empty states, both-theme screenshots, on-demand local checks and reachable Home card routes.
- Phase N3: local profile and targets — migration 0004 (`target`, `app_setting`, profile fields, selection migration), Rust profile/target validation and CRUD with archive-with-history, bundled role catalog/sector files with weight validation, nine profile/target commands, four-step first-launch onboarding, Profile page target management and top-bar target switching.
- Phase N3: `@assemble/e2e` smoke workspace running real `pack-cli validate`/`verify`, and the repeatable live GUI proof `tests/e2e/uia/n3-onboarding-proof.ps1`.
- Phase N5 (D1): Rust `assemble-core::docs` document-intelligence layer — migration `0006_documents.sql` (documents, sections, elements, references, tags), a Markdown indexer with heading hierarchy, ` ```ascii ` diagram/table/code element detection and path-reference extraction, plus `reindex_roots`, `get_document_map` and `get_document_section`. ADR-0006 accepted.
- Phase N5 (D2): Tauri commands `document_index_status`, `reindex_documents`, `reindex_installed_documents`, `get_document_map`, `get_document_section`; a `document-api.ts` frontend wrapper; and a Document index panel in Settings > Diagnostics (status, reindex, search).
- Phase N5 (D3): ASCII diagram renderer `render_ascii_diagram` (top-down tree and left-to-right process layouts), `diagram_from_sections` section-tree generator, the `get_document_diagram` Tauri command and a "Tree" preview in Settings > Diagnostics.
- Phase N5 (D4): remote AI provider support — `assemble-core::ai` (provider enum, hints-only prompt, OpenAI-compatible `/chat/completions`), `keyring`-backed OS-keychain API keys, the `ask_ai_hint` Tauri command and a remote AI-mentor panel in the Workspace.
- Phase N6 (UI): applied the consolidated Blueprint Workbench design system — warm paper background with grain + dot grid, hard 2px edges, teal/amber/ink tokens, Bricolage Grotesque + IBM Plex pairing and a three-block brand mark. Renamed the sidebar pages Dashboard → Progress and Passport → Evidence, and replaced Home's repeated tagline with action-focused cards.
- Phase N7 (UI + AI): bounded the main content as a blueprint "sheet" (max-width, ink border, corner ticks, surface fill) standardized across all pages so content no longer reads as infinite scroll. Expanded BYOK providers: added GLM (Zhipu) and wired Anthropic (`/messages`) and Gemini (`generateContent`) alongside the OpenAI-compatible providers (OpenAI, DeepSeek, Qwen, OpenRouter), with a provider dropdown in the AI mentor panel.
- Phase N8 (role catalog): rebuilt the role catalog to 14 path families and 25 selectable roles (SDE/SWE, AI, Analytics, Data Science, Data Engineering, Cloud & DevOps, Cybersecurity, QA & Testing) with per-family 100-weight skill sets, and expanded sectors to 33 all-available options. The selection UI now offers every sector (up to 2) and shows levels Entry/Mid/Senior. Role content packs and git-fetch delivery remain later phases.
- Phase N8 (role/sector guidance): every role and sector now carries its own `guidance` (system prompt / guidelines / guardrails) in the catalog; the AI assistant composes its system prompt from the base guardrails plus the learner's active role and sector guidance via `compose_system_prompt`.
- Phase N9 (Phase 2 content, ML Engineer): authored the `ai.ml-engineer` specialization pack — a 5-question diagnostic and two missions, `fitting-a-constant` (loss → mean/median) and `fitting-a-line` (least-squares linear regression), each pure-Python with starter/solution/tests, brief/hints/reference and full investigate/decide/defend/reflect/scoring. `pack-cli validate` and `pack-cli verify` both pass.
- Phase N10 (Phase 3 delivery, step 1): rewrote `assemble-packs/paths.yaml` to the 14-family delivery catalog — `sde` (Backend Engineer) and `ai` (ML Engineer → `ai.ml-engineer` pack) are `available`, the other 12 families `coming_later`. Remaining: publish/sign the ML pack into the catalog (owner test key) and the git/remote fetch command.
- Phase N11 (Phase 3 delivery, dev-local end-to-end): generated a development Ed25519 signing key (private half kept outside the repo), published the signed catalog and pack archives (8 packs incl. `ai.ml-engineer`, 14 path families) via `pack-cli publish`, pointed `app.config.yaml` at the development public key, and added an ignored Rust HTTP delivery test (`delivery_http.rs`) proving fetch → signature verify → install → mission queue for the `ai.ml-engineer` path (auto-including the neutral `general` sector). Production GitHub Releases publish still needs the owner's signing key.
- Phase N12 (Phase 3 delivery, UI wiring): wired the delivery flow into the learner shell — a new "Download path" screen (`PathSetupScreen`) fetches setup options, selects path family/specialization/band/sectors with a live download size, and installs via `install_selected_path`; the Missions screen now lists the installed mission queue (`get_mission_queue`) alongside the starter tutorial and opens any mission in the workspace. Fixed a stale Monaco editor assertion in the core-ui Workspace test (FIX-0067).
- Phase N13 (Phase 2 content, ML Engineer): added the `gradient-descent` mission (sequence 3) to `ai.ml-engineer` — fit a line by gradient descent on mean squared error, with an analytic-gradient test, a convergence test and a predict test (pure-Python). `pack-cli validate`/`verify` pass, and the delivery test now asserts all three ML missions install.
- Phase N14 (UI restructure): simplified navigation to Dashboard, Tasks, Progress, Profile, Settings and Docs (removed Interview, History, Evidence, Download path and Help as separate pages). Targets now use dropdowns for level and sectors (date stays a field) and show their created date. Progress gained current goals, history and analytics. Settings gained a consistent inner nav and a Help section; the AI page became "AI Assistant" with a nameable assistant (default "Dobby"). Submitting a target now auto-downloads its path via a new `install_target` command.
- Workspace: root `PROGRESS.md`, `ISSUES.md`, `AUDIT.md` checklist and expanded root `AGENTS.md` guardrails with verified commands.

### Changed

- Phase 1: contact and ownership placeholders were confirmed as intentional; branch convention is `feature/<slug>`.
- Phase 1: corrected `scripts/check-tools.ps1` to use Microsoft's documented WebView2 detection key and to suppress rustup's informational stderr output.
- Phase 2: changed the repository from documentation-only to a workspace with npm and Cargo lockfiles and documented `npm run setup`, `npm run dev`, `npm test` and `npm run build`.
- Phase 3: expanded the npm workspace to three packages, added local-only worker/WASM CSP rules and native window title status for sandbox self-tests.
- Phase 4: expanded the npm workspace to four packages, made Workspace the first screen, and accepted ADR-0002 for the starter-mission architecture.
- Phase 5: accepted ADR-0003 for in-memory mission registry, generic commands, developer-only unsigned local packs and the TypeScript `pack-cli`.
- Phase 6: accepted ADR-0004 for signed pack delivery with fixed-install config, detached catalog signatures and staged atomic activation.
- Phase 7: accepted ADR-0005 for Rust-owned setup/diagnostic/queue logic, catalog path families, pack metadata and generic app wiring.
- Phase 8: added mentor config to app config, a sixth npm workspace for the local mentor provider, and replaced the Passport skeleton with a real evidence screen.
- Phase 9: added updater config with a development public key and placeholder endpoint, updated the local signed catalog public key, documented release credential names, and recorded full MVP acceptance.
- Documentation: added a rule requiring README phase-by-phase implementation status after every phase and recorded Phases 0-9.
- Phase N0: Part A rules now override older prompts and examples; learner UI, AI providers, local STT, network scope and phase-process rules are recorded as authoritative.
- Phase N3: CI test job now runs `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --locked`; Prettier check covers `tests/**`; regenerated the local development updater keypair (public key only committed) after the previous development private key was lost with the temp directory; `npm audit fix` upgraded transitive `cross-spawn` to 7.1.2 (0 vulnerabilities).

### Removed

- Phase N4: removed the local Ollama mentor. The `packages/mentor` workspace, the app-config `mentor` block, schema mentor types, Rust `MentorConfig`/`MentorDiagnosticConfig` and the Workspace mentor panel are deleted. AI support returns only through approved remote providers.

### Fixed

- Phase 1: installed Node.js 26.13.1 LTS, added the Visual Studio C++ workload, installed WebView2 158.0.4370.33, and completed the prerequisite check with `RESULT: PASS`.
- Phase 2: fixed TypeScript config, ESLint module type, bundled resource path, generated-output lint scope and scaffold icon copy under FIX-0005.
- Phase 3: fixed spike failures, runner lint/typecheck failures, runtime init order, static-copy URLs, build-time rename typing and production worker chunk emission under FIX-0006 through FIX-0010.
- Phase 4: fixed Rust lifetime and scoring arithmetic, Tauri command wiring, typecheck wiring, runner fixture and Pyodide paths, idempotency test counting, test PATH and proof launcher issues under FIX-0011 through FIX-0019.
- Phase 5: fixed cargo PATH recurrence, optional build narrowing, CLI-only ESM import, templated YAML quoting and canonical placeholder validation under FIX-0017 and FIX-0020 through FIX-0023.
- Phase 6: fixed delivery typing, config aliases, unsafe archive paths, stale active pack versions, proof setup and local sandbox starter-file handling under FIX-0026 through FIX-0037.
- Phase 7: fixed compile/typecheck contracts, queue ordering bugs, Setup SSR state, lint/format failures, fixture schema fields, Cargo PATH recurrence and idempotent migrations under FIX-0038 through FIX-0044.
- Phase 8: fixed core compile/trait/redaction failures and mentor regex/Prettier failures under FIX-0045 and FIX-0046.
- Phase 9: fixed catalog formatting, Rust formatting and updater key mismatch failures under FIX-0047 through FIX-0049; reopened and re-closed the Cargo PATH issue under FIX-0043.
- Phase 9 local validation: fixed the `set_path_selection` Tauri argument mismatch under FIX-0050 and verified path save, catalog fetch, pack install, queue load and Workspace load in the built app.
- Phase N1/N2: fixed initial check/test failures under FIX-0055 and nested-route runner asset resolution under FIX-0056.
- Phase N3: closed FIX-0060 (WebView2 select-popup and ListItem-name harness root causes; keyboard selection proof, no app code change), FIX-0061 (missing npm workspace junctions repaired with `npm ci`) and FIX-0062 (e2e smoke test timeout).

### Not built yet

- Live HTTPS delivery with production keys, remote pack releases, remote signed app releases, Windows signing, macOS notarization and remote CI runs remain owner-controlled and are not verified.
- Part B product reference received after N0: workshop blueprint tokens, Rivet mascot files, sidebar/top-bar layout and path/sector availability. None of Part B was implemented in N0.
