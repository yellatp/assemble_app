# Assemble — Product and Build Specification

Nov 26, 2026 · @PY

## Vision and principles

Assemble is one privacy-conscious desktop app that downloads only the career path a learner chooses.

**Initiate. Gradient. Propagate.**

> Graduate with more than knowledge. Develop the thinking, judgment, and practical capabilities to operate in a professional environment.

Assemble is not a LeetCode clone, a quiz bank, a generic course platform or a bundle of every discipline. It prepares university students, interns, entry-level candidates and working professionals to perform real responsibilities, not just answer interview questions.

## Authoritative Part A rules (Phase N0)

These owner rules are the source of truth. They win over any earlier text, prompt, folder README or example in this specification where they disagree. They apply to every phase. `docs/AUDIT.md` records the real code paths to use after N0.

### Product identity and learner filter

- The application is named Assemble. It is one desktop app for Windows and macOS.
- Tagline: `Initiate. Gradient. Propagate.`
- Promise: `Graduate with more than knowledge. Develop the thinking, judgment, and practical capabilities to operate in a professional environment.`
- The learner chooses a target described by role, level and sectors, works realistic missions and mock interviews, sees readiness by skill, and builds evidence of capability.
- Every learner-facing element must help the learner think, judge, do work or see progress. If it does none of those, do not add it.
- Assemble is not a website, coding-puzzle app, quiz bank, course catalog, separate app per path, or bundle of every discipline.

### Learner-facing interface

- Never show learners `Privacy-conscious desktop app`, `Config loaded`, bundle identifiers, `Sandbox self-tests`, `Starter proof`, timings, pack debug output, raw JSON delivery reports, developer local-pack controls, or any other engineering proof state.
- Technical checks belong only in Settings > Diagnostics.
- The sidebar includes Profile (Personalization), Dashboard (Progress/readiness by skill for the target role), Settings (Application), and any other section that directly helps the learner think, act or see progress.
- A horizontal navbar presents target sections derived from the learner's chosen roles/targets.
- Every learner-facing screen has loading, empty and error states.
- Assemble needs a unique identity using an animal/anime mascot that assembles or fixes things.
- Endorsements belong in the later web app, not the desktop learner flow. Pricing, marketing numbers, streaks, points, badges and social proof appear only if an approved rule requires them.

### Learning, interviews and AI

- Interview practice is in scope for this application. It is not a later optional quiz product.
- AI support provider names are OpenAI, Anthropic, DeepSeek, Gemini, Qwen and OpenRouter.
- AI gives hints and critique only. It never changes a score and never receives an answer key or reference answer.
- API keys live only in the operating system keychain. They are never placed in the webview, database, files, logs, backups or repository.
- Logs stay local and never contain API keys, transcripts or answer text.
- Speech-to-text is local, on the computer, English-only, lightweight, and uses the system microphone. It must not burn paid tokens. Speech model download is a learner-started allowed network action.

### Network and safety

- Network use is limited to learner-started pack catalog/download, speech model download, AI requests and app updates. An update check may be a setting.
- There are no accounts, telemetry or analytics.
- Packs are data, not trusted code. Every pack is verified against the signed catalog before activation.
- Missions use synthetic data only.
- Learner code runs in a sandbox with no Tauri commands, no filesystem access and no network access. Each run has a time limit and can be terminated.
- Business rules live in Rust and pack data. The UI only displays information and collects learner input.

### Build process

- Do exactly one phase. Report at the end and wait for `approved`. Never start the next phase automatically.
- Before editing, post a short plan naming files to create/change and any dependencies. Ask once before installing dependencies. Always ask before pushing or publishing. Do not commit unless the owner asks.
- Read `docs/AUDIT.md` after N0 and use the real code paths recorded there when this specification or an old prompt differs from the implementation.
- Do not rewrite unrelated files, delete or weaken tests, edit existing migrations, or present mocks, stubs and TODOs as finished work. Schema changes add a new numbered migration.
- Do not guess library APIs. Check official documentation and record the chosen version and reason in `docs/DECISIONS.md`.
- On any setup, build, test, run, CI or installer failure, create or reopen a record under `docs/fixes/`, save the output, state the root cause, then make the smallest fix with a regression test. After three failed attempts, mark the record Blocked, stop and ask.
- At the end of each phase, run all tests, typecheck, lint and the app build, then launch the app. Update `docs/BUILD_LOG.md`, `CHANGELOG.md`, `README.md` and `docs/ACCEPTANCE.md`.
- The phase report must use exactly these headings: `## Done`, `## Run`, `## Not verified`, `## Fixes`, `## Questions`, `## Next`. Never write `passed` for something that was not run.

| Principle | Product rule |
| --- | --- |
| Capability over puzzle count | Learners work through realistic job situations and defend their decisions |
| One app, one active path | An SDE learner never downloads or browses SOC or sales content |
| Compose, never duplicate | Core, specialization and sector content each have one owner |
| Privacy-conscious | Runs on PC and Mac, works offline once a path is downloaded, keeps learner data on the device |
| Light by default | Installs only the chosen packs; the AI model is optional |
| Evidence over completion | Progress comes from checked work, not pages read |

The tagline doubles as the learning cycle. This mapping is a proposed reading of it.

| Stage | Meaning in the product |
| --- | --- |
| Initiate | Choose a path, experience band and sectors, take a short diagnostic, receive a first work brief |
| Gradient | Improve step by step through feedback, retries and harder missions |
| Propagate | Apply the skill in an unfamiliar context and publish evidence of it |

## Product structure

Assemble installs once, and the learner's chosen path decides what it downloads and shows.

&#91;embedded content: product hierarchy · 4 levels\]

Level 1 is the installed app (Assemble Core). Levels 2 and 3 are downloadable career paths, not separate apps. Level 4 is the industry packs.

| Content layer | Owns | Backend + Banking example |
| --- | --- | --- |
| Shared domain foundation | Skills common to the domain's specializations | Programming, DSA, OOP, testing, Git, software architecture |
| Specialization | Role skills and mission templates | APIs, databases, authentication, caching, distributed systems, reliability |
| Sector pack | Vocabulary, data, constraints, sector missions | Transaction processing, reconciliation, auditability, financial controls, data integrity |
| Composed result | A personal mission queue | Build a transfer service, investigate inconsistent records, evaluate idempotency, defend the design |

Selection rules:

1. A path is one career domain plus one specialization. The learner also picks an experience band.
2. Several paths can be installed; exactly one is active. Switching never deletes progress.
3. A learner picks zero, one or two sectors. Zero means general scenarios.
4. A foundation module used by several paths lives once in a shared pack.
5. A new path or sector arrives as packs. It needs an app update only if it needs a new runtime.

## Career path catalog

**Superseded by `assemble/starter-pack/roles/catalog.yaml`.** The table below is an aspirational product-line map (originally "eight planned career domains with 50 specializations") that predates the current catalog. The authoritative catalog is `starter-pack/roles/catalog.yaml`: **16 families, 32 roles, 3 available** (`ai.ml-engineer`, `analytics.data-analyst`, `data-science.data-scientist`); the rest are planned (`available: false`). Family ids such as `fde`, `netsre`, `devops` below are planned names, not current families.

