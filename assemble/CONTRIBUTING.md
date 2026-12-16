# Contributing to Assemble

Read [`AGENTS.md`](AGENTS.md) and [`docs/SPEC.md`](docs/SPEC.md) before starting any task. Build only the phase the project owner has approved, then stop and report.

## Setup

Phase 0 does not yet define setup, run, test or build commands. They arrive in Phase 2. Until then:

1. Run the prerequisite check in [`README.md`](README.md).
2. Record missing tools in [`docs/SETUP.md`](docs/SETUP.md) and open a record in `docs/fixes/` for any failed command.
3. Do not install system software without permission.

## Branch names

Use short descriptive branch names with the `feature/<slug>` convention, for example `feature/phase-2-skeleton`. Name the phase or FIX ID in the commit message, for example `fix: complete Phase 0 toolchain checks (FIX-0001)`.

## Tests and records

- Add tests with every feature; run all tests and show the real output.
- Update `docs/BUILD_LOG.md`, `CHANGELOG.md` and `docs/ACCEPTANCE.md` at the end of each phase.
- State the root cause before fixing a failure. Save failed output under `docs/fixes/logs/` before editing code.
- Use Conventional Commits. A fix commit names its FIX ID.

## Pack authoring

Content packs live in `assemble-packs/`. Follow [`../assemble-packs/AGENTS.md`](../assemble-packs/AGENTS.md). Packs are data, use synthetic material only, and reuse modules by dependency instead of duplication.

## Review

After the first public push, changes reach `main` through pull requests with passing CI. A second maintainer approves once one exists. A pull request states what changed, how it was tested and any related FIX or ADR.

Never commit secrets, private keys, accounts, telemetry or unapproved network calls.
