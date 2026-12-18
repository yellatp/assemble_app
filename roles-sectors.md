# Assemble — Role × Sector cardinality

> **Model superseded by `assemble/docs/CURRICULUM.md`; `catalog.yaml` is authoritative.** This file remains the
> full cardinality reference. The catalog has **16 families / 32 roles**, of which **3 are available**
> (`ai.ml-engineer`, `analytics.data-analyst`, `data-science.data-scientist`); the rest are **planned**
> (`available: false`). There are **six domain groups** and **five simulation types**. See
> `assemble/starter-pack/roles/domain-groups.yaml` for the sector → domain mapping and `catalog.yaml` for the
> available/planned split.

The single source of truth for every possible learner path. Author content against this
file, never against a mental model. One file, one matrix, one rule.

## Principle

A **role** is a discipline — the kind of work and the skills. A **sector** is a domain
lean — the context: data, vocabulary, constraints, and scenarios. Every role exists in
every sector. The sector changes the *content*, never the role.

A learner becomes "professional" in a role by clearing two kinds of missions:

1. **Core missions** — the role's discipline, sector-agnostic. These are the same
   everywhere (a Data Analyst always learns SQL, aggregation and dashboards).
2. **Sector-lean missions** — the role applied to a sector's real data and scenarios
   (a Data Analyst in Banking vs Insurance vs Supply Chain solves different problems).

No role should ever be reduced to "the same problem in every sector": the core is
shared, the sector lean is distinct.

## Cardinality

| Dimension | Count |
| --- | --- |
| Path families | 16 |
| Roles | 32 |
| Levels | 3 (Entry, Mid, Senior) |
| Sectors | 33 |
| Total combinations (role × level × sector) | 32 × 3 × 33 = **3,168** |

Content is authored per **role** (core) and per **role × sector** (lean), not per
combination of all three — level scales difficulty, it does not fork the problem.

## Path families → roles → core discipline

### Assemble SDE / SWE (`sde`)
| Role | Core discipline |
| --- | --- |
| Frontend Engineer | UI components, rendering, state, accessibility, performance |
| Backend Engineer | API design, data integrity, access control, query performance |
| Full Stack Engineer | End-to-end features, frontend + backend integration |
| Software Engineer | Design, correctness, testing, maintainability |
| Mobile Engineer | Mobile UI, platform integration, offline, app lifecycle |
| API Engineer | API contracts, versioning, auth, rate limiting, documentation |

### Assemble AI (`ai`)
| Role | Core discipline |
| --- | --- |
| AI Engineer | LLM apps, retrieval, embeddings, agents, evaluation |
| Machine Learning Engineer | Model building, evaluation, data, deployment |
| LLM Engineer | Prompts, fine-tuning, inference, guardrails |
| AI Agent Engineer | Tool use, planning, memory, agent evaluation |
| Computer Vision Engineer | Images, detection, segmentation, vision models |

### Assemble Analytics (`analytics`)
| Role | Core discipline |
| --- | --- |
| Data Analyst | SQL, aggregation, dashboards, storytelling |
| Business Analyst | Requirements, processes, metrics, stakeholders |
| Business Intelligence Analyst | Data models, KPIs, reporting tools, self-serve BI |

### Assemble Data Science (`data-science`)
| Role | Core discipline |
| --- | --- |
| Data Scientist | Statistics, modeling, experimentation, communication |
| Applied Scientist | Research, novel methods, rigor, production ML |

### Assemble Data Engineering (`data-engineering`)
| Role | Core discipline |
| --- | --- |
| Data Engineer | Pipelines, storage, orchestration, data quality |
| Analytics Engineer | Data modeling, transformation, tests, semantic layers |

### Assemble Cloud & DevOps (`cloud-devops`)
| Role | Core discipline |
| --- | --- |
| Cloud Engineer | Infrastructure, IaC, cost, cloud services |
| DevOps Engineer | CI/CD, automation, reliability, delivery |
| Site Reliability Engineer | SLOs, incident response, capacity, toil reduction |

### Assemble Cybersecurity (`cyber`)
| Role | Core discipline |
| --- | --- |
| Security Engineer | Threats, defense, detection, hardening |
| Application Security Engineer | Secure code, vulnerabilities, threat modeling, reviews |

### Assemble QA & Testing (`qa`)
| Role | Core discipline |
| --- | --- |
| QA Engineer | Test design, coverage, regression, defect reporting |
| Automation Test Engineer | Test automation, frameworks, CI integration, flake control |

