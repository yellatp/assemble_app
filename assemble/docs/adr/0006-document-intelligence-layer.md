# 0006: Document intelligence layer

- Status: Accepted
- Date: 2026-12-14
- Phase: N5 (document management)
- Owner: @PY
- Related FIX or decision: Ollama removal (2026-12-14); AI architecture: remote APIs only (2026-12-14)

## Context

Assemble deals with a lot of text: the spec, architecture, ADRs, pack briefs, the ML
curriculum and the learner's own notes. An AI assistant that has to answer questions over
this corpus must not receive the whole repository, or whole files, on every request.

Three separate things must be understood independently:

- **Structure** — what a document contains: sections, hierarchy, diagrams, tables,
  references and relationships.
- **Location** — where the original document is stored: path, format and identity.
- **Context** — what a document is about, how it relates to other documents, and which
  parts are relevant to a request.

The AI runs through remote LLM APIs only (no local model runtime). The document layer must
therefore be a lightweight local index that prepares a compact, structured *document map*
to hand to those APIs, rather than a filesystem dump.

## Choice

Add a Rust module `assemble-core::docs` that maintains a **SQLite metadata and indexing
catalog**. Markdown files remain the source of truth; SQLite is a derived, rebuildable
search layer, not a second copy of content.

- One table per axis: `documents` (location), `sections` and `elements` and `references`
  (structure), plus `tags`/`doc_tags` and an FTS index over titles, headings and summaries
  (context/search).
- A content-hash–driven incremental indexer walks the configured document roots and
  upserts only changed files.
- `get_document_map(query)` returns a compact structured map (paths, headings, element
  types, related docs, ranked hits), and `get_section(path, anchor)` returns a bounded
  chunk — so the remote API receives a map plus the few relevant chunks, never whole files.
- A small **ASCII diagram DSL** (in fenced ` ```ascii ` blocks) plus a generator that
  renders high-level process/flow diagrams from a document's structure, for "how it works"
  before reading the full text.

Alternatives considered: a JSON file per document (rejected — no query/relationship layer,
scales poorly); embedding/vector store (rejected for now — remote API embeddings are an
optional later addition, only if the chosen API needs them); scanning the filesystem per
request (rejected — slow and gives the AI a dump, not a map).

## Consequences

Easier: bounded AI context and cost; fast relevance lookup; relationships and structure are
first-class; the map is language-agnostic and rebuildable from Markdown.

Harder: the indexer must handle Markdown edge cases (headings, fenced blocks, tables,
links); drift between Markdown and SQLite must be prevented via content hashes; a new
migration is required; the API surface must stay serializable for Tauri.

Must be verified: incremental re-index on hash change; map/query correctness; that no full
document is sent unless a section is explicitly requested; ASCII rendering determinism.

## Approval

Accepted 2026-12-14 (owner: "Lets proceed further"). D1 (Rust `docs` module, migration `0006_documents.sql`, Markdown indexer, query API and tests) is implemented and verified; D2 Tauri commands, D3 ASCII diagrams and D4 remote-API wiring remain gated phases.
