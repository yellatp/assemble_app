# Contributing to Assemble

Assemble is a privacy-conscious desktop app that turns learners into professionals through
realistic, role × sector × level missions. Content lives in two places, and both are
contributed without touching the app.

## 1. Add or activate a role

Roles are defined in `assemble/starter-pack/roles/`.

1. Create a role file `assemble/starter-pack/roles/<family>-<role>.yaml`:

   ```yaml
   role_id: analytics.data-analyst
   family: analytics
   title: Data Analyst
   bands: [entry, practitioner, advanced]
   sectors_with_missions: []
   guidance: "You are mentoring a learner toward the Data Analyst role. Coach them to think, judge and analyze like a Data Analyst — never just recall answers."
   skills:
     - {id: sql, label: "SQL", weight: 30}
     - {id: visualization, label: "Visualization", weight: 25}
     - {id: statistics, label: "Statistics", weight: 25}
     - {id: communication, label: "Communication", weight: 20}
   ```

   Rules: `role_id` must equal the catalog id; `family` must be an existing family; skill
   weights must sum to 100; `bands` are `entry | practitioner | advanced`.

2. Register it in `assemble/starter-pack/roles/catalog.yaml`:

   ```yaml
   - id: analytics.data-analyst
     family_id: analytics
     title: Data Analyst
     available: true          # false keeps it as an inactive extension
     role_file: analytics-data-analyst.yaml
   ```

   Keep a role `available: false` (with its role file) to ship it as a planned extension.

## 2. Author a mission

Missions live under `assemble-packs/specializations/<pack>/missions/<mission>/`:

```
<mission>/
  mission.yaml      # blueprint: competency, simulation type, steps, scoring
  brief.md          # learner instructions
  hints.md          # progressive hints
  reference.md      # withheld reference answer
  src/service.py    # starter stub (raises NotImplementedError)
  solution/service.py  # withheld reference solution (solution/src/service.py is also accepted)
  tests/test_*.py   # each defines run() with assertions
```

`mission.yaml` essentials:

```yaml
id: analytics.data-analyst.debug-duplicate-join
version: 1.0.0
kind: standard
simulation_type: debug             # build | debug | analyze | design | respond
experience_band: entry             # entry | practitioner | advanced
sequence: 1
requires_sectors: []
specialization: analytics.data-analyst
requires_capabilities: []
competencies: [sql]
skills: [da.sql.select, da.sql.aggregate, da.sql.join]
title: "Debug a doubled revenue total"
brief: brief.md
reference_answer: reference.md
hints: hints.md
evidence: [evidence/revenue_query.sql, evidence/joined_sample.csv]
# ... investigate / decide / build / defend / reflect / scoring sections ...
```

Optional adaptation fields (see `docs/adr/0007-sector-role-level-adaptive-missions.md`):

```yaml
sector_scenarios:                 # make one blueprint genuinely differ per sector
  - sector_id: healthcare
    brief: brief.healthcare.md
    terminology: {entity: "patient"}
    kpis: ["no-show rate"]
    dataset: data/visits.csv
level_config:                     # scale difficulty without duplicating missions
  entry: {hints: 3, guidance: high}
  practitioner: {hints: 2, guidance: medium}
  advanced: {hints: 1, guidance: low}
```

Simulation types are fixed: **BUILD, DEBUG, ANALYZE, DESIGN, RESPOND**. Use only the ones
that genuinely assess the role's competencies. Never rename a sector in the title to fake
adaptation — the dataset, KPIs, constraints and decisions must genuinely differ.

## 3. Validate

From `assemble/`:

```powershell
npm run pack:validate ../assemble-packs   # schema + structural checks
npm run pack:verify ../assemble-packs      # runs missions: starter fails, solution passes
```

`verify` runs every mission's tests against the solution — it must pass. The `solution/`
directory is withheld from published packs automatically.

## 4. Quality bar

A task is accepted only when it is role-relevant, competency-aligned, technically correct,
difficulty-appropriate, and has a verifiable outcome (passing tests). Don't contribute
generated content that has not been run through `validate` + `verify`.

## 5. Sector authenticity

A healthcare task must not become a banking task by changing `patient` to `customer`. The
business problem, data model, constraints and expected decisions must differ. Prefer a few
authentic scenarios over artificial completeness.
