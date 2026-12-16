# ADR-0001: TypeScript pack-cli with shared runners

- Status: Accepted
- Date: 2026-11-26
- Phase: 1

## Context

`SPEC.md` leaves the `tools/pack-cli/` language open. The module table allows `pack-cli` to depend on `schemas` and `core: packs`, but Phase 5 requires pack verification to use the same runtime as the app. Implementing execution and scoring twice would risk different results between authoring and learning.

## Decision

Implement `tools/pack-cli/` in TypeScript/Node. It may depend on `schemas` and `runners`. Catalog, signing and installation operations invoke the Rust core in Phase 6, so `core: packs` remains the owner of catalog and signature state. The module boundary is amended to allow `pack-cli -> runners`.

## Consequences

- Pack verification uses the same Pyodide, SQLite WASM and scoring contracts as the app.
- Schemas are shared instead of duplicated.
- Node is a maintainer dependency for pack authoring; learners still install GitHub Releases artifacts only.
- A thin process boundary to the Rust core is required for Phase 6 catalog/signing work.
- Rust remains the single owner of catalog data, signatures and installed-pack state.

## Alternatives

- Rust CLI without `runners`: rejected because it would duplicate the learner runtime.
- Rust CLI with a runner bridge: rejected as more complex than a TypeScript CLI that imports the runner code directly.