| Path family | Domain ID | Specializations | Wave |
| --- | --- | --- | --- |
| Assemble\_SDE | `sde` | Frontend, Backend, Full-stack, Mobile, Quality Engineering (SDET) | 0 (Backend), 1 |
| Assemble\_Analytics | `analytics` | Data Analyst, BI Analyst, Product Analyst, Data Scientist, Decision Scientist, Risk Analyst, Analytics Engineer, Data Engineer | 1 |
| Assemble\_AI | `ai` | ML Engineering, MLOps, AI Research, Applied AI, Generative AI, LLM Engineering, Agentic AI | 2 |
| Assemble\_FDE | `fde` | Forward Deployed Engineer, Solutions Engineer, Solutions Architect, Customer Engineer, Implementation Engineer | 2 |
| Assemble\_CyberSec | `cyber` | SOC Analyst, Threat Intelligence, DFIR, Detection Engineering, Cloud Security, Application Security, Identity and Access, GRC | 2 |
| Assemble\_NetSRE | `netsre` | Network Engineer, Network Architect, Network Security, SRE, Production Engineer, Observability Engineer | 3 |
| Assemble\_DevOps | `devops` | DevOps Engineer, Platform Engineer, Cloud Infrastructure, Infrastructure Automation, Release Engineer | 3 |
| Assemble\_GTM | `gtm` | Sales, Sales Engineer, Product Marketing, Revenue Operations, Customer Success, Growth | 3 |
| Assemble\_Product (proposed) | `product` | Product Manager, Technical Program Manager, Business Analyst, Product Designer | Later |
| Assemble\_Embedded (proposed) | `embedded` | Embedded Software, Firmware, IoT, Robotics Software | Later |

Naming and ownership rules:

- These names are path families inside the one Assemble app, not separate installers.
- **Assemble\_Analytics** holds every data and decision analytics role. There is no Assemble\_Data.
- **DSA** means Data Structures and Algorithms. It is a learning module inside shared software foundations.
- **Assemble\_FDE** is its own path family. It depends on SDE foundation packs instead of copying them.
- Each role has one home. Platform Engineer lives in DevOps, Network Security in NetSRE, and Sales Engineer in GTM.
- Other paths may reuse a module by dependency, never by duplication.

## Sector packs

A sector pack is written once and reused by every path. Twelve are listed; the first seven come from the original vision and the rest are proposed.

| Sector pack | ID | Scenario themes | Capabilities it provides |
| --- | --- | --- | --- |
| Banking | `banking` | Transfers, reconciliation, financial controls | non\_repeatable\_write, audit\_trail, reconciliation, sensitive\_records |
| Financial Services | `finance` | Markets, lending, payments, portfolio risk | non\_repeatable\_write, audit\_trail, risk\_scoring, time\_series |
| Healthcare | `healthcare` | Claims, scheduling, patient records, consent | non\_repeatable\_write, audit\_trail, sensitive\_records, interoperability |
| Supply Chain and Logistics | `supplychain` | Inventory, shipments, demand planning | event\_stream, reconciliation, forecasting |
| Retail and E-commerce | `retail` | Orders, pricing, returns, personalization | non\_repeatable\_write, event\_stream, forecasting |
| Manufacturing | `manufacturing` | Production lines, quality, maintenance | event\_stream, time\_series, forecasting |
| Telecommunications | `telecom` | Network operations, billing, outages | event\_stream, time\_series, reconciliation |
| Insurance (proposed) | `insurance` | Policies, claims, fraud | audit\_trail, risk\_scoring, sensitive\_records |
| Pharma and Life Sciences (proposed) | `pharma` | Trials, lab data, traceability | audit\_trail, sensitive\_records, time\_series |
| Energy and Utilities (proposed) | `energy` | Metering, grid events, field operations | event\_stream, time\_series, forecasting |
| Public Sector (proposed) | `public` | Citizen services, eligibility, records | audit\_trail, sensitive\_records, interoperability |
| SaaS and Technology (proposed) | `saas` | Tenancy, subscriptions, product usage | non\_repeatable\_write, event\_stream, tenant\_isolation |

**Banking vs Financial Services:** Banking covers accounts and money movement inside a bank. Financial Services covers markets, lending, payment firms and investment risk.

Each pack contributes vocabulary, business processes, rules and constraints, synthetic datasets, missions and sector interview questions.

### How composition works

A mission template declares the capabilities it requires. A sector pack declares the capabilities it provides, plus vocabulary and synthetic data. A mission is offered only when the requirements are met.

| Selection | Mission queue (proposed default for sector slots) |
| --- | --- |
| No sector | General scenarios |
| One sector | 100% from that sector |
| Two sectors | 60% primary, 40% secondary, plus any authored bridge missions |

Foundation drills stay sector-neutral. A **bridge mission** needs both sectors at once, such as a patient payment plan for Healthcare + Banking. Bridges are written by hand, so not every pair has one; the app says so.

If a sector has no compatible mission for a specialization, the app shows "limited coverage" before the learner selects it. With 50 specializations and 79 sector choices (none, 12 single, 66 pairs), there are 3,950 combinations. None needs its own curriculum.

Examples: SDE → Backend → Banking. FDE → Forward Deployed → Healthcare + Finance. Analytics → Decision Scientist → Finance + Supply Chain. CyberSec → SOC Analyst → Banking.

## Demo walkthrough

A seven-minute demo follows Maya, a fictional graduate preparing for backend roles in banking and healthcare.

| Time | Screen | Maya does | The demo proves |
| --- | --- | --- | --- |
| 0:00 | First launch | Opens Assemble and sees an offline starter mission | The app runs before any download |
| 0:30 | Choose path | Picks SDE Backend, Entry, Banking (primary) and Healthcare; sees the download size | One app adapts to the learner |
| 1:00 | Download | Watches packs download and verify, then turns Wi-Fi off | Only chosen content arrives, then works offline |
| 1:30 | Diagnostic | Answers five short scenario questions | A starting point per competency |
| 2:00 | Investigate | Opens "Stop duplicate transfers", requests gateway logs, cites two lines, names the root cause | Thinking is captured |
| 3:00 | Decide | Chooses an idempotency key over a time window | Judgment is captured |
| 3:45 | Build and verify | Edits Python, runs tests, fixes a failing one | Practical capability is checked |
| 5:00 | Defend and report | Explains key reuse, then writes a short stakeholder report | She can communicate the design |
| 5:45 | Evidence passport | Reviews scores and exports a report | Progress is backed by evidence |
| 6:15 | Healthcare mission | Opens "Stop duplicate claim submissions" | Same skill, new context, same app |

Every mission runs through the same workspace, so learners learn the tool once.

&#91;embedded content: mission workspace wireframe · 3 panes\]

Layout: evidence on the left, editor and test results in the middle, reasoning record on the right, mission steps on top.

## Learning engine

The unit of learning is a mission: a realistic work situation with incomplete information, scored on thinking, judgment and practical capability.

| Dimension | Question it answers | Evidence captured | How it is scored offline |
| --- | --- | --- | --- |
| Thinking | Did you understand the problem? | Cited log or code lines, chosen root cause | Matched against the mission answer key |
| Judgment | Did you choose well and see the trade-offs? | Decision, written reason, defense answers, stakeholder report | Decision points plus self-review checklists, labeled as self-reviewed |
| Practical capability | Can you make it work? | Code, queries, configuration, test results | Automated tests and result checks |

Mission steps, in order:

1. **Brief:** a request from a stakeholder, with constraints.
2. **Investigate:** read evidence, request more when it is missing, cite lines, name the root cause.
3. **Decide:** pick an approach and record the trade-off.
4. **Build:** produce the work in the workspace.
5. **Verify:** run checks; retry as needed.
6. **Defend:** answer follow-up questions, then compare with a reference answer.
7. **Reflect:** report to the stakeholder and note what you would change; the evidence is saved.

