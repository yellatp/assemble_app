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
