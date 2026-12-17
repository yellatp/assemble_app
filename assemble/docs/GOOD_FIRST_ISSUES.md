# Good first issues

Small, self-contained tasks for new contributors. Each lists the files to touch and the
acceptance criteria.

## 1. Add a "Retry mission" button

The mission result screen lets you review work, but there is no one-click way to start a fresh
attempt. `start_attempt` already creates a new attempt once the current one is complete.

- Files: `app/src/screens/MissionResultScreen.tsx`, `app/src/StarterWorkspace.tsx`.
- Done when: a "Retry mission" button appears on the result screen and starts a fresh attempt
  (the first attempt's scores and submissions stay intact).

## 2. Add a `follow_up` prompt per sub-skill

The skill map (`assemble/starter-pack/roles/skill-maps.yaml`) has no transfer check. Add a short
`follow_up` question to each sub-skill and surface it on the Progress screen after a skill is
demonstrated.

- Files: `assemble/starter-pack/roles/skill-maps.yaml`, `crates/assemble-core/src/skills.rs`,
  `app/src/screens/ProgressScreen.tsx`.
- Done when: each sub-skill declares a `follow_up`, and Progress shows it for demonstrated skills.

## 3. Filter skill progress to the active target's role

`get_skill_progress` returns progress for all three roles; the Progress screen shows every map.
Show only the active target's specialization (fall back to all when none is active).

- Files: `app/src-tauri/src/commands.rs`, `app/src/screens/ProgressScreen.tsx`.
- Done when: Progress shows the active role's skill map only, and still works with no active target.

## 4. Add `skills::compute_progress` edge-case tests

The recommender has one test per scenario but no coverage for a skill whose prerequisite is
taught in a later mission, or a mission that teaches a skill before its prerequisite.

- Files: `crates/assemble-core/src/skills.rs` (test module).
- Done when: tests assert the recommender skips a skill until all prerequisites are demonstrated.

## 5. Refresh the stale `assemble/README.md` "Current state"

`assemble/README.md` still describes phase-by-phase history and empty-state routes that no
longer exist. Replace the stale bullets with the current feature list (see the root `README.md`
status table) and prune removed routes.

- Files: `assemble/README.md`.
- Done when: the "Current state" section matches the shipped app, and `tools/check-links.mjs`
  still passes.

## 6. Cap Python output and memory

The Python runner returns output uncapped and Pyodide has no explicit memory limit. A learner
could print a very large string or allocate until the process is killed. Bound the returned
output and add a memory guard.

- Files: `packages/runners/src/index.ts`, `packages/runners/src/workers/python.worker.ts`.
- Done when: a run that returns an oversized string is truncated to a documented limit, and the
  boundary test in `packages/runners/tests/` asserts it.
