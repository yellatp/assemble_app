<p align="center">
  <img src="logo.png" alt="Assemble logo" width="200" />
</p>

<h1 align="center">Assemble</h1>

<p align="center"><strong>Initiate. Gradient. Propagate.</strong></p>

A local-first desktop app that turns learners into capable professionals — developers, ML
engineers, data scientists, and more — through real missions, mock interviews, and evidence
of work, not puzzle-bank grinding.

> Graduate with more than knowledge. Develop the thinking, judgment, and practical
> capabilities to operate in a professional environment.

## What it is

- **Tauri 2 + React 19 + Rust** desktop app with a blueprint-styled, paper-textured UI.
- A **career-path catalog**: 14 path families, 25 roles, 33 sectors, each with its own AI
  guidance.
- **Sandboxed runners** — Python (Pyodide) and SQL (SQLite WASM) in Web Workers, so learners
  run real code safely offline.
- **Versioned, signed content packs** — foundation, specialization, sector and bridge packs,
  delivered and verified against a signed catalog.
- **Bring-your-own-key AI assistant** — OpenAI, Anthropic, Gemini, DeepSeek, GLM, Qwen,
  OpenRouter, or any OpenAI-compatible API; keys stay in the OS keychain and the assistant
  composes role- and sector-specific guidance.
- A **document-intelligence layer** that hands the AI a compact document map instead of file
  dumps.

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
- [`assemble/docs/adr/`](assemble/docs/adr/) — architecture decision records.
- [`assemble/docs/SECURITY_MODEL.md`](assemble/docs/SECURITY_MODEL.md) — security model.
- [`assemble/docs/SETUP.md`](assemble/docs/SETUP.md) and
  [`assemble/docs/TESTING.md`](assemble/docs/TESTING.md) — contributor setup and testing.

## License

- Application source: see [`assemble/LICENSE`](assemble/LICENSE).
- Content packs: CC BY-SA 4.0, see [`assemble-packs/LICENSE`](assemble-packs/LICENSE).
