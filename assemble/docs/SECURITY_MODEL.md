# Security model

This document describes the security model of the current application (Tauri 2, React 19,
TypeScript, Rust core, Pyodide/SQLite WASM runners, SQLite storage). It replaces the earlier
phase-0 placeholder.

## Hard rules

1. **Learner code is sandboxed.** Python runs inside a Pyodide Web Worker. The sandbox blocks
   host file access (`open`, `io.open`, `os.open` are replaced with a denial), removes network
   APIs (`fetch`, `XMLHttpRequest`, `WebSocket`), exposes no Tauri commands, and enforces a per-run
   time limit with infinite-loop termination. SQL runs through the same worker via Python's
   `sqlite3` (in-memory) or the SQLite WASM worker.
2. **Packs are data, verified before activation.** Every pack is checked against the signed
   catalog (Ed25519 signature), its SHA-256, its size, app-version requirements, dependency
   ranges, and safe ZIP paths (no symlinks or path traversal) before it is unpacked.
3. **No accounts, no telemetry.** Network use is limited to user-initiated catalog checks, pack
   downloads, app updates, and the learner's own remote AI calls.
4. **No local AI model.** AI runs only through remote providers with a user-supplied key stored
   in the OS keychain. The assistant receives only whitelisted context plus a structural document
   map — never the answer key, reference answer, hints, or solution — and never changes a score.
5. **Synthetic data only.** Missions ship deterministic synthetic datasets; no real patient,
   customer, or financial records.
6. **Logs stay local.** A user may optionally export a diagnostics file to share.

## Trust boundaries

- **Untrusted inputs:** packs, catalog and bundle downloads, learner code, and remote AI responses.
- **The Rust core** owns file access, storage, scoring, and permissions.
- **The webview** renders content and captures learner work; it does not own learner data files.
- **Pack files** are read-only after activation; the answer (`solution/`, `reference_answer`,
  `hints.md`) is stripped from published packs and excluded from the document index.
- **Only the storage module** writes learner data (SQLite with WAL journaling).

## Key controls

- **Sandbox isolation** (`packages/runners`): `blockWorkerNetwork` removes network APIs and Tauri
  globals; `sandboxSetup` blocks file `open`; the starter-proof and self-tests verify these.
- **Signed delivery** (`crates/assemble-core/src/packs/verify.rs`, `install.rs`): detached Ed25519
  catalog signature, per-pack SHA-256, archive and unpack size limits, and safe-unpack checks.
- **Key storage** (`commands.rs`): AI API keys live in the OS keychain, never on disk or in logs.
- **Document intelligence** (`crates/assemble-core/src/docs.rs`): the AI document map excludes
  `reference.md`, `hints.md`, and `solution/`/`reference/` directories.
- **Data delivery** (`crates/assemble-core/src/packs/load.rs`): `build.data` ships CSV/SQL seeds to
  the sandbox in memory; host file access stays blocked.

## Reporting a vulnerability

See [`SECURITY.md`](../../SECURITY.md) for how to report.
