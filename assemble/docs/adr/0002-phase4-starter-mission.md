# ADR-0002: Phase 4 starter mission architecture

- Status: Accepted
- Date: 2026-11-26
- Phase: 4
- Owner: Project owner
- Related FIX or decision: FIX-0011 through FIX-0019

## Context

Phase 4 needs one offline starter mission, typed pack and mission schemas, SQLite progress that survives restart, a three-pane Workspace, seven mission steps, requestable evidence, line citations, autosave, hints, scoring, and answer-key gating. The MVP must remain local-first, offline after install, and must not expose hidden answer keys to the webview before the matching step is submitted.

## Choice

- Add `packages/schemas` as an npm workspace with TypeScript types and JSON schema files for packs, missions and app config.
- Keep the runtime pack loader, answer-key gating, scoring and SQLite storage in `crates/assemble-core`.
- Bundle `starter-pack/` as a Tauri resource and resolve it with `BaseDirectory::Resource`, with a developer-build fallback path.
- Expose mission and attempt operations through explicit Tauri commands; the webview receives only sanitized `MissionView` JSON.
- Reveal answer keys only from `submit_step`, using the submitted step identity as the gate.
- Drive the first screen with a real `StarterWorkspace` and run a real offline starter proof through the same Rust scoring path.

Alternatives considered:

- JSON schemas and validation only in the webview: rejected because core needs the same contracts before exposing mission data.
- Storing progress in browser localStorage: rejected because the spec requires a learner database with migrations and restart survival.
- Bundling answer keys in frontend state: rejected because it violates the reveal rule.
- Computing the starter proof from mocked scores: rejected because the spec requires real tests and real scoring.

## Consequences

- The trusted Rust core owns pack parsing, validation, storage and scoring.
- The webview owns presentation and learner interaction; it cannot read hidden answer keys from bundled mission files directly.
- `pack-cli` in Phase 5 can share the `schemas` contracts.
- SQLite requires a pinned bundled build and a migration path.
- Every Phase 4 command and type boundary must be covered by Rust tests, TypeScript typecheck and app-level proof runs.

## Approval

Accepted by the project owner on 2026-11-26.
