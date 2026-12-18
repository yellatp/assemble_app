# Assemble — Curriculum & Simulation Quality Redesign

Status: **Accepted design.** Phase 2 (simplification) applied; Phases 3–5 are spec + plan.
This file is the working blueprint for content and task architecture. It does not replace
`SPEC.md` (product), `ARCHITECTURE.md` (code), or `ROADMAP.md` (sequencing).

---

## Phase 1 — Audit

### What exists today (verified in code)

| System | Location | What it does |
| --- | --- | --- |
| Role catalog | `starter-pack/roles/catalog.yaml` + `roles/*.yaml` | 16 families, 32 roles (3 available: Data Analyst, Data Scientist, ML Engineer); each role has bands, skill weights (sum 100), `sectors_with_missions`, and AI `guidance` |
| Sectors | `starter-pack/roles/sectors.yaml` + `domain-groups.yaml` | 33 sector ids grouped into 6 domain groups; each has id, title, available, and AI `guidance` |
| Missions | `assemble-packs/specializations/<role>/missions/*/mission.yaml` | Static, authored missions with `kind` (`standard`/`bridge`/`starter`/`transfer`/`capstone`), 7-step structure, scoring weights |
| Mission schema | `packages/schemas/json/mission.schema.json` | JSON-schema contract; `additionalProperties: false` |
| Mission loader | `crates/assemble-core/src/packs/load.rs` | `MissionDocument`, `MissionKind`, `MissionBundle`, `MissionKey`; pairs missions to sectors via capabilities |
| Queue planning | `crates/assemble-core/src/queue.rs` | `build_setup`, `validate_selection`, `selection_pack_ids`, `plan_queue` |
| Scoring | `crates/assemble-core/src/scoring.rs` | Deterministic 3-dimension model: thinking (citations + root cause), judgment (decision + defense + reflect checklists), practical (build tests) |
| Execution | `packages/runners/` | Sandboxed Pyodide (Python) + SQLite WASM in Web Workers |
| Validation | `tools/pack-cli/` (`validate`, `verify`, `publish`) | Structural schema validation + deterministic run (starter fails, solution passes) + Ed25519 signing |
| Delivery | `crates/assemble-core/src/packs/{install,verify,catalog}.rs` | Signed catalog, checksum/signature verification, atomic install, offline bundle import |

### Key finding — there is no "from-scratch LLM task generator"

Tasks are **authored** as static `mission.yaml` files, not invented by an LLM at runtime.
This is already the correct posture for requirement 5 ("stop generating tasks from scratch").
The redesign therefore formalises what partially exists: typed simulations, reusable
blueprints, blueprint/instance separation, and a quality gate — rather than replacing a
broken generator.

### What must be preserved

- **Authored missions** (below), learner attempts, scores, evidence, and SQLite migrations — untouched.
- **Deterministic scoring** (`scoring.rs`) and the `investigate → decide → build → defend → reflect` runtime — reused, not replaced.
- **`pack-cli validate` / `verify`** — become the deterministic half of the quality gate.
- **Pyodide + SQLite WASM runners** — the execution substrate for all simulation types.
- **Signed delivery + offline bundle import** — unchanged.
- **Inactive roles** and their role files — kept for future activation, never deleted.

---

## Phase 2 — Simplification

### 2.1 Sixteen-role scope (PLANNED — only 3 are available)

> `catalog.yaml` is authoritative: only 3 roles are `available: true` (`ai.ml-engineer`,
> `analytics.data-analyst`, `data-science.data-scientist`); the rest remain planned
> (`available: false`).

Planned scope at the time of this design (15 listed by the owner + `gtm.gtm-engineer`):

- **SDE/SWE**: Frontend, Backend, Full Stack, Software Engineer
- **AI**: AI Engineer, Machine Learning Engineer
- **Analytics**: Data Analyst, Business Analyst
- **Data Engineering**: Data Engineer, Analytics Engineer
- **Cloud & DevOps**: Cloud Engineer, DevOps Engineer
- **Cybersecurity**: Security Engineer
- **QA**: QA Engineer
- **GTM**: GTM Engineer

