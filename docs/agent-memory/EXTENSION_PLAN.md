# Extension plan — vendor-neutral agent layer (Phase 5)

Status: proposal. No blocking questions; implement after this file.

## a) Inventory of agent-facing files

| File | Vendor-specific? |
| --- | --- |
| `AGENTS.md` (root) | **neutral** — canonical router |
| `assemble/AGENTS.md`, `assemble-packs/AGENTS.md` | neutral — boundary-specific |
| `CLAUDE.md` (root), `assemble/CLAUDE.md` | **vendor-specific** (Claude-only one-line pointers, no knowledge) |
| `docs/STATUS.md`, `docs/agent-memory/{BLUEPRINT,REPORT}.md` | neutral |
| `docs/index/*` (generated) | neutral |
| `assemble/tools/{gen-code-index,check-code-index}.mjs` + `tools/README.md` | neutral (Node) |

Only the two `CLAUDE.md` files are vendor-specific; both are one-line pointers with no content, so
they are harmless adapters.

## b) Skill location

**`.agents/skills/assemble-repo/SKILL.md`** (repo root).

Why: Pi's documentation (`docs/skills.md`) states it supports the **Agent Skills specification**
and discovers `.agents/skills/` project directories (walked from the working directory through
ancestors to the repo root). `.agents/skills/` is the spec's portable project location, so it is
vendor-neutral. The skill is a directory with `SKILL.md` frontmatter (`name`, `description`).

- VERIFIED: Pi supports `.agents/skills/` and the Agent Skills spec (read `docs/skills.md`).
- UNCONFIRMED: which other specific tools (Claude Code, Cursor, etc.) auto-load `.agents/skills/` —
  the spec is cross-vendor, but per-tool support is not verifiable from this repo.

## c) Generator hardcoded assumptions → config

New file `assemble/tools/code-index.config.json`, read by `gen-code-index.mjs` and
`check-code-index.mjs`. Default values reproduce today's output byte-for-byte.

| Today (hardcoded) | Config key | Extension benefit |
| --- | --- | --- |
| `OUT_SUBDIR = "docs/index"` | `outDir` | move output dir |
| `IMAGE_EXT`, `SKIP_SUFFIX`, lockfile names | `ignore.imageExtensions`, `ignore.skipSuffixes`, `ignore.lockfiles` | new noise type |
| `subsystemOf()` prefix list | `subsystems[]` (prefix → name) | **add a package = one line** |
| `LANGUAGE_BY_EXT` | `languageByExtension` | new file type |
| `assemble_core::` + `crates/assemble-core/{src,tests}` | `rust.cratePrefix`, `rust.srcDir`, `rust.testsDir` | new crate |
| `app/src-tauri/src/commands.rs` | `tauriCommandsFile` | moved command file |
| `ROUTER_FILES` | `routerFiles[]` | new router file |
| `assemble-packs/` + `starter-pack/` (mission check scope) | `missionScopes[]` | new pack location |
| `solution/` + `src/` (flat/nested layout) | `missionLayout` | new layout |

Not moved (stay code): language/subsystem logic, symbol regexes, YAML/TOML parsing, the
`tests-map` heuristics — these are algorithms, not extension points.

## d) Extension points (what a contributor changes)

| Extension | Files to touch |
| --- | --- |
| New package / crate | 1 line in `code-index.config.json` (`subsystems[]`); nothing else — tests-map + files auto-discover |
| New pack type | nothing (generator reads `pack.yaml` `type` verbatim) |
| New mission layout | 1 line in `missionLayout` config |
| New Tauri command | nothing (auto-detected from `tauriCommandsFile`); 1 config line only if the file moves |
| New index file | edit `gen-code-index.mjs` (new collector + write call) |
| New check | edit `check-code-index.mjs` (new function + call) |
| New agent adapter | add a one-line pointer file (`CLAUDE.md`-style) → `AGENTS.md`; no knowledge |

## e) Risks and avoidance

- **Config drift** — a stale config would silently reclassify files. Avoided: `docs:check` already
  diffs regenerated output byte-for-byte, so any config change that alters output fails CI until
  committed.
- **Skill staleness** — a playbook citing a moved path would mislead. Avoided: extend `docs:check`
  to validate every skill-cited path against `git ls-files` + every playbook index query returns
  rows (Step 2.3).
- **Vendor lock-in** — a skill in a tool-specific location would tie the repo to one tool. Avoided:
  `.agents/skills/` (spec location) + `AGENTS.md` stays the neutral entry.
- **Over-engineering** — only config, one skill, one check extension, one guide, and pointer
  adapters are added; nothing is renamed, moved, or restructured.

No blocking questions.
