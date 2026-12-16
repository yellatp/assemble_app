# runners

Sandboxed Python and SQL runners from Phase 3, with the Phase 4 Python project harness used by the starter proof.

- `runPython` and `runSql` run learner code in module Web Workers with timeouts and termination.
- `runPythonProject` builds a temporary in-memory Python project, runs its tests and returns structured checks for the current starter and reference solution.
- `runSelfTest` checks worker isolation, blocked network APIs, blocked host files, blocked Tauri commands, offline Python `sqlite3`, offline SQLite WASM and SQLite worker isolation.
- Pyodide and SQLite WASM assets are loaded from the app's local bundle, not from a remote source.
