# app/src-tauri

The Tauri Rust shell from Phase 2, extended in Phase 4 with the starter flow and in Phase 5 with a mission registry.

- `main.rs` starts the Tauri app.
- `lib.rs` registers app state and commands.
- `commands.rs` exposes app config, mission listing, mission opening, developer-local pack loading, attempts, submissions, evidence, hints and drafts backed by `assemble-core`.
- `tauri.conf.json`, capabilities and icons define the local desktop shell.

Developer-local pack loading is rejected in release builds and never records signed or verified state.