The answer key and reference answer stay hidden until the relevant step is submitted. The first submission of Investigate and Decide is the scored one. A repeat attempt after answers were revealed counts as hinted.

### Scoring and progression (proposed values, tune with pilot users)

- Each dimension scores 0 to 100 per mission.
- A pass needs at least 60 in every dimension and every critical test passing.
- A high score in one dimension never offsets a fail in another.

| Level per competency | Requirement |
| --- | --- |
| Guided | Passed 1 mission, hints allowed |
| Independent | Passed 3 different mission templates without hints |
| Accountable | Independent, plus a passed transfer mission in an unseen context |

A learner **graduates** a specialization when every core competency is Independent or higher and the capstone mission is passed.

The **diagnostic** is five scenario questions. It sets a starting point and grants no level.

The **evidence passport** is a local record of missions, decisions, scores and hint use. It exports to HTML or PDF. It states that results are self-hosted and not independently verified.

### Experience bands

A band changes the situation and the independence expected, not just question difficulty. Each band therefore needs its own authored missions.

| Band | Learners | Information given | Support | Expected |
| --- | --- | --- | --- | --- |
| Foundation | University student, beginner | Complete, little noise | Guided prompts and hints | Follow the investigation loop |
| Entry (MVP) | Intern, entry-level | One useful fact must be requested | Hints on request | Find the cause and fix it |
| Practitioner | Junior, intermediate | Incomplete and partly conflicting | Few hints | Weigh trade-offs and business impact |
| Advanced | Advanced professional | Ambiguous brief, competing stakeholders | None | Frame the problem and defend a design |

The band is the learner's choice. Guided, Independent and Accountable describe what the learner has proven.

### Scenario design rules

- A decision can have more than one passing option. Constraints in the brief decide how many points each earns.
- Tests check behavior, so different correct implementations pass.
- Each mission states its context, role, band, constraints, initial evidence, requestable evidence, decision points and report prompt.
- Interview practice is in scope: timed mock interviews and defense questions replayed from missions already passed.
- Practical work uses synthetic or authorized environments only.

## Install and path downloads

Learners install Assemble once, and the app downloads their path from GitHub Releases with no developer tools needed.

&#91;embedded content: pack install flow · 6 steps, 1 failure branch\]

A failed check never changes what is already installed.

### GitHub Releases, not npm, for learners

