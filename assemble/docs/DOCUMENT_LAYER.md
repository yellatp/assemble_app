# Document intelligence layer — design

Status: **Accepted; D1–D4 implemented** (ADR-0006 accepted 2026-12-14). D1 ships the Rust
`assemble-core::docs` module, migration `0006_documents.sql`, the Markdown indexer and the
`reindex_roots` / `get_document_map` / `get_document_section` query API (simple token-rank; FTS5
deferred). D2 ships five Tauri commands, a `document-api.ts` wrapper and a Document index panel.
D3 ships `render_ascii_diagram` (top-down tree and left-to-right process layouts),
`diagram_from_sections` and the `get_document_diagram` Tauri command. D4 ships `assemble-core::ai`
(remote, hints-only, OpenAI-compatible), `keyring`-backed keychain keys and the `ask_ai_hint`
command. Full narrative: this document (implementation in `crates/assemble-core/src/docs.rs`). The live remote call still needs one real-key
proof on the owner's machine, and Anthropic/Gemini wire formats remain follow-ups.

Goal: give an AI a **document map**, not a filesystem dump. Markdown stays the source of
truth; SQLite is the searchable metadata and indexing layer; the AI runs through remote
LLM APIs and receives only the map plus the few sections relevant to a request.

## 1. Three axes, one catalog

| Axis | Question answered | Where stored |
| --- | --- | --- |
| Structure | What does it contain? sections, hierarchy, diagrams, tables, refs, relationships | `sections`, `elements`, `references` |
| Location | Where is the original? path, format, identity | `documents` |
| Context | What is it about? how does it relate? which parts are relevant? | `tags`/`doc_tags`, `references`, FTS + ranking |

## 2. Data model (migration `0006_documents.sql`)

New tables (all additive; existing migrations untouched):

- `documents` — `id`, `path` (UNIQUE, relative), `format`, `title`, `kind`
  (`spec`/`adr`/`module`/`mission`/`pack`/`note`/`other`), `content_hash` (SHA-256),
  `size_bytes`, `updated_at`.
- `sections` — `id`, `doc_id`, `level`, `heading`, `anchor`, `order`,
  `parent_id` (self-reference for hierarchy).
- `elements` — `id`, `doc_id`, `section_id`, `element_type`
  (`diagram`/`table`/`code`/`reference`/`list`), `anchor`, `summary`, `payload_json`.
- `references` — `from_doc_id`, `to_doc_id`, `ref_type`
  (`link`/`depends_on`/`teaches`/`prerequisite_of`/`implements`), `anchor`, UNIQUE on the
  triple.
- `tags` and `doc_tags` — free-form tags for topical context.
- `doc_fts` — SQLite FTS5 virtual table over `title`, `heading`, `summary` and `tag`, for
  ranked search.

`content_hash` drives incremental re-indexing: a file is re-parsed only when its hash
changes. SQLite is derived and rebuildable; deleting the index file and re-running the
indexer must reproduce it exactly from Markdown.

## 3. Indexer (`assemble-core::docs::index`)

- Walks configured roots: Assemble `docs/`, pack `brief.md`/`README.md`/`reference.md`
  files, and (optionally, absolute path) the FDE curriculum.
- Parses Markdown: ATX/setext headings and hierarchy, fenced code blocks, pipe tables,
  inline/reference links, and ` ```ascii ` diagram blocks.
- Upserts documents, sections, elements, references and tags; prunes rows for files that
  disappeared.
- Pure Rust, no new network dependency. Headings/tables/links parsing reuses existing
  sanitizer/template code where possible.

## 4. Query API (what the AI receives)

`get_document_map(query: &str, limit: usize) -> DocumentMap`:

```json
{
  "query": "how does pack verification work",
  "hits": [
    { "path": "docs/ARCHITECTURE.md", "section": "#signed-delivery", "snippet": "…", "score": 0.9 }
  ],
  "map": [
    {
      "doc": { "path": "docs/SPEC.md", "title": "Assemble — Product and Build Specification", "kind": "spec", "format": "markdown" },
      "sections": [ { "level": 2, "heading": "Vision and principles", "anchor": "#vision-and-principles", "order": 1 } ],
      "elements": [ { "type": "diagram", "anchor": "#hierarchy", "summary": "product hierarchy: 4 levels" } ],
      "related": [ { "path": "docs/adr/0004-phase6-signed-pack-delivery.md", "why": "implements" } ]
    }
  ]
}
```

`get_section(path, anchor) -> Option<SectionChunk>` returns a bounded chunk (heading plus
its body, size-capped). The AI requests chunks explicitly; nothing sends a whole file by
default.

Wire rule: only `DocumentMap` + requested `SectionChunk`s cross the network to the remote
API. API keys live in the OS keychain; logs never contain document content.

## 5. ASCII diagrams

- Fenced ` ```ascii ` blocks are treated as first-class `diagram` elements (indexed and
  rendered monospace, unchanged).
- `render_ascii_diagram(nodes, edges, layout) -> String` renders a compact DSL into ASCII
  art (top-down flow and left-to-right process layouts) for high-level "how it works"
  overviews before the learner reads the full documentation.
- A generator `diagram_from_sections(doc_id)` sketches a document's section flow as an
  ASCII tree/flow, so a learner can see structure at a glance.

## 6. Tauri surface

- `list_document_roots`, `reindex_documents`, `get_document_map`, `get_document_section`,
  `render_ascii_diagram`.
- Diagnostic under Settings > Diagnostics: document count, last index time, stale-file
  count. Learner-facing UI never shows index internals.

## 7. Delivery phases (owner-gated)

| Phase | Work | Exit gate |
| --- | --- | --- |
| D1 | Rust `docs` module, migration 0005, Markdown indexer, unit tests | `cargo test`, `clippy`, `fmt` clean; index reproduces from Markdown |
| D2 | `get_document_map` + `get_document_section` + Tauri commands + tests | map/query correctness; no full-file sends |
| D3 | ASCII diagram DSL + renderer + generator + tests | deterministic rendering |
| D4 | Wire the map to a remote LLM API provider (hints/critique only) | map-based context, keychain keys, no local model |

## 8. Open questions for the owner

1. Which document roots does the indexer walk at first (Assemble `docs/` only, or also pack
   content and the FDE curriculum via absolute path)?
2. Is FTS5 acceptable, or should search start with a simpler `LIKE`/rank over headings?
3. Should the remote-API wiring (D4) be scoped now or deferred until after D1–D3?
