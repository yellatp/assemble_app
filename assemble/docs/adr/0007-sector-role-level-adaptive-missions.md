# ADR-0007: Sector × Role × Level adaptive mission architecture

- Status: Accepted (spec). Runtime substitution and holistic judgment are staged follow-ups.
- Deciders: owner
- Date: 2026-12-17

## Context

Assemble already stores the three dimensions — role (`specialization`), sector
(`requires_sectors` + sector pairing), and level (`experience_band`) — but they do not yet
adapt the *substance* of a task:

1. **Sector is a pairing rule, not a scenario.** `load_content_packs` pairs a mission with a
   sector via capabilities and passes the sector `vocabulary` through, but the mission
   `brief`, dataset, KPIs and constraints are authored once and remain sector-agnostic.
   "Data Analyst + Banking" and "Data Analyst + Healthcare" would currently show the same
   brief and dataset.
2. **Level is a filter, not a scaler.** `plan_queue` drops missions whose `experience_band`
   does not equal the learner's band. A mission is authored for exactly one band; making a
   task harder today means authoring a second mission, not scaling the first.
3. **Scoring is per-mission, not holistic.** `scoring.rs` scores one attempt's
   thinking/judgment/practical. There is no aggregate judgment over the learner's whole
   response set and approach.
4. Attempts are already **unlimited** (no cap exists) — consistent with the requirement to
   let learners solve as many challenges as they want.

## Decision

Extend the mission content model (not the engine) so each mission is a **blueprint** that
carries optional **sector scenarios** and an optional **level configuration**. The runtime
substitutes the sector scenario and applies the level configuration at load/queue time.

- **Blueprint** = the professional competency + simulation type + core steps + evaluation
  (what already exists in `mission.yaml`).
- **Sector scenario** = industry environment, brief, terminology, KPIs, dataset, constraints,
  stakeholders — per `sector_id`.
- **Level configuration** = guidance, ambiguity, autonomy, hint budget, and scoring
  expectations — per band.

This reuses the existing role/sector/level data, scoring, runners, and queue; it does not
create a per-combination curriculum.

## Data contract (proposed optional fields on `mission.yaml`)

Both fields are **optional** and backward-compatible. A mission without them behaves exactly
as it does today (sector-agnostic, single band).

```yaml
sector_scenarios:
  - sector_id: healthcare
    brief: brief.healthcare.md        # optional sector-specific brief override
    terminology: {entity: "patient", event: "visit"}
    kpis: ["no-show rate", "median wait time"]
    constraints: ["HIPAA-adjacent synthetic data", "no PHI"]
    dataset: data/visits.csv
  - sector_id: banking
    brief: brief.banking.md
    terminology: {entity: "account", event: "transaction"}
    kpis: ["transaction failure rate", "reconciliation breaks"]
    constraints: ["double-entry reconciliation", "audit trail required"]
    dataset: data/transactions.csv

level_config:
  entry: {guidance: high, ambiguity: low, autonomy: low, hints: 3}
  practitioner: {guidance: medium, ambiguity: medium, autonomy: medium, hints: 2}
  advanced: {guidance: low, ambiguity: high, autonomy: high, hints: 1}
```

Schema changes: add `sector_scenarios` (array of `{sector_id, brief?, terminology?,
kpis?, constraints?, dataset?}`) and `level_config` (`entry|practitioner|advanced` →
`{guidance, ambiguity, autonomy, hints}`) to `mission.schema.json` and the Rust
`MissionDocument`. Fields are validated by `pack-cli validate`; no migration is required
(mission files are content, not SQL).

## Runtime semantics (staged)

1. **Loader**: when `load_content_packs` pairs a mission with a sector, if a
   `sector_scenario` matches the sector id, use its `brief`/`terminology`/`dataset`/`kpis`/
   `constraints` in the bundle instead of the sector-agnostic defaults.
2. **Queue**: select the `level_config` entry matching the learner's band and attach it to
   the bundle; the workspace uses `guidance`/`ambiguity`/`autonomy` to gate hints and
   instructions, and `hints` as the hint budget.
3. **Scoring**: the deterministic per-mission score stays; add an aggregate **judgment**
   layer (below) that reviews the whole response set, not one attempt.

## Sector authenticity validation

`pack-cli validate` (or a dedicated review gate) must flag a mission when the sector is only
mentioned in the title; the dataset could be reused unchanged in any industry; the problem
has no sector relationship; terminology is wrong; KPIs are inappropriate; constraints are
unrealistic; or the difficulty does not match the level. A healthcare task must not become a
banking task by renaming `patient` → `customer`.

## Holistic judgment (learner evaluation)

Judgment is an aggregate over the learner's whole response set and approach, not a single
answer:

- **Competency coverage** — SQL and a programming language (Python or equivalent) are
  required across nearly every role, plus general "how things work" intuition.
- **Approach quality** — decomposition, ordering, hypothesis-testing, and error recovery.
- **Judgment correction** — the assistant/judge corrects faulty intuition against the
  learner's own responses, acting as a calibrated evaluator rather than a grader of a single
  item.

This is a new evaluation stage that reuses the existing `scoring.rs` per-mission outputs as
inputs; it does not replace them.

## Pilot acceptance

Use **Data Analyst** across Healthcare × Banking × Insurance at Entry/Mid/Senior (9 cells),
then repeat for **Backend Engineer** and **Data Engineer**. Verify: core analytical
competencies stay consistent; sector problems/datasets genuinely differ; difficulty rises
through professional responsibility (not dataset size); simulation formats stay standard;
deliverables are realistic; evaluation matches the task; and all tasks pass the existing
quality gates.

## Consequences

- **Positive**: sector and level genuinely change the experience with one authored blueprint
  per competency; no combinatorial explosion; reuse of scoring/runners/queue.
- **Negative/cost**: loader substitution + level-aware hints + holistic judgment are staged
  engine changes; sector scenario content must be authored authentically (not templated
  renames).
- **Non-goals**: no new simulation category; no per-role×sector×level curriculum; no attempt
  limits; no UI redesign.

## What must NOT happen

- No generic "rename patient to customer" scenario adaptation.
- No forcing every role×sector pair to have identical coverage.
- No increasing dataset size as the only difficulty lever.
- No self-certification of generated content by the generating model.