| Question | GitHub Releases | npm |
| --- | --- | --- |
| What the learner must install | Nothing beyond Assemble | Node.js and npm, if the npm tool is used |
| What runs during download | Nothing; the app saves and verifies data files | Package [install scripts](https://docs.npmjs.com/cli/v11/using-npm/scripts) can run |
| Role in Assemble | Delivers packs and app updates | Developers use it to build the app |

GitHub documents that each release file [must be under 2 GiB, with no limit on total release size or bandwidth](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases) (checked November 26, 2026).

### Catalog and trust

Packs live in a separate public `assemble-packs` repository. The newest release carries `catalog.json` and its signature; pack files use fixed version tags.

```json
{
  "catalog_version": 1,
  "packs": [
    {
      "id": "sde.backend",
      "type": "specialization",
      "version": "1.0.0",
      "min_app_version": "0.1.0",
      "dependencies": {"foundation.software": "^1.0", "domain.sde": "^1.0"},
      "url": "https://github.com/OWNER/assemble-packs/releases/download/sde.backend-v1.0.0/sde.backend-1.0.0.zip",
      "sha256": "FILLED_BY_PACK_CLI",
      "size_bytes": 0
    }
  ]
}
```

- The catalog is signed with an Ed25519 key. The public key ships inside the app; the private key stays in CI secrets.
- The app rejects a bad signature or a catalog version older than the one it already has.
- `catalog_version` is a monotonic delivery counter (set in `assemble-packs/paths.yaml`, incremented per publish), not a SemVer. App, pack and catalog versioning rules live in `docs/VERSIONING.md`.
- Unpacking rejects paths that escape the pack folder and archives over the size limit.
- Offline import takes a bundle containing the catalog, signature and packs, with the same checks.
- Unsigned local packs load only in developer builds.
- App updates use the [Tauri updater](https://v2.tauri.app/plugin/updater/), which requires signed updates. Back up that signing key.

### Failure and lifecycle behavior

| Situation | Required behavior |
| --- | --- |
| No network on first launch | Starter mission works; offer retry or file import |
| Download interrupted | Nothing activates; resume or restart |
| Signature or checksum mismatch | Delete the download, explain, keep current packs |
| Pack needs a newer app | Block it and offer the app update |
| Not enough disk space | State the space needed before downloading |
| Pack update | Keep the old version until attempts using it are closed |
| Pack removal | Confirm first; progress and evidence remain |
| Pack others depend on | Remove it only after its dependents are removed |
| New computer | Restore a backup file, then download the listed packs |

## Privacy-conscious architecture

Assemble is one small Tauri 2 desktop app that works fully offline once a path is downloaded.

&#91;embedded content: local architecture · 7 components\]

The interface runs learner code in an isolated worker and asks the Rust core to score and store results.

| Layer | Choice (proposed) | Reason |
| --- | --- | --- |
| Desktop shell | Tauri 2 | One codebase for Windows and macOS, small installers |
| Interface | React, TypeScript, Vite, Monaco editor | Familiar to AI coding tools; editor works offline |
| Core | Rust | Owns files, database, scoring and permissions |
| Storage | SQLite | Single local file, easy backup |
| Code runners | Pyodide for Python, SQLite WASM for SQL, in Web Workers | No local toolchain to install |
| AI mentor | Planned providers: OpenAI, Anthropic, DeepSeek, Gemini, Qwen and OpenRouter (Ollama removed in Phase N4) | App works with no model; keys stay in the OS keychain |
| Content | Versioned packs of YAML, Markdown and data files, delivered through GitHub Releases | Editable without recompiling |

No local model runtime ships in the app: AI is provided through remote LLM APIs (OpenAI, Anthropic, DeepSeek, Gemini, Qwen, OpenRouter). Supporting infrastructure is added only when a chosen API needs it.

### Hard rules

1. Learner code gets no access to Tauri commands, the file system or the network. Each run has a time limit and can be terminated.
2. Downloaded packs are data. Their code (starter files and tests) runs only inside the sandbox. Language runtimes ship inside the app, never inside packs.
3. No accounts, telemetry or analytics. Network use is limited to learner-started pack catalog/download, speech model download, AI requests and app updates. An update check may be a setting.
4. Every pack is verified against the signed catalog before activation, from the first release.
5. AI sees only the current mission and the learner's work. It gives hints and critique, never scores, and never sees the answer key or reference answer. API keys live only in the OS keychain.
6. Missions use synthetic data only. No real patient, customer or financial records.
7. Logs stay local. A user can export a diagnostics file to share by choice. Logs never contain API keys, transcripts or answer text.
8. Speech-to-text is local, on the computer, English-only and lightweight. It uses the system microphone and does not burn paid tokens.
9. Path setup, diagnostic, queue, scoring and all other business rules live in Rust and pack data; UI code only displays information and collects input.
10. Every learner-facing screen has loading, empty and error states. Learner-facing UI never shows engineering proof, debug output, bundle identifiers or timings.
11. Technical checks are available only under Settings > Diagnostics.
12. No mocks, stubs or placeholders count as finished work. A schema change adds a new numbered migration; existing migrations are never edited.

### Hardware and performance targets (proposed)

AI runs through remote LLM APIs only; no local model runtime ships, so RAM sizing is not driven by a local model. App targets: installer under 150 MB including runtimes and the starter mission, cold start under 3 seconds, idle memory under 400 MB. Supported systems: Windows 11 and macOS 13 or later. Linux comes after the MVP.

Container or network labs (DevOps, NetSRE, CyberSec) do not fit these runners. They need a later optional lab adapter using simulators or containers.

### Module boundaries

| Module | Owns | May depend on |
| --- | --- | --- |
| core-ui | Screens and interaction | schemas, runners, core commands |
| runners | Sandboxed execution | schemas |
| core: packs | Catalog, verification, install, update, removal | storage, schemas |
| core: queue and scoring | Mission selection, scores, levels | packs, storage |
| core: storage | Learner database, backup, restore | schemas |
| pack-cli | Validate, verify, sign, publish | schemas, core: packs |

Only the storage module writes learner data. Pack files are read-only after activation.

## Content packs and data model

The app is a thin, generic engine; paths, sectors and missions are versioned packs that it verifies and loads.

### Repository layout

> **Note (single repository):** the tree below is the historical two-repository sketch. Today the workspace is one Git repository — `assemble/` and `assemble-packs/` are subdirectories of the same repo (remote `github.com/yellatp/assemble_app`, branch `main`). Current state is in `docs/STATUS.md`.

```text
Assemble-App/                        workspace; open this in the IDE (not a git repo)
  AGENTS.md                (P0)      pointer to assemble/AGENTS.md
  CLAUDE.md                (P0)      imports assemble/AGENTS.md
  README.md                (P0)      what each repository holds

  assemble/                          APP REPOSITORY
    AGENTS.md              (P0)      project rules, the one maintained copy
    CLAUDE.md              (P0)      imports AGENTS.md
    README.md              (P0)      overview; commands added in P2
    LICENSE                (P0)      after you choose one
    CONTRIBUTING.md        (P0)
    CODE_OF_CONDUCT.md     (P0)
    SECURITY.md            (P0)      how to report a vulnerability
    SUPPORT.md             (P0)
    GOVERNANCE.md          (P0)      who decides and reviews
    CHANGELOG.md           (P0)
    .gitignore  .gitattributes  .editorconfig           (P0)
    .nvmrc  rust-toolchain.toml                         (P2)
    package.json  package-lock.json  tsconfig.base.json (P2)
    Cargo.toml  Cargo.lock                              (P2)
    eslint.config.js  .prettierrc                       (P2)
    .github/
      CODEOWNERS                       (P0)
      PULL_REQUEST_TEMPLATE.md         (P0)
      ISSUE_TEMPLATE/                  (P0)
        bug_report.yml  build_failure.yml  feature_request.yml  config.yml
      dependabot.yml                   (P2)
      workflows/
        ci.yml                         (P2)
        security.yml                   (P3)
        release.yml                    (P9)
    app/
      package.json  index.html  vite.config.ts  tsconfig.json  (P2)
      app.config.yaml                  (P2)
      src/
        main.tsx  App.tsx  routes.tsx  styles.css       (P2)
      src-tauri/                       (P2)
        Cargo.toml  build.rs  tauri.conf.json
        capabilities/default.json
        icons/
        src/main.rs  src/lib.rs  src/commands.rs
    packages/
      core-ui/
        package.json  tsconfig.json  src/index.ts       (P2)
        src/screens/
          Setup.tsx  Downloads.tsx  Diagnostic.tsx      (P2)
          MissionBoard.tsx  Workspace.tsx  Passport.tsx (P2)
        src/components/                                 (P4)
      runners/                         (P3)
        package.json  tsconfig.json
        src/index.ts  src/sandbox.ts
        src/python.worker.ts  src/sql.worker.ts
        tests/isolation.test.ts
      schemas/
        package.json  tsconfig.json  src/index.ts       (P4)
        json/pack.schema.json  json/mission.schema.json (P4)
        json/app-config.schema.json                     (P4)
        json/catalog.schema.json                        (P6)
    crates/
      assemble-core/
        Cargo.toml  src/lib.rs  src/error.rs            (P2)
        src/packs/mod.rs  src/packs/load.rs             (P4)
        src/packs/catalog.rs  verify.rs  install.rs     (P6)
        src/storage/mod.rs  src/scoring.rs              (P4)
        migrations/0001_init.sql                        (P4)
        src/queue.rs                                    (P7)
        src/storage/backup.rs                           (P8)
        tests/
    starter-pack/                      (P4)
      pack.yaml
      missions/tutorial/               same files as a content mission
    tools/
      pack-cli/                        (P5; language chosen in P1)
        README.md  src/  tests/
    tests/
      e2e/                             (P4)
    scripts/
      check-tools.ps1  check-tools.sh  (P0)
    docs/
      SPEC.md  SETUP.md  ARCHITECTURE.md                (P0)
      AUDIT.md                                          (N0)
      DECISIONS.md  ACCEPTANCE.md  BUILD_LOG.md         (P0)
      ROADMAP.md  TESTING.md  RELEASE.md                (P0)
      SECURITY_MODEL.md  MONITORING.md                  (P0)
      TROUBLESHOOTING.md  PACK_AUTHORING.md             (P0)
      adr/
        README.md  0000-template.md                     (P0)
      fixes/
        FIXLOG.md  FIX-0000-template.md                 (P0)
        logs/                                           (P0)

  assemble-packs/                    CONTENT REPOSITORY
    AGENTS.md  README.md  CONTRIBUTING.md  CHANGELOG.md (P0)
    LICENSE                            (P0, after you choose one)
    .gitignore  .gitattributes  .editorconfig           (P0)
    .github/PULL_REQUEST_TEMPLATE.md                    (P0)
    .github/workflows/validate.yml                      (P5)
    .github/workflows/publish.yml                       (P6)
    foundations/software/pack.yaml                      (P5)
    domains/sde/pack.yaml                               (P5)
    specializations/sde-backend/
      pack.yaml  diagnostic.yaml                        (P5)
      missions/
        stop-duplicate-writes/                          (P5)
          mission.yaml  brief.md  reference.md  hints.md
          logs/  db/  src/  tests/  solution/
        close-unauthorized-access/                      (P9)
        fix-slow-search/                                (P9)
    sectors/
      general/pack.yaml  general/data/                  (P5)
      banking/pack.yaml  banking/data/                  (P5)
      healthcare/pack.yaml  healthcare/data/            (P5)
    bridges/
      banking-healthcare/pack.yaml                      (P9)
      banking-healthcare/missions/patient-payment-plan/ (P9)
```

`(P4)` means Phase 4 creates the file. Later phases may add files; they update this tree in `docs/ARCHITECTURE.md`. Line endings are fixed to LF so line citations and checksums match on Windows and macOS.

### App config: app/app.config.yaml

```yaml
name: Assemble
bundleIdentifier: dev.assemble.desktop
max_sectors: 2
catalog_url: https://github.com/OWNER/assemble-packs/releases/latest/download/catalog.json
catalog_public_key: REPLACE_ME
```

### Pack types

Every pack has a `pack.yaml` with `id`, `type`, `version`, `min_app_version` and `dependencies`.

| Type | Owns | MVP pack IDs |
| --- | --- | --- |
| foundation | Skills shared across domains | foundation.software |
| domain | Domain terms and shared domain skills | domain.sde |
| specialization | Competencies, diagnostic, mission templates | sde.backend |
| sector | Vocabulary, data, constraints, interview questions | general, banking, healthcare |
| bridge | Missions needing two sectors | bridge.banking-healthcare |

The installer also bundles one \`starter\` pack holding the tutorial mission. Selecting a path installs its specialization, that pack's dependencies, the chosen sectors and any matching bridge.

### Sector pack: sectors/banking/pack.yaml

```yaml
id: banking
type: sector
version: 1.0.0
min_app_version: 0.1.0
dependencies: {}
provides: [non_repeatable_write, audit_trail, reconciliation, sensitive_records]
vocabulary:
  entity.write: transfer
  entity.write_plural: transfers
  entity.actor: account holder
datasets: [data/accounts.csv, data/transfers.csv]
constraints:
  - Every money movement is traceable
review: {status: draft, expert: null, date: null}
```

The Healthcare pack maps the same keys to claim submission, claim submissions and patient.

### Specialization pack: specializations/sde-backend/pack.yaml

```yaml
id: sde.backend
type: specialization
version: 1.0.0
min_app_version: 0.1.0
dependencies: {foundation.software: "^1.0", domain.sde: "^1.0"}
competencies:
  - {id: api-design, core: true}
  - {id: data-integrity, core: true}
  - {id: access-control, core: true}
  - {id: query-performance, core: true}
diagnostic: diagnostic.yaml   # five questions, each mapped to a competency
```

### Mission template: mission.yaml

```yaml
id: sde.backend.stop-duplicate-writes
version: 1.0.0
kind: standard            # standard | transfer | capstone | bridge | starter
experience_band: entry    # foundation | entry | practitioner | advanced
sequence: 1               # order within a band
requires_sectors: []      # exactly two IDs for a bridge mission
specialization: sde.backend
requires_capabilities: [non_repeatable_write, audit_trail]
competencies: [api-design, data-integrity]
title: "Stop duplicate {{entity.write_plural}}"
brief: brief.md           # context, role, requirements, constraints
reference_answer: reference.md
hints: hints.md
evidence: [logs/api.log, db/seed.sql, src/service.py]
evidence_on_request:
  - {id: gateway-log, label: "Ask the platform team for gateway logs", file: logs/gateway.log}
investigate:
  required_citations: 2
  max_citations: 3
  accepted_citations: ["logs/api.log:14", "logs/gateway.log:8", "src/service.py:22"]
  root_causes:
    - {id: retry-as-new, text: "A retried request is processed as new", correct: true}
    - {id: slow-db, text: "The database is slow", correct: false}
    - {id: rounding, text: "Amounts are rounded wrongly", correct: false}
decide:
  reason_required: true
  options:
    - {id: idempotency-key, points: 100, text: "Client sends a key stored under a unique constraint"}
    - {id: request-id, points: 90, text: "Unique constraint on an existing client request ID"}
    - {id: time-window, points: 30, text: "Reject matching requests within 60 seconds"}
    - {id: no-retries, points: 0, text: "Disable client retries"}
build:
  runtime: python         # python | sql | document
  starter: src/
  solution: solution/     # used by pack-cli verify; left out of published packs
  time_limit_seconds: 10
  tests:
    - {id: retry-single-write, file: tests/test_retry.py, critical: true}
    - {id: interleaved-requests, file: tests/test_interleaved.py, critical: true}
    - {id: key-reuse-new-payload, file: tests/test_key_reuse.py, critical: false}
defend:
  questions:
    - What happens if one key arrives with a different amount?
  checklist:
    - Names a conflict response for a reused key
    - Explains why a unique constraint beats read-then-write
reflect:
  report_prompt: Tell the product owner what happened and what changes, in five sentences.
  checklist:
    - States the user impact
    - States the fix and one remaining risk
scoring:
  thinking: {citations: 50, root_cause: 50}
  judgment: {decision: 100}
  practical: {tests: 100}
```

Scoring math: each dimension is the sum of weight × fraction earned. Citations earn matched ÷ required, capped at 1. Decision earns option points ÷ 100. Tests earn the share passed. Judgment is decision-only (the `defend`/`reflect` checklists are self-review, not score). Template substitutions must not add or remove lines, so citations stay valid. A `document` runtime has no automated tests; its practical score comes from a checklist labeled self-reviewed.

### SQLite tables

| Table | Key fields |
| --- | --- |
| profile | id, display\_name, created\_at |
| selection | profile\_id, specialization\_id, experience\_band, primary\_sector, secondary\_sector, active |
| catalog\_state | catalog\_version, fetched\_at |
| installed\_pack | pack\_id, type, version, sha256, state, installed\_at |
| attempt | id, profile\_id, mission\_id, mission\_version, pack\_version, sector\_id, step, hints\_used, started\_at |
| submission | attempt\_id, step, payload\_json, is\_scored, created\_at |
| check\_result | attempt\_id, test\_id, passed, output, created\_at |
| score | attempt\_id, dimension, value, self\_reviewed |
| competency\_state | profile\_id, competency\_id, level, updated\_at |

> **Superseded by the migrations** in `crates/assemble-core/migrations/` (0001–0006): `selection` was replaced by `target`/`app_setting` (`0003_path_selection.sql`, `0004_profile_targets.sql`) and the document index added (`0006_documents.sql`). This table is the Phase-4 sketch; the migrations are authoritative.

The database and packs live in the operating system's app data folder. Schema changes use versioned migrations.

### Core commands

`fetch_catalog`, `install_path`, `update_pack`, `remove_pack`, `import_bundle`, `list_packs`, `get_mission_queue`, `start_attempt`, `request_evidence`, `submit_step`, `record_check_results`, `get_passport`, `export_passport`, `export_backup`, `restore_backup`.

### Queue rules

1. Keep missions for the active specialization and experience band whose required capabilities a chosen sector provides.
2. Order by sequence. In each block of five sector slots, take three primary and two secondary.
3. If one side runs out, fill from the other.
4. Add a bridge mission only when both of its sectors are selected.
5. With no sector selected, render templates with the general pack, which defines neutral vocabulary and data.

## MVP, roadmap and acceptance

The current MVP is Assemble with three entry-band roles — Data Analyst, Data Scientist, and ML Engineer — plus the `general` sector (17 missions, bundled offline on first run). The original SDE Backend + Banking/Healthcare plan is superseded.

> The mission table below is the original SDE-backend MVP content (authored, but not the offered set); the offered set is in `assemble-packs/specializations/{data-analyst,data-scientist,ml-engineer}/README.md`.

| Mission | Skill tested | Versions |
| --- | --- | --- |
| Starter tutorial (bundled) | Using the workspace | One |
| Stop duplicate writes | Idempotency, data integrity | General, Banking, Healthcare |
| Close unauthorized record access | Authorization, audit logging | General, Banking, Healthcare |
| Fix a slow record search | SQL, indexing, trade-offs | General, Banking, Healthcare |
| Patient payment plan (bridge) | Consistency across two domains | Banking + Healthcare |

The MVP awards the Guided level only; higher levels and graduation need more templates.

**Not in the MVP:** other paths and experience bands, bundled model runtime, accounts, cloud sync, container labs, Linux. Interview practice is in scope under the Part A rules; local STT and remote AI providers are planned in later phases.

| Wave | Delivers | Gate to start the next wave (proposed) |
| --- | --- | --- |
| 0 | Assemble with the SDE Backend path | Five pilot learners finish a mission unaided |
| 1 | Rest of SDE; Analytics, starting with Data Analyst and Decision Scientist | A second path family ships with no path-specific app code |
| 2 | AI, FDE, CyberSec | Needed runtimes and the lab adapter are proven |
| 3 | NetSRE, DevOps, GTM | Lab and document work areas are stable |
| Later | Product, Embedded | Demand confirmed |

### Definition of working

A phase is finished only when someone has run it and recorded the proof in `docs/ACCEPTANCE.md`.

| Gate | Proof required |
| --- | --- |
| Fresh clone | Pinned toolchains; documented setup, run, test and build commands succeed |
| Clean machine | Installer runs on Windows 11 and macOS without Node.js, Rust or Python |
| Real behavior | No mock data or placeholder screens counted as done |
| Content | `pack-cli verify` shows starter code fails critical tests and the solution passes them |
| Failures | Each row of the failure table has a test |
| Persistence | Progress survives restart, pack update and app update |
| Honesty | Each record names the command, system and output; anything untested says "not verified" |

### MVP acceptance checklist

- [ ] Installs and runs on clean Windows 11 and macOS 13 or later machines
- [ ] The starter mission completes on first launch with networking disabled
- [ ] Choosing the path downloads only its dependencies, chosen sectors and matching bridge
- [ ] After download, the demo completes offline with no AI model
- [ ] An interrupted download, a tampered pack and a bad catalog signature leave installed packs unchanged
- [ ] A pack can be updated, removed and reinstalled without losing evidence
- [ ] The same signed packs install from an offline bundle
- [ ] Banking + Healthcare produces the specified queue and unlocks the bridge mission
- [ ] One mission template renders in all three versions with no copied logic
- [ ] Learner code cannot read host files, reach the network or call app commands
- [ ] An infinite loop stops at the time limit without freezing the interface
- [ ] The time-window decision scores 51 in judgment with both checklists ticked, so it fails
- [ ] A correct full solution passes all three dimensions
- [ ] Closing and reopening restores an unfinished attempt
- [ ] Passport export shows scores, hint use and self-reviewed labels
- [ ] Backup restores progress on a second machine
- [ ] The validator rejects missing files, unmet capabilities and weights that do not total 100

## Build records and contributor standards

Every phase, failure and decision leaves a file in the repository, so a new developer can trace how the product was built.

| File in `assemble/` | Records | Updated |
| --- | --- | --- |
| `docs/BUILD_LOG.md` | Date, phase, commit, commands, results, related fix IDs | End of each phase |
| `docs/fixes/FIXLOG.md` | One index row per failure: ID, date, phase, symptom, status, commit | When anything breaks |
| `docs/fixes/FIX-NNNN-name.md` | Cause, attempts, fix and proof for one failure | During the fix |
| `docs/fixes/logs/FIX-NNNN.log` | Command output with secrets and home paths removed | During the fix |
| `docs/AUDIT.md` | Real code paths and SPEC discrepancies after N0 | After N0 and when code paths change |
| `docs/DECISIONS.md` | Questions, answers and small decisions | When answered |
| `docs/adr/NNNN-name.md` | Architecture decisions: context, choice, consequences | Before an architecture change |
| `docs/ACCEPTANCE.md` | Verification proof, including "not verified" items | Each phase and release |
| `CHANGELOG.md` | Changes users or contributors notice | With each change |
| `docs/MONITORING.md` | CI health, local logs, diagnostics export, issue review routine | When monitoring changes |

Monitoring uses CI results, local logs, user-exported diagnostics and GitHub issues. The app sends no telemetry.

### Contributor standards

- Versions follow [Semantic Versioning](https://semver.org/). The changelog follows [Keep a Changelog](https://keepachangelog.com/).
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/). Fix commits name the FIX ID.
- After the first public push, changes reach `main` through pull requests with passing CI. A second maintainer approves once one exists.
- A pull request states what changed, how it was tested, and any related FIX or ADR.
- `CONTRIBUTING.md` explains setup, branch names, tests, pack authoring and review.
- Choose licenses before accepting outside contributions.

### Fix record: docs/fixes/FIX-0000-template.md

```markdown
# FIX-NNNN: short title

- Status: Open | Blocked | Fixed
- Opened:            Closed:
- Phase:
- System and tool versions:
- Found by: local run | test | CI | installer | user report

## Symptom
## Failed command and key error
Full output: logs/FIX-NNNN.log
## Steps to reproduce
## Root cause and evidence
## Attempts
Keep failed attempts, each with its result.
## Fix
Files changed and why.
## Verification
Commands re-run and their real output.
## Regression test
## Prevention
## Commit
```

One record covers one distinct failure. A recurring failure reopens its record. Records are never deleted.

## AI IDE build prompts

Start by setting up the `Assemble-App` project folder, then approve one phase at a time.

1. Create an empty folder named `Assemble-App`. The hyphen avoids path problems that spaces can cause in build scripts.
2. Export this doc as Markdown and save it in that folder as `SPEC.md`.
3. Open the folder in your IDE, start a new agent chat and paste the Phase 0 prompt.
4. Check each phase report and run what it built. Reply "approved", then paste the next prompt.

### Where the folder goes

| System | Workspace path | Where to save the exported spec first |
| --- | --- | --- |
| Windows | `C:\Dev\Assemble-App\` | `C:\Dev\Assemble-App\SPEC.md` |
| macOS | `/Users/<your-name>/Dev/Assemble-App/` | `/Users/<your-name>/Dev/Assemble-App/SPEC.md` |

Keep it outside OneDrive, iCloud Drive and other synced folders, which can interfere with build files. After Phase 0 the spec lives at `Assemble-App/assemble/docs/SPEC.md`.

### Where to paste the prompts

Paste each whole prompt block into the agent chat, with `Assemble-App` as the open folder. Use a new chat for each phase.

| Tool | Open the project | Paste into | Rules it loads |
| --- | --- | --- | --- |
| Cursor | Open Folder, choose `Assemble-App` | Agent chat | Root [`AGENTS.md`](https://cursor.com/help/customization/rules.md) |
| Claude Code | Run `claude` inside `Assemble-App` | The session prompt | [`CLAUDE.md`, which imports `AGENTS.md`](https://code.claude.com/docs/en/memory) |
| GitHub Copilot | Open the folder in your editor | Chat in agent mode | [`AGENTS.md`, where the feature supports it](https://docs.github.com/en/copilot/concepts/prompting-and-context/custom-instructions) |
| Another tool | Open the folder | Its agent chat | Check its documentation |

Every prompt after Phase 0 also tells the agent to read the rules, in case a tool does not load them itself. Do not paste prompts into a terminal.

### Phase order

| Phase | Result you can check |
| --- | --- |
| N0 Part A alignment | Audited real code, Part A rules recorded here, real paths recorded in `docs/AUDIT.md` |
| 0 Project setup | Folder tree, two git repositories, rules file, tool check |
| 1 Blueprint review | Answered questions and an approved plan |
| 2 App skeleton | An empty app window opens |
| 3 Sandboxed runners | Isolation tests pass |
| 4 Starter mission | One mission playable offline |
| 5 Content packs | First sector mission in three versions |
| 6 Pack delivery | A path downloads and verifies |
| 7 Path setup and queue | Learner chooses a path and sectors |
| 8 Passport, backup, mentor | Evidence exports and restores |
| 9 Content and release | Installers and acceptance results |

Diagrams may not carry into the Markdown export. The text and tables hold the build requirements.

### Project rules

Phase 0 copies this block into assemble/`AGENTS.md`; you do not paste it separately.

```text
You are building Assemble. assemble/docs/SPEC.md is the source of truth.
Read all of it before starting any phase.

Product promise: learners develop thinking, judgment and practical capability.
Assemble is one desktop app that downloads the learner's chosen career path.
It is not a coding-puzzle app, a quiz bank or a course platform.

Workspace
- Assemble-App/ holds two separate git repositories: assemble/ and assemble-packs/.
- Work only inside Assemble-App/. Add no other top-level folders.
- docs/ means assemble/docs/.

Scope
1. Build only the approved phase. Then report and wait for "approved".
2. MVP path: SDE Backend, Entry band, Banking and Healthcare. Add no other paths.
3. One application. Paths and sectors are packs; app code never names one.
4. Add no feature, service or dependency the spec does not need.

Safety
5. Follow every rule under "Hard rules". If one cannot be met, stop and ask.
6. Treat packs, downloads and learner code as untrusted input.
7. No accounts, telemetry, cloud services or network calls beyond the spec.
8. Never commit private keys or secrets.
9. Ask before installing system software, creating a remote repository,
   pushing or publishing.

It must run
10. From Phase 2 on, the app must launch from a fresh clone after every phase.
11. Keep one command each for setup, run, test and build. Pin versions.
12. Check official documentation before using an API. Do not invent APIs.
13. Add tests with each feature. Run all tests and show the real output.
14. Never present mocks, stubs or placeholders as finished work.
15. Never claim something works unless it was run. Write "not verified".
16. If a check fails, fix the cause. Do not delete or weaken the test.
17. Commit working changes only when the owner asks.

Decisions
18. If the spec is silent or inconsistent, ask. Log answers in docs/DECISIONS.md.

Records
19. After every phase, add an entry to docs/BUILD_LOG.md, update CHANGELOG.md and
    README.md, and record proof in docs/ACCEPTANCE.md.
20. When a setup, build, test, run, CI or installer command fails, open or reopen a
    record under docs/fixes/ and save the output before editing code.
21. State the root cause before fixing. After three failed attempts, mark the record
    Blocked and ask me.
22. Propose architecture changes in docs/adr/ and wait for my approval.
23. Use Conventional Commits. Fix commits name the FIX ID.
24. Keep docs/ARCHITECTURE.md and README.md matching the code.

Phase report (end every phase with this)
## Done
## Run
## Not verified
## Fixes
## Questions
## Next
```

### Phase N0: Part A alignment

```text
PHASE N0: PART A ALIGNMENT
First read assemble/AGENTS.md, all of assemble/docs/SPEC.md, and any existing
assemble/docs/AUDIT.md. Do not start Phase N1.

Do
1. Record the owner's Part A rules in assemble/docs/SPEC.md as authoritative.
2. Create or update assemble/docs/AUDIT.md from the real code. It must name the real
   paths for navigation, screens, AI, speech, network and safety work, and every place
   where this SPEC or an old prompt disagrees with the implementation.
3. Add decisions to assemble/docs/DECISIONS.md. Ask before installing any dependency.
4. Change no application code in N0. Commit nothing unless the owner asks.
5. Run all tests, typecheck, lint and the app build; launch the app; update
   BUILD_LOG.md, CHANGELOG.md, README.md and ACCEPTANCE.md.

Done when: the owner's rules are recorded, the real code paths are auditable, and the
phase report uses the exact Part A headings. End with the phase report.
```

### Phase 0: project setup

```text
PHASE 0: PROJECT SETUP
You are in the workspace folder Assemble-App/. It should contain only SPEC.md.
Read all of SPEC.md first, especially "Repository layout", "Build records and
contributor standards" and "Project rules".

Ask me these before creating anything
- Which license for code, and which for content packs?
- What are the GitHub owner, maintainer name, and contact address for conduct
  and security reports?
If I answer "later", record it as open in docs/DECISIONS.md. Create no LICENSE
file and leave contacts marked "to be decided".

Do
1. If other files exist, list them and ask before touching them.
2. Create the folders in "Repository layout" and every file marked (P0). Do not
   create files marked for later phases. Give each folder that would be empty a
   short README.md naming its purpose and the phase that fills it.
3. Move SPEC.md to assemble/docs/SPEC.md.
4. Copy the "Project rules" block word for word into assemble/AGENTS.md.
   Root AGENTS.md says: Before any task, read and follow assemble/AGENTS.md.
   Root CLAUDE.md contains: @assemble/AGENTS.md
   assemble/CLAUDE.md contains: @AGENTS.md
   assemble-packs/AGENTS.md says to follow ../assemble/AGENTS.md and lists the
   pack rules from the spec.
   If my IDE uses another rules file, make it point to assemble/AGENTS.md.
   Follow those rules from now on.
5. Write each (P0) document with real content taken from the spec. Where something
   is undecided or unbuilt, say so. Invent no commands, results or contacts.
   Use the official Contributor Covenant text for CODE_OF_CONDUCT.md. If you
   cannot fetch it, ask me to add it.
6. Create docs/fixes/FIXLOG.md with columns ID, date, phase, symptom, status,
   record, commit. Copy the fix record template from the spec.
7. Add the issue forms, pull request template and CODEOWNERS (owner from my answer).
8. Add .gitignore (dependencies, build output, local databases, secrets, private
   keys), .gitattributes (LF line endings) and .editorconfig to each repository.
   Make sure .gitignore does not exclude docs/fixes/logs/.
9. Write scripts/check-tools.ps1 and check-tools.sh and run the one for this system.
   Check Git, Node.js LTS with npm, and Rust stable through rustup (1.90 or later).
   Windows: Microsoft C++ Build Tools (Desktop development with C++) and WebView2.
   macOS: Xcode Command Line Tools.
   Confirm against https://v2.tauri.app/start/prerequisites/ and record each
   version in docs/SETUP.md.
10. Add the first docs/BUILD_LOG.md entry.
11. Run git init in assemble/ and assemble-packs/. Commit each with
    "chore: set up project". Create no remote and push nothing.

Do not write application code or add dependencies.

Done when
- The tree matches the spec for all (P0) items. Show it.
- git status is clean in both repositories.
- Every tool has a recorded version, or is marked missing with install steps.
End with the phase report.
```

### Phase 1: blueprint review

```text
PHASE 1: BLUEPRINT REVIEW
First read assemble/AGENTS.md and assemble/docs/SPEC.md.
Do not write code.

Return
- ambiguities, contradictions and assumptions, each with a recommended answer
- module boundaries, data ownership and interfaces between modules
- security, sandbox and offline risks, and how you will test each
- the files and dependencies you plan to add in Phase 2
- the language you recommend for pack-cli, and why

After I answer, record the decisions in docs/DECISIONS.md.
Done when: my answers are recorded and I have approved the plan.
End with the phase report.
```

### Phase 2: app skeleton

```text
PHASE 2: APP SKELETON
First read assemble/AGENTS.md and assemble/docs/SPEC.md.
Requires: tools from Phase 0 installed; plan from Phase 1 approved.

Do
1. Scaffold one Tauri 2 app with React, TypeScript and Vite inside assemble/,
   matching the layout. Move generated files if the tool creates its own folder.
2. Load app/app.config.yaml.
3. Add routes Setup, Downloads, Diagnostic, Mission Board, Workspace and Passport,
   each visibly labeled "not built yet".
4. Add local logging.
5. Pin versions and commit lockfiles.
6. Document the setup, run, test and build commands in assemble/README.md.
7. Add .github/workflows/ci.yml to test and build Windows and macOS installers,
   and dependabot.yml.

Done when
- From a fresh clone, all four commands succeed and the app window opens.
- CI builds both installers, or this is marked "not verified" with the reason.
End with the phase report.
```

### Phase 3: sandboxed runners

```text
PHASE 3: SANDBOXED RUNNERS
First read assemble/AGENTS.md and assemble/docs/SPEC.md.
Do
1. Write a short spike proving isolation before building further.
2. Bundle Pyodide (with sqlite3) and SQLite WASM inside the app.
3. Run learner code in Web Workers with a time limit and termination.
4. Block network access, host files and Tauri commands.
5. Add .github/workflows/security.yml for dependency and secret checks.

Done when: tests inside the built app prove each block works offline, and an
infinite loop ends while the interface stays responsive.
End with the phase report.
```

### Phase 4: starter mission

```text
PHASE 4: STARTER MISSION, END TO END
First read assemble/AGENTS.md and assemble/docs/SPEC.md.
Do
1. Write the pack.yaml and mission.yaml schemas.
2. Author one tutorial mission in assemble/starter-pack/ with a reference solution.
3. Build the bundled-pack loader and SQLite storage with migrations.
4. Build the three-pane Workspace and all seven mission steps, with requestable
   evidence, line citation, autosave, hints and scoring. Open the starter
   mission from the first screen.
5. Keep answer keys out of the webview until the matching step is submitted.

Done when
- The installed app completes the starter mission offline.
- The starter code fails the critical tests and the reference solution passes.
- Tests cover a pass, each dimension failing and a critical test failure.
- Progress resumes after restart.
End with the phase report.
```

### Phase 5: content packs

```text
PHASE 5: CONTENT PACKS
First read assemble/AGENTS.md and assemble/docs/SPEC.md.
Do
1. In assemble-packs/, author foundation.software, domain.sde, sde.backend with its
   diagnostic, the general, Banking and Healthcare sector packs, and the
   "Stop duplicate writes" template.
2. Build pack-cli validate and verify using the same runtime as the app.
3. Build a basic Mission Board that lists each installed mission version.
4. Let developer builds load unsigned packs from the local folder.
5. Add assemble-packs/.github/workflows/validate.yml.

Done when: broken fixtures are rejected with clear errors, starter code fails the
critical tests, the solution passes, and all three versions play in the app.
End with the phase report.
```

### Phase 6: pack delivery

```text
PHASE 6: PACK DELIVERY
First read assemble/AGENTS.md and assemble/docs/SPEC.md.
Do
1. Implement "Install and path downloads": pack-cli sign and publish, catalog fetch,
   signature and checksum checks, dependency resolution, staging, safe unpack,
   atomic activation, update, removal and offline bundle import.
2. Build a basic Downloads screen that installs the fixed MVP path.
3. Use a test key and a test release repository. Ask me before publishing.
4. Add assemble-packs/.github/workflows/publish.yml with a manual approval step.

Done when: each pack-related failure table row has a passing test, and a clean
install downloads the MVP path and then plays it with networking disabled.
End with the phase report.
```

### Phase 7: path setup and queue

```text
PHASE 7: PATH SETUP AND QUEUE
First read assemble/AGENTS.md and assemble/docs/SPEC.md.
Do
1. Build Setup: domain, specialization, band, 0 to 2 sectors, download size and
   limited-coverage warning. Show unavailable paths as "coming later".
2. Connect Setup to Downloads.
3. Build the five-question diagnostic and path switching.
4. Apply the Queue rules to the Mission Board.

Done when: tests cover zero, one and two sectors, unmet capabilities, one side
running out, bridge eligibility and switching without losing progress.
End with the phase report.
```

### Phase 8: passport, backup and mentor

```text
PHASE 8: PASSPORT, BACKUP AND MENTOR
First read assemble/AGENTS.md and assemble/docs/SPEC.md.
Do
1. Build the evidence passport with HTML export that prints to PDF.
2. Build backup, restore and diagnostics export.
3. Add the mentor interface: "none" by default, "ollama" on localhost with a
   configurable model. It counts as hint use and never scores.

Done when: restore works on a clean profile, everything works with Ollama stopped,
and a test proves mentor requests contain no answer key or reference answer.
End with the phase report.
```

### Phase 9: content and release

```text
PHASE 9: CONTENT AND RELEASE
First read assemble/AGENTS.md and assemble/docs/SPEC.md.
Do
1. Author the remaining two templates and the bridge mission, and verify each.
2. Add signed app updates with the Tauri updater and .github/workflows/release.yml.
3. Prepare Windows signing and macOS notarization. List the credentials you need.
4. Run the full MVP acceptance checklist and record it in docs/ACCEPTANCE.md.

Done when: every item passes on the named systems, or is reported as failing or
not verified with the reason. Ask before publishing a release.
End with the phase report.
```

### Fix mode: paste when anything breaks

Paste this into the same tool, fill in the three blanks, and do not continue the phase until the record is closed or marked Blocked. Remove passwords and keys from output before pasting.

```text
FIX MODE
First read assemble/AGENTS.md and assemble/docs/fixes/FIXLOG.md.

Failed command or action:
<paste here>
Full output or what you saw:
<paste here>
Operating system and current phase:
<fill in>

Do
1. Check FIXLOG.md. If this failure has a record, reopen it. Otherwise create
   docs/fixes/FIX-NNNN-short-name.md from the template and add an index row.
2. Save the output to docs/fixes/logs/FIX-NNNN.log without secrets or home paths.
3. Reproduce the failure. If you cannot, record that, stop and ask me.
4. State the root cause with evidence before changing any file of code.
5. Make the smallest change that removes the cause. Add a regression test where
   one is possible.
6. Do not delete or weaken tests, disable checks or upgrade unrelated packages.
7. Re-run the failed command and the full test command. Record the real output.
8. Mark Fixed only when both pass. After three failed attempts, mark Blocked,
   summarize what was tried and ask me.
9. Update BUILD_LOG.md, and CHANGELOG.md if users are affected.
10. Commit as: fix: <summary> (FIX-NNNN)

Report the record ID, cause, files changed, proof and anything not verified.
```

## Open decisions and risks

The spec picks a default for each open question so building can start; change any during the Phase 1 review.

| Decision | Default used here |
| --- | --- |
| Distribution | One Assemble app; paths downloaded as packs |
| Pack delivery | Public GitHub Releases |
| Software path name | Assemble\_SDE |
| Analytics naming | Assemble\_Analytics, not Assemble\_Data |
| Networking and SRE | One family, Assemble\_NetSRE |
| FDE | Its own path family, reusing SDE foundations |
| Number of sectors | Up to two |
| Target learner | Students through working professionals; Entry band first |
| First release | SDE Backend, Banking and Healthcare |
| AI mentor | Optional |
| Price and license | Undecided |
| Name availability (trademark, domain) | Not checked |

| Risk | Mitigation |
| --- | --- |
| Authoring good missions is the main cost | Templates plus sector vocabulary; pilot the MVP set before scaling |
| Each experience band needs new content | Ship Entry only until pilots confirm the format |
| Swapping words may not feel like a real sector | Sector datasets, constraints, bridge missions and expert review |
| Sector content could be wrong | Packs stay marked draft until a domain expert reviews them |
| Remote AI APIs add cost, latency and privacy surface | AI is optional, hint-only, and never grades; keys stay in the OS keychain |
| Judgment is hard to score offline | Structured decisions plus clearly labeled self-review |
| Public packs expose answer keys; local scores can be edited | Present the passport as self-reported evidence |
| A stolen signing key could publish bad packs | Keep keys in CI secrets; plan key rotation |
| GitHub unreachable or blocked on a network | Offline bundle import |
| Browser runtimes limit realism | Add the lab adapter before infrastructure roles |
| Unsigned installers trigger OS warnings or are blocked | Budget for Windows signing and Apple notarization before sharing |
