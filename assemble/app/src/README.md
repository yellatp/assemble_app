# app/src

Frontend shell (React 19 + TypeScript + Vite). The full file/export list is in
`docs/index/symbols.jsonl` — query it, don't hand-list.

## Root-level files

- `main.tsx` — mount point.
- `App.tsx` — learner shell (route state lives here; there is no URL router).
- `routes.tsx` — route table (`activeRouteId`).
- `config.ts` — wraps the Rust `get_app_config` command.
- `mission-api.ts` — Tauri wrappers for missions, attempts, submissions, hints, evidence, profile/targets.
- `ai-api.ts` — Tauri wrappers for AI config, hints, rubric (`assess_text`).
- `document-api.ts` — Tauri wrappers for the document index.
- `update-api.ts` — `checkForAppUpdate()` (About → Check for updates).
- `python-files.ts` — Pyodide runner file helpers.
- `readiness.ts` — skill readiness computation for the Progress screen.
- `logging.ts` — forwards console output to the Tauri log plugin.
- `theme.ts`, `tokens.css`, `styles.css` — design tokens and sheet layout.
- `StarterWorkspace.tsx` — `MissionWorkspace` (three-pane seven-step flow).
- `StarterProof.tsx`, `RunnerSpike.tsx` — offline proof + sandbox self-tests (diagnostics only).

## Subdirectories

- `screens/` — the active learner screens (Learner, Missions, Progress, Passport, AiSettings, Diagnostics, Docs).
- `components/` — shared UI (logo, mascot, captions, footer).

Business rules stay in Rust (`crates/assemble-core`); these files only display and collect input.
