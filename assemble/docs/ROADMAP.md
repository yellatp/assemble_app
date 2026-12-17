# Roadmap

This reflects the current app, not the original phase plan (which is preserved in the git
history and `docs/fixes/`). See the root `README.md` "Feature status" table for the working /
partial / planned split.

## Working

- Tauri 2 + React 19 + Rust desktop app (Windows installers; macOS/Linux on the roadmap).
- Role onboarding for Data Analyst, Data Scientist and ML Engineer (entry level), with offline
  bundled packs.
- The seven-step mission flow with synthetic datasets and planted flaws.
- Sandboxed Python/SQL runners (Pyodide + SQLite WASM) with no network/host-file/Tauri access.
- Signed pack delivery (Ed25519 + SHA-256) and offline bundled install.
- Understanding-based scoring (thinking/judgment/practical), sub-skill progress and next-mission
  recommendation, and a Passport with export.
- Bring-your-own-key AI mentor (hints + rubric feedback) with a send preview and answer-free
  document context.
- Document intelligence layer.

## Partial

- **AI mentor** — works with a user-supplied key; live provider calls are not yet verified
  against real endpoints.
- **Public GitHub releases** — the draft-release workflow exists but needs the owner's signing
  keys and release URL.

## Planned (not started)

1. **Mock interviews** — practise answering role/sector questions.
2. **Voice-first AI** — local speech-to-text feeding the assistant.
3. **AI-assisted editing** — an open-source AI coding assistant in the mission workspace.
4. **More roles and content packs** — beyond the three offered roles and 17 missions.
5. **Runtime hardening** — a memory limit and an output-size cap for the Python sandbox.
6. **Retry and follow-up UX** — a one-click retry and per-skill transfer follow-ups
   (tracked in `docs/GOOD_FIRST_ISSUES.md`).

## Known limitations

- The Python sandbox has no explicit memory limit and returns output uncapped (see planned #5).
- Live AI calls and GitHub Actions releases remain "not verified" until a key and signing
  credentials are provided.