> Owner note: the brief says "16 roles" but lists 15. The 16th is **unconfirmed** —
> likely candidate: `cloud-devops.sre` (Site Reliability Engineer). All other roles remain
> `available: false` (inactive extensions) in `catalog.yaml`.

Inactive (kept as planned extensions): Mobile, API, LLM, AI Agent, Computer Vision,
BI Analyst, Data Scientist, Applied Scientist, SRE, AppSec, Automation Test, Tech Sales
(3), GTM Analyst, GTM Strategist.

### 2.2 Six domain groups (applied)

`starter-pack/roles/domain-groups.yaml` maps the 33 sector ids into six groups:

| Group | Sector ids |
| --- | --- |
| Technology | technology-software, cybersecurity |
| Finance | banking, financial-services, fintech, investment-capital-markets, insurance, crypto-blockchain |
| Healthcare & Life Sciences | healthcare, pharmaceuticals, biotechnology |
| Commerce & Retail | retail-ecommerce, advertising-marketing, media-entertainment, food-beverage |
| Industrial & Infrastructure | manufacturing, automotive, telecommunications, construction, energy-utilities, oil-gas, agriculture, mining-natural-resources, environmental-sustainability |
| Operations & Services | logistics-supply-chain, transportation-mobility, education, real-estate, travel-hospitality, legal-services, hr-recruitment, professional-services |

**Rules honoured:**

- Original sector ids are preserved as subdomain metadata (no deletion).
- A domain group is a **contextual layer**, not a role or a separate curriculum.
- No core curriculum is generated per domain; no role × domain multiplication.
- Domain context influences vocabulary, data, constraints, regulations, scenarios.
- The system runs **without** a domain selection (General default).
- General remains a universal cross-domain context, not a group.

### 2.3 What was consolidated / removed

- Removed the 33-sector **first-class content-generation** model (no sector-specific pack
  required for every role). Sectors remain as metadata + guidance, not as a curriculum axis.
- No `role × level × sector` content generation. Level scales difficulty; sector is context.

---

## Phase 3 — Task architecture

### 3.1 One curriculum model: core + domain application

Every active role has two layers:

1. **Core curriculum** — the professional discipline, identical regardless of domain
   (e.g. Backend: API dev, DB design, authn/z, transactions/integrity, caching, testing).
2. **Domain application** — the same discipline applied to a real business environment
   (e.g. Backend in Finance: reconciliation; in Healthcare: patient data access).

The domain changes scenario + constraints, never the discipline. The same business problem
may inspire several role missions, but each must assess a **different** competency.

### 3.2 Five standardized simulation types

All missions use exactly one of these. No additional top-level categories without a
documented reason.

| Type | Definition | Examples |
| --- | --- | --- |
| `BUILD` | Create something from requirements | FE: interface; BE: API endpoint; DE: pipeline; GTM-E: instrumentation |
| `DEBUG` | Investigate + fix an existing problem | BE: data integrity; FE: state; DE: pipeline failure; QA: failing tests |
| `ANALYZE` | Interpret evidence, investigate data, decide | DA: revenue trends; BA: bottlenecks; ML-E: model performance; Sec: suspicious activity |
| `DESIGN` | Propose + justify a solution | BE: scalable API; SWE: maintainable system; Cloud: infrastructure; AI-E: RAG app |
| `RESPOND` | Handle a realistic workplace situation/incident | DevOps: reliability incident; Sec: security incident; BA: conflicting stakeholders |

Roles implement only the types that genuinely assess their competencies.

### 3.3 Reusable task blueprints (separate definition from instance)

A **blueprint** defines what the learner must demonstrate; a **scenario instance** provides
the concrete environment, data, requirements, and circumstances. Blueprints are reused and
instances are controlled variations.

Blueprint fields (the authoring contract):

- task identity; role + competency alignment; simulation type; learning objective
- business scenario; learner instructions; starting state / starter materials
- dataset / working environment (when applicable); constraints; expected deliverables
- hints + progressive assistance; evaluation rubric; deterministic validation criteria
- difficulty configuration; completion criteria; permitted scenario variations
- supported role competencies; validation methods; evaluation requirements; constraints on generated content

