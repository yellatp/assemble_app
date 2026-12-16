# Testing

## Phase 0

No application tests exist because no application code has been added. The Phase 0 command is a prerequisite check, not a product test. Its real output is in `docs/ACCEPTANCE.md`.

Commands for setup, run, test and build are added in Phase 2. From that point:

- Every feature ships with tests.
- All tests are run with the single documented test command and the real output is recorded in `docs/ACCEPTANCE.md`.
- A failed command opens or reopens a record under `docs/fixes/` before code is changed.
- Tests are never deleted or weakened to make a check pass.

## Planned coverage

The spec's MVP acceptance checklist in `docs/SPEC.md` is the source of truth. It includes sandbox isolation, time limits, pack verification failures, queue composition, scoring thresholds, persistence, passport export and validator rejection cases.

Nothing in this list has been run yet.
