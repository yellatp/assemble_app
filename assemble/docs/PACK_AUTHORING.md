# Pack authoring

Content packs live in `assemble-packs/`. Phase 0 created no packs; Phase 5 authors the first content.

## Required fields

Every pack has a `pack.yaml` with `id`, `type`, `version`, `min_app_version` and `dependencies`.

MVP types and IDs:

| Type | MVP pack ID |
| --- | --- |
| foundation | `foundation.software` |
| domain | `domain.sde` |
| specialization | `sde.backend` |
| sector | `general`, `banking`, `healthcare` |
| bridge | `bridge.banking-healthcare` |

## Composition rules

- A mission template declares `requires_capabilities`.
- A sector pack declares `provides`, vocabulary, datasets and constraints.
- A mission is offered only when its required capabilities are met.
- Foundation drills stay sector-neutral.
- Reuse modules by dependency, never by duplication.
- No app code names a path or sector.

## Safety

- All data is synthetic.
- Packs contain no language runtime.
- Starter files and tests run only in the app sandbox.
- Published packs are verified against the signed catalog before activation.
- Line endings are LF.
- Never commit a private key or secret.

Validation and verification arrive with `pack-cli` in Phase 5. Nothing is verified yet.

## Data missions

A mission can ship synthetic data files with its build. Declare them under `build.data`:

```yaml
build:
  runtime: sql            # runs through Python's sqlite3 in the sandbox
  starter: src/
  solution: solution/
  time_limit_seconds: 10
  data:
    - {id: claims, file: data/claims.csv}
    - {id: claims-seed, file: data/claims.sql}
  tests:
    - {id: claim-summary, name: "Claim summary matches the dataset", file: tests/test_summary.py, critical: true}
```

- `data[].file` must end in `.csv` or `.sql`.
- CSV files are exposed to learner code as `assemble_data.rows(id)` (a list of dicts).
- SQL seed files are loaded into `assemble_data.connection()` (an in-memory `sqlite3`
  connection with `Row` rows). Host file access stays blocked.
- Data files are also shown in the evidence pane; CSV files render as tables.
- `runtime: sql` missions run through Python's `sqlite3` (no separate SQL engine yet).
- `tests[].name` is the human-readable label shown to the learner; `id` stays the stable key.
- Data must be synthetic and deterministic — no real customer, patient, or claim information.

## Role availability

Only roles with published content are offered. Two files declare availability and must agree:

- `assemble/starter-pack/roles/catalog.yaml` — the bundled role picker (family + specialization `available`).
- `assemble-packs/paths.yaml` — the delivery catalog (`availability: available|coming_later`).

`tools/check-availability.mjs` fails CI when these two sources disagree. When adding a role,
set its family + specialization `available: true` in `catalog.yaml`, add the matching
`path_families` entry + specialization pack in `assemble-packs`, and run the check.

The app bundles the available role packs plus the `general` sector as `bundled-packs`
resources, so first run installs missions offline without a catalog server.