Reusable execution infrastructure (Pyodide, SQLite, scoring) is **not** reusable professional
content — a BUILD for Backend and a BUILD for Data Engineering share structure but differ in
environment, deliverables, and evaluation.

### 3.4 Mapping the existing 5-step runtime to simulation types

The existing `investigate → decide → build → defend → reflect` runtime is a general scaffold.
Simulation types configure which steps carry weight and how:

- `BUILD` → `build` + `defend` dominate; `investigate` is light.
- `DEBUG` → `investigate` (root cause) + `build` (the fix) dominate.
- `ANALYZE` → `investigate` + `decide` dominate; `build` is a report/notebook.
- `DESIGN` → `decide` + `defend` dominate; `build` is a design artifact.
- `RESPOND` → `decide` + `defend` + `reflect` dominate; time-constrained.

This is a scoring-weight + step-emphasis change, not a new engine.

---

## Phase 4 — Quality pipeline

### Deterministic gates (already exist, reused)

- `pack-cli validate` — schema conformance (mission/pack contracts).
- `pack-cli verify` — runs the mission: **starter must fail, solution must pass** all tests.
- Code execution + unit tests (Pyodide), SQL assertions, expected-output comparison,
  dataset integrity, configuration validation, explicit completion conditions.

### Qualitative gates (to add at review time, not at runtime)

A second, non-generative review stage checks:

1. role relevance · 2. competency alignment · 3. real-world authenticity · 4. instruction
clarity · 5. completeness · 6. technical correctness · 7. difficulty appropriateness ·
8. evaluation reliability · 9. dataset integrity · 10. feasibility · 11. absence of
contradictory requirements.

An LLM never self-certifies its own task. Failures are rejected, revised, or sent for human
review. No silently-published low-quality content.

---

## Phase 5 — Pilot plan

**Roles**: Backend Engineer (content exists) + Data Analyst (new pilot content).
**Contexts**: General (default) + one domain (Finance for Backend, Commerce & Retail for Data Analyst).
**Levels**: Entry, Mid, Senior — by scaling complexity, not by adding requirements.

| Role | BUILD | DEBUG | ANALYZE | DESIGN | RESPOND |
| --- | --- | --- | --- | --- | --- |
| Backend Engineer | API endpoint | `fix-slow-search` (exists) | — | scalable API | integration failure |
| Data Analyst | dashboard | — | revenue trends | — | — |

Existing missions migrate cleanly:

- `stop-duplicate-writes` → `DEBUG` (data integrity)
- `close-unauthorized-access` → `DEBUG` (access control)
- `fix-slow-search` → `DEBUG` (performance)
- `fitting-a-constant` / `fitting-a-line` / `gradient-descent` → `BUILD` (ML core)

---

## Phase 6 — Report summary

- **Changed**: role catalog scope is 16 families / 32 roles, of which 3 are available (`ai.ml-engineer`, `analytics.data-analyst`, `data-science.data-scientist`); 33 sectors
  consolidated into 6 domain groups via `domain-groups.yaml`; curriculum model documented
  (core + domain application); five simulation types + blueprint contract specified.
- **Preserved**: all 31 role definitions (16 inactive kept), all 33 sector ids, all authored
  missions, scoring, runners, pack-cli, signed delivery, learner progress, migrations.
- **Removed/consolidated**: sector-as-first-class-content-axis; role × level × sector
  generation; (nothing deleted).
- **Reused**: Pyodide/SQLite runners, deterministic scoring, pack-cli validate/verify,
  signed delivery, mission runtime.
- **Quality problems addressed**: no per-domain curriculum multiplication; no identical
  problems re-labelled; explicit quality gates; blueprint/instance separation.
- **Remaining limitations**: `simulation_type` is now a schema + loader field (8 existing missions
  tagged), but the qualitative review stage is not yet tooled, the blueprint authoring contract is
  spec-only, Data Analyst pilot content is not yet authored, and the 16th active role is unconfirmed.
- **Recommended next**: confirm the 16th role → add `simulation_type` + blueprint fields to
  the mission schema → author Data Analyst pilot missions → build the qualitative review step.

**Final principle**: fewer roles, six domain groups, five simulation formats, reusable
blueprints, strong quality gates, real professional competencies — quality over quantity.
