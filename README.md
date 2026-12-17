<p align="center">
  <img src="logo.png" alt="Assemble logo" width="200" />
</p>

<h1 align="center">Assemble</h1>

<p align="center"><strong>A Professional Capability Development Platform</strong></p>

<p align="center"><em>It's never too late to unlearn and re-learn.</em></p>

```
INITIATE → UNDERSTAND → BUILD → BREAK → FIX → REPEAT
    ↑                                                │
    └─────────────── unlearn & re-learn ─────────────┘
```

Assemble transforms learners into capable professionals — developers, ML engineers, data
scientists, and more — through real-world missions, AI-guided practice, technical
simulations, mock interviews, and demonstrable evidence of work.

Move beyond passive learning and puzzle-bank grinding. Develop the technical skills,
problem-solving ability, judgment, and professional confidence required to operate in
real-world environments.

**Learn by doing. Grow through practice. Graduate with evidence.**

---

## What it is

- **A native desktop application** — built with Tauri 2, React 19, and Rust, distributed as
  Windows `.exe` / `.msi` and macOS `.dmg` installers (Linux on the roadmap).
- **Structured career pathways** — a catalog of path families, roles, and sectors, each with
  its own AI guidance so practice always fits the profession and its industry.
- **Practical execution environments** — integrated Python and SQL runners (Pyodide and
  SQLite WASM) that execute learner code inside isolated Web Workers.
- **AI-powered mentorship** — bring your own API key and work with OpenAI, Anthropic, Gemini,
  DeepSeek, GLM, Qwen, OpenRouter, or any OpenAI-compatible provider; the assistant composes
  role- and sector-specific guidance.
- **Versioned, signed learning content** — foundation, specialization, sector, and bridge
  packs delivered and verified against a signed catalog.
- **Document intelligence** — a compact document-mapping layer that gives the AI assistant
  structured context instead of indiscriminate file dumps.
- **Privacy-conscious by design** — local execution, OS-keychain credential storage, and
  controlled data handling.

## Download

Prebuilt installers are published on the [releases page](https://github.com/yellatp/assemble_app/releases):

- **Windows 11** — `Assemble_<version>_x64-setup.exe` (NSIS installer) or
  `Assemble_<version>_x64_en-US.msi`.
- **macOS 13+** — `.dmg` installers for Apple silicon and Intel.

Installed builds check for updates automatically (signed updater). To build from source instead,
see [`assemble/README.md`](assemble/README.md).

## How it works

Assemble combines structured learning pathways, practical missions, technical execution
environments, and AI-guided feedback into one continuous professional-development loop:
**initiate** a task, **understand** the problem, **build** a solution, **break** and **fix**
it under realistic constraints, then **repeat** — each cycle unlearning bad habits and
re-learning better judgment.

Learners build capability through practice and leave with **evidence of what they can
actually do**, not just what they have memorized.

## Product, experience, and architecture

| Layer | What it means |
| --- | --- |
| **Product identity** | Professional capability development — what Assemble does and why it matters. |
| **User experience** | A desktop-native learning environment — how you install and use it. |
| **Technical philosophy** | Privacy-conscious, AI-powered architecture — how it works and protects your data. |

Privacy-conscious by design is an architectural advantage, not the whole identity: the
application runs locally while optional online services provide AI and content distribution.

- **Offline execution** — Python and SQL run on your machine; no cloud sandbox, no lag, works
  on a plane.
- **Your data stays yours** — progress, mission artifacts, and evidence live locally, not
  behind a SaaS subscription.
- **No vendor lock-in on AI** — bring your own API key, stored in the OS keychain.

## Repository layout

- `assemble/` — the desktop application: React/TypeScript frontend, Rust core, tooling and
  documentation.
- `assemble-packs/` — versioned career-path and sector content packs.

## Getting started

See [`assemble/README.md`](assemble/README.md) for prerequisites, setup, development and test
commands.

## Documentation

- [`assemble/docs/SPEC.md`](assemble/docs/SPEC.md) — product and build specification.
- [`assemble/docs/ARCHITECTURE.md`](assemble/docs/ARCHITECTURE.md) — system architecture.
- [`assemble/docs/ROADMAP.md`](assemble/docs/ROADMAP.md) — roadmap.
- [`assemble/docs/CURRICULUM.md`](assemble/docs/CURRICULUM.md) — curriculum and simulation model.
- [`assemble/docs/adr/`](assemble/docs/adr/) — architecture decision records.
- [`assemble/docs/SECURITY_MODEL.md`](assemble/docs/SECURITY_MODEL.md) — security model.
- [`assemble/docs/SETUP.md`](assemble/docs/SETUP.md) and
  [`assemble/docs/TESTING.md`](assemble/docs/TESTING.md) — contributor setup and testing.
- [`CONTRIBUTING.md`](CONTRIBUTING.md) — how to contribute roles and missions.

## Feature status

Legend: ✅ working · ⚠️ partial · 🔜 planned

| Area | Status | Notes |
| --- | --- | --- |
| Desktop app (Windows 11 + macOS 13+) | ✅ | Tauri 2 + React 19 + Rust |
| Linux installers | 🔜 | On the roadmap |
| Role onboarding (Data Analyst, Data Scientist, ML Engineer) | ✅ | Offline bundled packs |
| Mission flow (brief → investigate → decide → build → verify → defend → reflect) | ✅ | Synthetic data, planted flaws |
| Python + SQL sandbox (Pyodide / SQLite WASM) | ✅ | Isolated, timed, no network |
| Signed pack delivery + offline bundled install | ✅ | Ed25519 + SHA-256 verified |
| Document intelligence | ✅ | AI context, answer files excluded |
| AI mentor (hints + rubric feedback) | ⚠️ | Bring-your-own key; live calls unverified |
| Understanding-based scoring + sub-skill progress + next-mission recommendation | ✅ | Checklists are self-review, not score |
| Passport (code, reasoning, tests, hints, mentor use) + export | ✅ | Self-recorded, not certification |
| Backup / restore + diagnostics | ✅ | Local |
| Mock interviews | 🔜 | Planned |
| Voice (speech-to-text) | 🔜 | Planned |
| More roles and content packs | 🔜 | Planned |
| Public GitHub releases | ⚠️ | Needs owner signing keys + release URL |

## License

- Application source: see [`assemble/LICENSE`](assemble/LICENSE).
- Content packs: CC BY-SA 4.0, see [`assemble-packs/LICENSE`](assemble-packs/LICENSE).
