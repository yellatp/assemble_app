# Testing

All commands run from `assemble/`. The full suite is one command:

```powershell
npm test
```

It runs every npm workspace (`app`, `core-ui`, `runners`, `schemas`, `pack-cli`, `e2e`) and
`cargo test --locked` for the Rust core and Tauri app. Real output is recorded in
`docs/ACCEPTANCE.md` and, when a change lands, in `docs/fixes/`.

## What is covered

- **Rust core** — scoring (thinking/judgment/practical, critical gates), sub-skill progress and
  next-mission recommendation, document-map answer-file exclusion, pack loading/rendering and
  citation validation, bundled-pack install (solution stripping), profile/target validation,
  queue planning, signed delivery, and the starter pack.
- **Runners** — `buildPythonProjectSource` (data delivery via `assemble_data`), the isolation
  flags, and the Pyodide starter/solution behaviour.
- **pack-cli** — `validate` (schema, citations, scoring weights, hints, private-attribute checks,
  edge-case assertions, skill maps and prerequisite order, `why_right`/`why_wrong`), `verify`
  (starter fails critical tests, solution passes), and catalog publishing (solution stripping).
- **Frontend** — route order, learner setup/onboarding, mission result, and core-ui screens
  (Passport, Workspace, boards).

## Quality gates

```powershell
npm run typecheck
npm run lint
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked
npm run pack:validate ../assemble-packs
npm run pack:verify ../assemble-packs
```

## Content checks

```powershell
node tools/check-tracked.mjs      # missions reference only git-tracked files
node tools/check-availability.mjs # paths.yaml and catalog.yaml agree on offered roles
node tools/check-links.mjs        # Markdown links resolve
```

## Continuous integration

`.github/workflows/` runs the suite on every push and pull request:

- `ci.yml` — `npm test`, typecheck, lint, `cargo fmt`/`clippy` on a Node `[22, 26]` matrix with
  Rust `1.100`, plus installer smoke builds (Windows/macOS).
- `validate.yml` — `pack:validate`, `pack:verify`, tracked-file, availability and link checks.
- `security.yml` — dependency audit and a local secret-pattern scan.
- `release.yml` / `publish.yml` — manual, approval-gated draft release and signed catalog publish.

Workflow YAML cannot be executed locally; it is parsed and prettier-checked, and the underlying
commands are the same ones run locally. Anything not run is recorded as "not verified".
