# Author a data mission in 15 minutes

This walks one Data Analyst-style mission from copy to `pack:verify ok`. It assumes you have the
workspace cloned and `npm run setup` done (see `TESTING.md`).

## 1. Copy the template (1 min)

```
cp -r assemble/tools/mission-template assemble-packs/specializations/data-analyst/missions/my-mission
```

The template folder has every file a mission needs. Replace `my-mission` with a kebab-case id.

## 2. Write `mission.yaml` (4 min)

Set `id`, `title`, `simulation_type` (`build|debug|analyze|design|respond`), `sequence`, `skills`
(from `assemble/starter-pack/roles/skill-maps.yaml`), and the `investigate` root causes and
`decide` options. Every wrong root cause/option needs `why_wrong`; the correct one and the best
option need `why_right`.

## 3. Write `brief.md`, `hints.md`, `reference.md` (3 min)

- `brief.md` names the business question, the audience, and the constraints.
- `hints.md` has exactly three levels: `## Hint 1`, `## Hint 2`, `## Hint 3`.
- `reference.md` is the withheld answer (never shown to the learner or the AI).

## 4. Write `src/service.py` and `solution/service.py` (3 min)

The starter raises `NotImplementedError`; the solution actually works and loads data with
`assemble_data.rows("data")` (CSV) or `assemble_data.connection()` (SQL seed).

## 5. Write `tests/test_*.py` (2 min)

One `run()` that asserts behaviour with at least two `assert`s and an edge case. A hard-coded
answer must fail.

## 6. Generate the data (1 min)

```
cd assemble-packs/specializations/data-analyst/missions/my-mission/data
node generate.mjs
```

The template generator uses a fixed seed (mulberry32) so every regeneration is byte-identical.

## 7. Validate and verify (1 min)

```
cd assemble
npm run pack:validate ../assemble-packs
npm run pack:verify ../assemble-packs
```

`validate` checks schema, citations, scoring, hints, skills/prerequisites and `why_right`/`why_wrong`.
`verify` runs the starter (must fail critical tests) and the solution (must pass).

That is the whole loop. See `PACK_AUTHORING.md` and `MISSION_QUALITY.md` for the full standard.
