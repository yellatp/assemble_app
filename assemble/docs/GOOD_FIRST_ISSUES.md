# Good first issues

Small, self-contained tasks for new contributors. Each lists the files to touch and the
acceptance criteria.

## 1. Add a Python memory guard

The Python runner bounds output (see `MAX_RAW_OUTPUT` and `MAX_CHECK_OUTPUT`), but Pyodide has no
explicit memory limit. A learner could allocate until the process is killed. Add a documented
memory guard or a graceful failure path.

- Files: `packages/runners/src/index.ts`, `packages/runners/src/workers/python.worker.ts`.
- Done when: an allocation that exceeds a documented limit fails cleanly instead of killing the
  worker, and a boundary test in `packages/runners/tests/` asserts it.

## 2. Add a boundary test for the sandbox probes

The sandbox isolation probes (network, host files, Tauri, infinite loop) run in the app's Web
Worker via `runSelfTest`, but they are not covered by a unit test. Extract the probe logic so a
vitest can assert each boundary.

- Files: `packages/runners/src/workers/python.worker.ts`, `packages/runners/tests/`.
- Done when: a test asserts `pyfetch` fails, `open` is denied, and `js.__TAURI__` is absent.

## 3. Prune dead references to removed routes and features

`docs/` and the app READMEs were refreshed, but some historical files may still mention removed
routes (`Interview Studio`, `History`) or the old Rivet/Ollama mentor. Sweep the tracked docs and
remove stale claims while keeping `CHANGELOG.md` and `ACCEPTANCE.md` as history.

- Files: `assemble/docs/`, `assemble/app/`.
- Done when: `tools/check-links.mjs` passes and no tracked doc claims a removed feature is current.
