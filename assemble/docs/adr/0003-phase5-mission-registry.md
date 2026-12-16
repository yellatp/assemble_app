# ADR-0003: Phase 5 mission registry and developer local packs

- Status: Accepted
- Date: 2026-11-26
- Phase: 5
- Owner: Project owner
- Related FIX or decision: Phase 5 approval

## Context

Phase 4 loads exactly one bundled starter mission through a single `MissionBundle` held in Tauri app state. Phase 5 requires one authored mission template to render as general, banking and healthcare versions, a Mission Board listing installed mission versions, and developer builds loading unsigned packs from a local folder. These requirements need more than one in-memory mission bundle and change the command boundary used by the webview.

The spec keeps the trusted Rust core as the owner of pack parsing, validation, sanitized views, scoring and storage. It also requires that paths and sectors remain pack data, never app code. Unsigned local packs are allowed only in developer builds, and catalog verification, activation and install state are Phase 6 work.

## Choice

- Keep pack parsing, validation, rendering, answer-key gating, scoring and storage in `assemble-core`.
- Replace the single app-state bundle with an in-memory registry of validated mission bundles keyed by mission identity, sector identity and version.
- Add generic core views for sanitized mission summaries and sanitized mission views. The webview receives no answer keys, scoring points, reference answers or solution files.
- Add generic Tauri commands to list missions, open a selected mission and load developer-local unsigned packs. Mission-specific attempt commands resolve the bundle from the selected mission or stored attempt.
- Keep the Mission Board basic: list loaded mission versions and open one. Queue rules, path selection and diagnostic flow remain Phase 7.
- Render one sector-neutral mission template with vocabulary from sector packs. Substitution must preserve line numbers used by citations, and rendered files are revalidated before exposure.
- Gate developer-local loading with `cfg!(debug_assertions)`. Release builds reject it. Local unsigned bundles replace only the local-pack part of the in-memory registry, are never marked verified/signed, and are discarded on restart unless loaded again.
- Do not add a database migration in Phase 5. Existing attempt columns already record mission version and sector; install state with signatures stays Phase 6.
- Implement `pack-cli` in TypeScript/Node as an npm workspace. It uses shared schemas and the same Pyodide project harness as the app, with pinned `yaml` and Ajv 2020 dependencies.
- Add a content validation workflow to `assemble-packs` that runs `pack-cli validate` and `pack-cli verify`; remote execution stays not verified until a remote exists.

Alternatives considered:

- Keep one hardcoded bundle and duplicate the mission three times: rejected because the spec requires one template with no copied logic.
- Let the webview read raw packs directly: rejected because it breaks the Rust trust boundary and answer-key gating.
- Persist installed packs with a new migration now: rejected because signed catalog verification and activation belong to Phase 6.
- Use a host Python process for `pack-cli verify`: rejected because it would not use the same runtime as the app.
- Add filesystem and dialog plugins for local pack selection: rejected as unnecessary; the developer command accepts a local path string.

## Consequences

- The app can open every loaded mission version without naming a path or sector in app code.
- Mission Board state is session-local until Phase 6 adds install state and Phase 7 adds the queue.
- Developer builds can test authored packs before release signing; release builds remain unable to load unsigned local packs.
- The command boundary changes, so TypeScript wrappers, Rust tests and UI tests must be updated together.
- Pack validation and app loading must share the same safety rules: safe relative paths, YAML parse errors, capability checks, citation checks and score-weight checks.
- Full proof requires `npm test`, `npm run build`, dev and release launch checks, and opening all three rendered versions in the app.

## Approval

Accepted by the project owner on 2026-11-26 with these defaults: neutral general vocabulary and datasets, empty `domain.sde` dependencies, the small `diagnostic.yaml` schema, the recommended schema/validation rules, and the sibling workspace layout for content validation.
