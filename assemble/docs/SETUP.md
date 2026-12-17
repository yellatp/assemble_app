# Setup

## Current state

Phase 0 created the repository skeleton and tool checks. Phase 1 installed and verified all required Windows prerequisites with explicit approval. Phase 2 added the Tauri 2 app skeleton, pinned dependencies and lockfiles. Phase 3 added the `runners` workspace, local Pyodide and SQLite WASM assets, Web Worker isolation and local security checks.

Official sources checked on 2026-11-26:

- [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) — Windows needs Microsoft C++ Build Tools with Desktop development with C++ and Microsoft Edge WebView2; macOS desktop development can use Xcode Command Line Tools; Rust and Node.js LTS are required.
- [Node.js releases](https://nodejs.org/en/about/previous-releases) — v26, v24 and v22 are LTS; v25 is EOL.
- [GitHub issue form syntax](https://docs.github.com/en/communities/using-templates-to-encourage-useful-issues-and-pull-requests/syntax-for-issue-forms) — used for the Phase 0 issue templates.
- [Visual Studio command-line parameters](https://learn.microsoft.com/en-us/visualstudio/install/use-command-line-parameters-to-install-visual-studio) — `modify --installPath` is the documented way to add a workload to an existing installation.
- [WebView2 distribution](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution) — runtime presence is detected from the `EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}` `pv` value.
- [Tauri project creation](https://v2.tauri.app/start/create-project/) and [Vite frontend configuration](https://v2.tauri.app/start/frontend/vite/) — used for the React TypeScript scaffold.
- [Calling Rust from the frontend](https://v2.tauri.app/develop/calling-rust/), [configuration files](https://v2.tauri.app/develop/configuration-files/) and [embedded resources](https://v2.tauri.app/develop/resources/) — used for `get_app_config` and the bundled YAML file.
- [Tauri logging plugin](https://v2.tauri.app/plugin/logging/) and [Rust plugin API](https://docs.rs/tauri-plugin-log/2.10.2/tauri_plugin_log/) — used for local logging.
- [GitHub pipeline guide](https://v2.tauri.app/distribute/pipelines/github/) and [GitHub-hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) — used for `ci.yml`.
- [noyalib `from_str`](https://docs.rs/noyalib/latest/noyalib/fn.from_str.html) — used to parse `app.config.yaml`.
- [Tauri window API](https://v2.tauri.app/reference/javascript/api/namespacewindow) — used for `setTitle` self-test status and the `core:window:allow-set-title` capability.
- [Pyodide in Web Workers](https://pyodide.org/en/stable/usage/webworker.html) and [Pyodide with bundlers](https://pyodide.org/en/stable/usage/working-with-bundlers.html) — used for module workers and local asset bundling.
- [SQLite WASM API](https://sqlite.org/wasm/doc/tip/api-index.md) — used for local SQLite WASM initialization and queries.
- [Vite Web Workers](https://vite.dev/guide/features.html#web-workers) — used for statically analyzable worker construction in production builds.
- [GitHub secure use](https://docs.github.com/en/actions/reference/security/secure-use) — used for least-privilege `security.yml`.

## Recorded tool versions

| Check | Result | Version or detail | FIX ID |
| --- | --- | --- | --- |
| Git | FOUND | `git version 2.53.0.windows.2` | — |
| Node.js | FOUND | `v26.13.1` (LTS) | FIX-0002 Closed |
| npm | FOUND | `11.20.0` | — |
| Rust stable through rustup | FOUND | `rustc 1.100.0`, `cargo 1.100.0`, `rustup 1.29.3`, `x86_64-pc-windows-msvc` | FIX-0001 Closed |
| Microsoft C++ Build Tools | FOUND | Installation version `17.14.37516.0` with `Microsoft.VisualStudio.Component.VC.Tools.x86.x64` | FIX-0003 Closed |
| Microsoft Edge WebView2 | FOUND | `158.0.4370.33` | FIX-0004 Closed |
| Xcode Command Line Tools | NOT APPLICABLE | Checked only on macOS; not verified on macOS | — |

Final Phase 1 output: `docs/fixes/logs/FINAL-CHECK-2026-11-26.log`.

## Pinned dependency versions

npm: `react 19.3.1`, `react-dom 19.3.1`, `typescript 6.0.3`, `vite 8.4.0`, `@vitejs/plugin-react 6.3.0`, `vitest 5.1.2`, `@types/react 19.3.3`, `@types/react-dom 19.3.0`, `@types/node 26.6.11`, `@tauri-apps/cli 2.12.6`, `@tauri-apps/api 2.12.5`, `@tauri-apps/plugin-log 2.10.2`, `eslint 10.15.0`, `@eslint/js 10.0.1`, `typescript-eslint 8.74.0`, `eslint-plugin-react-hooks 7.1.1`, `eslint-plugin-react-refresh 0.5.8`, `prettier 3.10.1`, `globals 17.14.0`.

Phase 3 npm additions: `pyodide 314.0.8`, `@sqlite.org/sqlite-wasm 3.54.1-build1`, `vite-plugin-static-copy 4.1.1`. The root workspaces are `app`, `packages/core-ui` and `packages/runners`.

Cargo: `tauri 2.12.7`, `tauri-build 2.7.6`, `tauri-plugin-log 2.10.2`, `noyalib 0.0.64`, `serde 1.0.229`, `log 0.4.35`, `thiserror 2.0.21`.

TypeScript `6.0.3` is pinned because `typescript-eslint 8.74.0` supports TypeScript `<6.1.0`; TypeScript 7 was not used. `serde_yaml` was rejected because the crate is deprecated; `noyalib` is used instead.

## Commands

From `assemble/`:

```powershell
npm run setup
npm run dev
npm test
npm run build
```

The prerequisite check remains available:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/check-tools.ps1
```

On macOS and other Unix shells:

```sh
sh scripts/check-tools.sh
```

Re-run the prerequisite check on each machine before installing project dependencies.

## Install steps completed

Phase 1 approval covered all four Windows prerequisites. All were installed and verified on 2026-11-26.

- Rust: installed with verified `rustup-init.exe` from the official rustup archive; `rustc 1.100.0`, `cargo 1.100.0`, `rustup 1.29.3` verified. See `docs/fixes/logs/FIX-0001-install.log`.
- Node.js: installed with the official 26.13.1 MSI; `v26.13.1` and npm `11.20.0` verified. See `docs/fixes/logs/FIX-0002-install-success.log`.
- Microsoft C++ Build Tools: added `Microsoft.VisualStudio.Workload.VCTools --includeRecommended`; `vswhere` reports `17.14.37516.0`. See `docs/fixes/logs/FIX-0003-modify-success.log`.
- WebView2: installed the Evergreen Runtime 158.0.4370.33. See `docs/fixes/logs/FIX-0004-install-diagnosis.log`.
- macOS Command Line Tools: run `xcode-select --install`; not verified on macOS.

## Backup & restore

Assemble keeps all learner state in one SQLite database (`assemble.sqlite3`) under the app data
directory, with downloaded packs under `packs/`. Backup and restore use a single JSON envelope.

- **Export** — `export_backup` snapshots the database with SQLite's backup API (safe while the
  app is running, and WAL journaling is enabled) and records the installed pack references
  (`id`, `version`, `sha256`).
- **Restore** — `restore_backup` validates the envelope, restores the database transactionally,
  and re-fetches the referenced packs from the signed catalog. Packs are immutable, versioned,
  checksummed content, so they are re-downloaded rather than stored inside the backup.
- **No secrets** — the envelope contains no API keys; those live only in the OS keychain.

To restore a fresh install, open the app and use the backup restore action with the exported
envelope. The app re-downloads the packs and resumes the learner's progress. Back up before
using "Reset all data" in the Profile page, which wipes the database and downloaded packs.
