# AGENTS — assemble-packs/ (content boundary)

The root `AGENTS.md` is the router — read that first. This file only adds pack-authoring specifics.
Packs are data only; runtimes ship in the app.

## Pack manifest schema

Every pack has `pack.yaml` with `id`, `type`, `version`, `min_app_version`, `dependencies`, and
optional `display_name`, `neutral`, `provides`. Types: `foundation`, `domain`, `specialization`,
`sector`, `bridge`, `starter`.

## Versioning

- SemVer `x.y.z`; dependencies use `^x.y` ranges.
- Bump a pack's version when its content changes; the signed catalog pins exact `sha256` + `size_bytes`.

## Mission template

`mission.yaml` declares `kind` (`standard`/`bridge`/`starter`/`transfer`/`capstone`),
`simulation_type` (`build`/`debug`/`analyze`/`design`/`respond`), `experience_band`, `competencies`,
and optional `sector_scenarios` + `level_config` (see `../assemble/docs/adr/0007-*.md`). Data missions
add `build.data` and may set `runtime: sql`.

## Signing & verification workflow

1. `pack-cli validate` — schema + structural checks.
2. `pack-cli verify` — runs missions (starter fails, solution passes).
3. `pack-cli publish <src> <out> --base-url <url>` — builds catalog + Ed25519 signature.

Published packs omit `solution/` and the `build.solution` field. Keep LF line endings so citations
and checksums match across platforms.
