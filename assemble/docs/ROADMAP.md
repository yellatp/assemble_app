# Roadmap

Phase order from `SPEC.md`. Phases 0 through 9 are complete in the workspace; none of the work is committed because no commit was requested.

| Phase | Result | Status |
| --- | --- | --- |
| 0 Project setup | Folder tree, two Git repositories, rules file, tool check | Complete |
| 1 Blueprint review | Answered questions and an approved plan | Complete |
| 2 App skeleton | An empty app window opens | Complete |
| 3 Sandboxed runners | Isolation tests pass | Complete |
| 4 Starter mission | One mission playable offline | Complete |
| 5 Content packs | First sector mission in three versions | Complete |
| 6 Pack delivery | A path downloads and verifies | Complete |
| 7 Path setup and queue | Learner chooses a path and sectors | Complete |
| 8 Passport, backup, mentor | Evidence exports, backup/restore, diagnostics and local mentor | Complete |
| 9 Content and release | Two more missions, bridge mission, signed updater, draft-release workflow, credentials and acceptance results | Complete locally; remote release not verified |

The MVP *content* is still SDE Backend (Entry, Banking/Healthcare). As of N8 the role/sector catalog is expanded to **14 path families, 25 roles and 33 sectors** with per-role/per-sector AI guidance, so any role and sector is selectable — content packs for the non-backend roles are still to be authored (next phases).

## Post-MVP phases

| Phase | Result | Status |
| --- | --- | --- |
| N0–N3 | Part A alignment, learner shell, local profile/targets | Complete |
| N4 | Removed the local Ollama mentor | Complete |
| N5 | Document-intelligence layer (D1–D4): SQLite catalog, document map, ASCII diagrams, remote AI + keychain BYOK | Complete |
| N6 | Blueprint Workbench UI system (paper, ink, hard edges, dot-matrix logo) | Complete |
| N7 | Bounded blueprint sheet layout, full BYOK providers, AI settings page | Complete |
| N8 | Role catalog expansion (14 families / 25 roles / 33 sectors) + per-role/sector AI guidance | Complete |
| N9 | Phase 2 content — ML Engineer pack (`ai.ml-engineer`) with diagnostic + 2 missions (`fitting-a-constant`, `fitting-a-line`) | Complete |
| N10 | Phase 3 delivery — `paths.yaml` to 14 families (`sde` + `ai` available); publish/sign + git-fetch pending | In progress |

## Future directions (planned, not started)

1. **Voice-first AI** — speak to the assistant; use local speech-to-text to transcribe, then feed the AI so it explains the concepts behind the current implementation/problem. Reuses the existing AI guidance system (role/sector prompts) and the SPEC's local-STT requirement.
2. **AI-powered editing** — integrate an open-source AI coding assistant (e.g. Cline or similar) for code/text editing in the mission workspace, replacing the current plain editor with an AI-assisted one.
3. **Role content packs** (Phase 2) and **git/remote fetch delivery** (Phase 3) for all 25 roles and 33 sectors.
