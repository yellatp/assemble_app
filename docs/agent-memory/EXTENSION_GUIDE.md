# Extension guide

How to add to the repository without changing the agent layer's code. Facts live in the tracked
docs and `docs/index/`; this table only lists the exact files to touch. After any change run
`npm run docs:index` then `npm run docs:check`.

| Extension | Files to touch |
| --- | --- |
| New package / crate | one `subsystems[]` line in `assemble/tools/code-index.config.json`; the index auto-discovers it (files.jsonl + tests-map via imports/naming) |
| New pack type | nothing — `pack.yaml` `type` is read verbatim into `docs/index/missions.json` |
| New mission layout | set `missionLayout` in `assemble/tools/code-index.config.json` |
| New Tauri command | nothing — auto-detected from `tauriCommandsFile`; edit config only if the commands file moves |
| New index file | add a collector + a `writeJsonl`/`writeJson` call in `assemble/tools/gen-code-index.mjs` |
| New check | add a function + call in `assemble/tools/check-code-index.mjs` |
| New agent adapter | add a one-line pointer file (`@AGENTS.md`); no knowledge, nothing else |
| New skill | add `.agents/skills/<name>/SKILL.md`; `docs:check` auto-validates its cited paths and queries |
