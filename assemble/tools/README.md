# tools

Developer tooling: `pack-cli/` (the pack authoring CLI) and the `.mjs` check/generation scripts.
The generated code index in `docs/index/` is the single source for file paths and symbols — use it
instead of hand-listing files (`rg` the `symbols.jsonl` and `files.jsonl`).

## pack-cli/ (TypeScript)

- `validate` — schema + structural checks (citations, hints, scoring, skills, `why_right`/`why_wrong`).
- `verify` — runs each mission: starter fails critical tests, solution passes.
- `publish` — builds the signed catalog; strips `solution/`.
- `sign` — Ed25519-signs a catalog file.

## Check scripts (.mjs) — what each enforces and when to run

| Script | Enforces | Run when |
| --- | --- | --- |
| `check-links.mjs` | Markdown relative links resolve | editing docs |
| `check-tracked.mjs` | mission/pack refs are git-tracked | authoring missions |
| `check-availability.mjs` | `catalog.yaml` ↔ `paths.yaml` agree on offered roles | adding a role |
| `check-app-version.mjs` | app version agrees across manifests | bumping the version |
| `check-contrast.mjs` | WCAG AA contrast | changing CSS |
| `gen-code-index.mjs` | regenerates `docs/index/` | `npm run docs:index` after any source/doc change |
| `check-code-index.mjs` | index fresh + cited paths + coverage + mission files | `npm run docs:check` (CI in `validate.yml`) |

All are run from the repo root (`node assemble/tools/<script>.mjs`) or via `npm run` in `assemble/`.

## Signing/release (.mjs)

- `setup-signing.mjs` — generates a local updater key + gitignored config for forks (`npm run setup:signing`).
- `tauri-release.mjs` — release-build wrapper that merges the local signing config (`tauri:build:release`).

All checks are deterministic and dependency-free (Node builtins + the `yaml` package already used here).