### Assemble Tech Sales (`sales`)
| Role | Core discipline |
| --- | --- |
| Pre-sales Engineer | Discovery, technical demos, solution design, objection handling |
| Client Support | Troubleshooting, communication, escalation, documentation |
| Client Manager | Relationship management, retention, upselling, account planning |

### Assemble GTM (`gtm`)
| Role | Core discipline |
| --- | --- |
| GTM Engineer | Growth engineering, experimentation, instrumentation, activation |
| GTM Analyst | Funnel analysis, attribution, segmentation, reporting |
| GTM Strategist | Positioning, messaging, segmentation, launch planning |

### Coming-later families (no roles yet)
`design` (UI/UX & Design), `product` (Product Management), `blockchain`, `mobile`
(Mobile Engineering), `embedded` (Embedded Systems), `solutions` (Solutions Architecture).

## Levels

| Level | Meaning |
| --- | --- |
| Entry | Follow a defined process and apply the core discipline on guided tasks |
| Mid (Practitioner) | Own a system end-to-end and make trade-off judgments |
| Senior (Advanced) | Set direction, mentor, and handle ambiguity |

## Sectors (33) — the domain lean

| id | title | domain lean |
| --- | --- | --- |
| general | General | cross-domain business work |
| technology-software | Technology & Software | software products and platforms |
| banking | Banking | transfers, reconciliation, financial controls |
| financial-services | Financial Services | markets, lending, portfolios |
| fintech | FinTech | payments, digital banking, embedded finance |
| investment-capital-markets | Investment & Capital Markets | trading, funds, capital flows |
| insurance | Insurance | underwriting, claims, risk |
| crypto-blockchain | Cryptocurrency & Blockchain | wallets, chains, DeFi |
| healthcare | Healthcare | patients, care delivery, compliance |
| pharmaceuticals | Pharmaceuticals | drug development and regulation |
| biotechnology | Biotechnology | lab science and life-science data |
| retail-ecommerce | Retail & E-commerce | catalog, carts, fulfillment |
| manufacturing | Manufacturing | production lines, quality control |
| automotive | Automotive | vehicles, telemetry, mobility |
| telecommunications | Telecommunications | networks and connectivity |
| education | Education | learning products and outcomes |
| real-estate | Real Estate | listings, transactions, property |
| construction | Construction | projects, sites, safety |
| agriculture | Agriculture | farms, crops, supply |
| energy-utilities | Energy & Utilities | generation, grids, metering |
| oil-gas | Oil & Gas | extraction, refining, logistics |
| media-entertainment | Media & Entertainment | content, streaming, licensing |
| advertising-marketing | Advertising & Marketing | campaigns, attribution, audiences |
| travel-hospitality | Travel & Hospitality | bookings, journeys, guest experience |
| food-beverage | Food & Beverage | menus, orders, supply chains |
| logistics-supply-chain | Logistics & Supply Chain | routes, inventory, delivery |
| transportation-mobility | Transportation & Mobility | transit, fleets, routing |
| legal-services | Legal Services | contracts, cases, compliance |
| hr-recruitment | Human Resources & Recruitment | hiring, payroll, people data |
| professional-services | Professional Services | consulting and client delivery |
| cybersecurity | Cybersecurity | threats, detection, response |
| environmental-sustainability | Environmental & Sustainability | emissions, resources, reporting |
| mining-natural-resources | Mining & Natural Resources | extraction, safety, reserves |

## Content strategy (work around on these)

1. **Author core first.** Every role gets its discipline missions, sector-agnostic.
2. **Then sector lean.** For each role × sector that matters, add a mission using that
   sector's data and vocabulary. Start with the sectors that have real market demand
   (Banking, Insurance, FinTech, Healthcare, Retail, Technology & Software).
3. **Level scales difficulty.** Entry = guided stub + hints; Mid = fewer hints + more
   open decisions; Senior = ambiguity + trade-offs + mentorship.
4. **Never reuse one problem across roles.** A "fraud detection" problem belongs to
   Data Scientist (modeling), Data Engineer (pipeline), ML Engineer (deployment), and
   Security Engineer (detection) as *different* missions, not one mission re-labeled.

## Current content status

| Pack | Core missions | Sector-lean missions |
| --- | --- | --- |
| `sde.backend` | stop-duplicate-writes, close-unauthorized-access, fix-slow-search | banking + healthcare bridge (`patient-payment-plan`) |
| `ai.ml-engineer` | fitting-a-constant, fitting-a-line, gradient-descent | none yet |
| everything else | not authored | not authored |

## How to read this file in the app

The role catalog (`starter-pack/roles/catalog.yaml`) and sectors
(`starter-pack/roles/sectors.yaml`) are the machine-readable form of this file. When you
add a role or sector, update this file first, then the catalog.
