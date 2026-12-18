# scripts

Prerequisite checks, run once after a fresh clone (before `npm run setup`).

- `check-tools.ps1` (Windows) / `check-tools.sh` (macOS) — verify the pinned toolchain is present:
  Node `26.13.1`, npm `11.20.0` (`.nvmrc`, engines), Rust `1.100.0` (`rust-toolchain.toml`) on `PATH`.

They are not part of `npm test`/`npm run lint`. Current versions and commands live in the root
`AGENTS.md`; the code inventory is in `docs/index/`.
