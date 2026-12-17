//! Document intelligence: a lightweight SQLite metadata and indexing layer over Markdown.
//!
//! Markdown files remain the source of truth. This module builds a derived, rebuildable
//! catalog in SQLite that models three axes — structure (sections, elements, references),
//! location (path, format, identity) and context (tags, relationships, relevance) — and
//! returns a compact *document map* instead of a filesystem dump.

use crate::error::{Error, Result};
use crate::packs::verify::encode_hex;
use crate::storage::Storage;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const SECTION_BODY_LIMIT: usize = 8000;

// ---------------------------------------------------------------------------
// Public view types (the shape handed to the AI)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentMap {
    pub query: String,
    pub hits: Vec<MapHit>,
    pub map: Vec<DocMapEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapHit {
    pub path: String,
    pub title: String,
    pub score: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocMapEntry {
    pub path: String,
    pub title: String,
    pub kind: String,
    pub format: String,
    pub sections: Vec<SectionEntry>,
    pub elements: Vec<ElementEntry>,
    pub related: Vec<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionEntry {
    pub level: u32,
    pub heading: String,
    pub anchor: String,
    pub order: u32,
    pub parent: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElementEntry {
    pub element_type: String,
    pub anchor: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionChunk {
    pub path: String,
    pub heading: String,
    pub anchor: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReindexSummary {
    pub indexed: usize,
    pub skipped: usize,
    pub pruned: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentIndexStatus {
    pub document_count: u64,
    pub last_updated: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagramLayout {
    TopDown,
    LeftToRight,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagramNode {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagramEdge {
    pub from: String,
    pub to: String,
}

// ---------------------------------------------------------------------------
// Parsed (internal) representation produced from one Markdown file
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedDocument {
    pub title: String,
    pub sections: Vec<ParsedSection>,
    pub elements: Vec<ParsedElement>,
    pub references: Vec<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedSection {
    pub level: u32,
    pub heading: String,
    pub anchor: String,
    pub order: u32,
    pub parent: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedElement {
    pub element_type: String,
    pub section_order: Option<u32>,
    pub anchor: String,
    pub summary: String,
    pub payload: String,
}

// ---------------------------------------------------------------------------
// Markdown parsing
// ---------------------------------------------------------------------------

/// Parse a Markdown document into its structural skeleton. The catalog keeps headings and
/// bounded element summaries/payloads, never the full prose.
pub fn parse_markdown(path: &str, content: &str, kind: &str, _format: &str) -> ParsedDocument {
    let lines: Vec<&str> = content.lines().collect();
    let mut sections: Vec<ParsedSection> = Vec::new();
    let mut elements: Vec<ParsedElement> = Vec::new();
    let mut references: Vec<String> = Vec::new();
    let mut title: Option<String> = None;
    let mut stack: Vec<(u32, u32)> = Vec::new();
    let mut current_section: Option<u32> = None;

    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim();

        if let Some(level) = heading_level(lines[i]) {
            let heading = lines[i][level..].trim().to_string();
            if title.is_none() && level == 1 {
                title = Some(heading.clone());
            }
            while stack
                .last()
                .is_some_and(|(top_level, _)| *top_level >= level as u32)
            {
                stack.pop();
            }
            let parent = stack.last().map(|(_, order)| *order);
            let order = sections.len() as u32;
            sections.push(ParsedSection {
                level: level as u32,
                anchor: slugify(&heading),
                heading,
                order,
                parent,
            });
            stack.push((level as u32, order));
            current_section = Some(order);
            i += 1;
            continue;
        }

        if trimmed.starts_with("```") {
            let info = trimmed.trim_start_matches('`').trim();
            let mut block_lines: Vec<&str> = Vec::new();
            let mut j = i + 1;
            while j < lines.len() && !lines[j].trim().starts_with("```") {
                block_lines.push(lines[j]);
                j += 1;
            }
            let element_type = if info.contains("ascii") || info.contains("mermaid") {
                "diagram"
            } else {
                "code"
            };
            let summary = block_lines
                .iter()
                .find(|line| !line.trim().is_empty())
                .map(|line| truncate(line.trim(), 120))
                .unwrap_or_default();
            elements.push(ParsedElement {
                element_type: element_type.to_string(),
                section_order: current_section,
                anchor: element_anchor(current_section, elements.len()),
                summary,
                payload: block_lines.join("\n"),
            });
            i = j + 1;
            continue;
        }

        if trimmed.starts_with('|') {
            let mut table_lines = vec![lines[i]];
            let mut j = i + 1;
            while j < lines.len() && lines[j].trim().starts_with('|') {
                table_lines.push(lines[j]);
                j += 1;
            }
            if table_lines.len() >= 2 {
                elements.push(ParsedElement {
                    element_type: "table".to_string(),
                    section_order: current_section,
                    anchor: element_anchor(current_section, elements.len()),
                    summary: truncate(table_lines[0].trim(), 120),
                    payload: table_lines.join("\n"),
                });
                i = j;
                continue;
            }
        }

        for target in extract_link_targets(lines[i]) {
            if looks_like_path(&target) && !references.contains(&target) {
                references.push(target);
            }
        }

        i += 1;
    }

    let title = title.unwrap_or_else(|| fallback_title(path));
    let tags = derive_tags(path, kind);
    ParsedDocument {
        title,
        sections,
        elements,
        references,
        tags,
    }
}

fn element_anchor(section_order: Option<u32>, index: usize) -> String {
    format!(
        "element-{}-{}",
        section_order.map_or_else(|| "top".to_string(), |s| s.to_string()),
        index
    )
}

fn heading_level(line: &str) -> Option<usize> {
    let bytes = line.as_bytes();
    let mut hashes = 0;
    while hashes < bytes.len() && bytes[hashes] == b'#' {
        hashes += 1;
    }
    if hashes == 0 || hashes > 6 {
        return None;
    }
    if hashes < bytes.len() && bytes[hashes] != b' ' {
        return None;
    }
    Some(hashes)
}

fn slugify(heading: &str) -> String {
    let mut slug = String::new();
    let mut pending_dash = false;
    for character in heading.trim().chars() {
        if character.is_alphanumeric() || character == '_' {
            slug.push(character.to_ascii_lowercase());
            pending_dash = false;
        } else if character.is_whitespace() || character == '-' {
            if !pending_dash && !slug.is_empty() {
                slug.push('-');
            }
            pending_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        "section".to_string()
    } else {
        slug
    }
}

fn extract_link_targets(line: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let mut offset = 0;
    while offset < line.len() {
        let Some(open) = line[offset..].find('[') else {
            break;
        };
        let open_index = offset + open;
        let Some(close_rel) = line[open_index + 1..].find(']') else {
            break;
        };
        let close_index = open_index + 1 + close_rel;
        if line[close_index + 1..].starts_with('(')
            && let Some(paren_rel) = line[close_index + 2..].find(')')
        {
            let target = line[close_index + 2..close_index + 2 + paren_rel]
                .trim()
                .to_string();
            targets.push(target);
            offset = close_index + 2 + paren_rel + 1;
            continue;
        }
        offset = close_index + 1;
    }
    targets
}

fn looks_like_path(target: &str) -> bool {
    let lower = target.to_lowercase();
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with('#')
        || lower.starts_with("mailto:")
    {
        return false;
    }
    lower.contains('/')
        || lower.ends_with(".md")
        || lower.ends_with(".markdown")
        || lower.ends_with(".yaml")
        || lower.ends_with(".yml")
        || lower.ends_with(".json")
}

fn fallback_title(path: &str) -> String {
    path.rsplit(['/', '\\'])
        .next()
        .unwrap_or("document")
        .to_string()
}

fn derive_tags(path: &str, kind: &str) -> Vec<String> {
    let mut tags = vec![kind.to_string()];
    if let Some(stem) = path.rsplit(['/', '\\']).next() {
        let stem = stem.split('.').next().unwrap_or(stem).to_lowercase();
        if !stem.is_empty() && stem != kind {
            tags.push(stem);
        }
    }
    tags
}

fn classify_kind(path: &str) -> &'static str {
    let lower = path.to_lowercase();
    if lower.contains("/adr/") || lower.starts_with("adr/") {
        "adr"
    } else if lower.ends_with("spec.md") || lower.contains("/spec") {
        "spec"
    } else if lower.contains("mission") {
        "mission"
    } else if lower.contains("pack") {
        "pack"
    } else if lower.contains("curriculum")
        || lower.contains("/gen0")
        || lower.contains("/gen1")
        || lower.contains("/gen2")
        || lower.contains("/gen3")
    {
        "module"
    } else {
        "note"
    }
}

fn truncate(value: &str, maximum: usize) -> String {
    let mut out: String = value.chars().take(maximum).collect();
    if value.chars().count() > maximum {
        out.push('…');
    }
    out
}

/// Extract one section (heading plus its body up to the next same-or-higher heading) from
/// raw Markdown, so `get_document_section` serves a bounded chunk without re-indexing.
pub fn extract_section(content: &str, anchor: &str) -> Option<(String, String)> {
    let lines: Vec<&str> = content.lines().collect();
    let mut start: Option<usize> = None;
    let mut heading = String::new();
    let mut target_level = 0usize;
    for (index, line) in lines.iter().enumerate() {
        let Some(level) = heading_level(line) else {
            continue;
        };
        let text = line[level..].trim();
        match start {
            None => {
                if slugify(text) == anchor {
                    start = Some(index);
                    heading = text.to_string();
                    target_level = level;
                }
            }
            Some(begin) => {
                if level <= target_level {
                    let body = lines[begin + 1..index].join("\n");
                    return Some((heading, truncate(&body, SECTION_BODY_LIMIT)));
                }
            }
        }
    }
    if let Some(begin) = start {
        let body = lines[begin + 1..].join("\n");
        return Some((heading, truncate(&body, SECTION_BODY_LIMIT)));
    }
    None
}

// ---------------------------------------------------------------------------
// ASCII diagrams
// ---------------------------------------------------------------------------

/// Render a small node/edge diagram as deterministic ASCII art. `TopDown` draws a tree
/// (`├──`/`└──`), `LeftToRight` draws process chains (`[A] --> [B] --> [C]`). Inputs must be
/// acyclic; cycles are skipped.
pub fn render_ascii_diagram<'a>(
    nodes: &'a [DiagramNode],
    edges: &'a [DiagramEdge],
    layout: DiagramLayout,
) -> String {
    let mut label_of: HashMap<&'a str, &'a str> = HashMap::new();
    for node in nodes {
        label_of.insert(node.id.as_str(), node.label.as_str());
    }
    let mut children: HashMap<&'a str, Vec<&'a str>> = HashMap::new();
    for edge in edges {
        children
            .entry(edge.from.as_str())
            .or_default()
            .push(edge.to.as_str());
    }
    let mut has_parent: HashSet<&'a str> = HashSet::new();
    for edge in edges {
        has_parent.insert(edge.to.as_str());
    }
    let mut roots: Vec<&'a str> = nodes
        .iter()
        .map(|node| node.id.as_str())
        .filter(|id| !has_parent.contains(id))
        .collect();
    if roots.is_empty() {
        roots = nodes.iter().map(|node| node.id.as_str()).collect();
    }

    match layout {
        DiagramLayout::TopDown => {
            let mut lines = Vec::new();
            let mut visited: HashSet<&'a str> = HashSet::new();
            for (index, root) in roots.iter().enumerate() {
                if index > 0 {
                    lines.push(String::new());
                }
                render_tree(
                    &mut lines,
                    root,
                    &children,
                    &label_of,
                    "",
                    true,
                    true,
                    &mut visited,
                );
            }
            lines.join("\n")
        }
        DiagramLayout::LeftToRight => {
            let chains = collect_chains(&roots, &children, nodes);
            chains
                .into_iter()
                .map(|chain| {
                    chain
                        .into_iter()
                        .map(|id| format!("[{}]", label_of.get(id).copied().unwrap_or(id)))
                        .collect::<Vec<_>>()
                        .join(" --> ")
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_tree<'a>(
    lines: &mut Vec<String>,
    id: &'a str,
    children: &HashMap<&'a str, Vec<&'a str>>,
    label_of: &HashMap<&'a str, &'a str>,
    prefix: &str,
    is_last: bool,
    is_root: bool,
    visited: &mut HashSet<&'a str>,
) {
    if !visited.insert(id) {
        return;
    }
    let connector = if is_root {
        ""
    } else if is_last {
        "└── "
    } else {
        "├── "
    };
    let label = label_of.get(id).copied().unwrap_or(id);
    lines.push(format!("{prefix}{connector}{label}"));
    let child_prefix = if is_root {
        String::new()
    } else if is_last {
        format!("{prefix}    ")
    } else {
        format!("{prefix}│   ")
    };
    if let Some(kids) = children.get(id) {
        for (index, kid) in kids.iter().enumerate() {
            let last = index == kids.len() - 1;
            render_tree(
                lines,
                kid,
                children,
                label_of,
                &child_prefix,
                last,
                false,
                visited,
            );
        }
    }
}

fn collect_chains<'a>(
    roots: &[&'a str],
    children: &HashMap<&'a str, Vec<&'a str>>,
    nodes: &'a [DiagramNode],
) -> Vec<Vec<&'a str>> {
    let mut chains = Vec::new();
    let mut visited: HashSet<&'a str> = HashSet::new();
    let mut stack: Vec<&'a str> = roots.to_vec();
    while let Some(start) = stack.pop() {
        if !visited.insert(start) {
            continue;
        }
        let mut chain = vec![start];
        let mut current = start;
        while let Some(nexts) = children.get(current) {
            let Some(next) = nexts.first() else {
                break;
            };
            if !visited.insert(*next) {
                break;
            }
            chain.push(*next);
            for extra in nexts.iter().skip(1) {
                if !visited.contains(extra) {
                    stack.push(*extra);
                }
            }
            current = *next;
        }
        chains.push(chain);
    }
    for node in nodes {
        if !visited.contains(node.id.as_str()) {
            chains.push(vec![node.id.as_str()]);
            visited.insert(node.id.as_str());
        }
    }
    chains
}

// ---------------------------------------------------------------------------
// Storage-backed indexing and querying
// ---------------------------------------------------------------------------

fn modified_seconds(path: &Path) -> i64 {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

impl Storage {
    /// Walk each root for Markdown files and rebuild/update the catalog incrementally.
    pub fn reindex_roots(&self, roots: &[PathBuf]) -> Result<ReindexSummary> {
        let transaction = self.connection.unchecked_transaction()?;
        let mut indexed = 0usize;
        let mut skipped = 0usize;
        let mut seen: HashSet<String> = HashSet::new();

        for root in roots {
            let mut files: Vec<PathBuf> = Vec::new();
            collect_markdown(root, &mut files)?;
            for file in files {
                let path = canonical(&file)?;
                let content = fs::read_to_string(&path)?;
                let hash = encode_hex(Sha256::digest(content.as_bytes()).as_slice());
                seen.insert(path.clone());

                let stored_hash: Option<String> = transaction
                    .query_row(
                        "SELECT content_hash FROM document WHERE path = ?1",
                        [&path],
                        |row| row.get(0),
                    )
                    .optional()?;
                if stored_hash.as_deref() == Some(hash.as_str()) {
                    skipped += 1;
                    continue;
                }

                let parsed = parse_markdown(&path, &content, classify_kind(&path), "markdown");
                upsert_document(
                    &transaction,
                    &path,
                    &content,
                    &hash,
                    &parsed,
                    modified_seconds(Path::new(&path)),
                )?;
                indexed += 1;
            }
        }

        let pruned = prune_missing(&transaction, roots)?;
        transaction.commit()?;
        Ok(ReindexSummary {
            indexed,
            skipped,
            pruned,
        })
    }

    /// Return a compact document map: ranked hits plus each hit's structural skeleton.
    pub fn get_document_map(&self, query: &str, limit: usize) -> Result<DocumentMap> {
        let tokens: Vec<String> = query
            .split(|c: char| !c.is_alphanumeric())
            .filter(|token| !token.is_empty())
            .map(|token| token.to_lowercase())
            .collect();

        let mut scores: HashMap<i64, i64> = HashMap::new();
        for token in &tokens {
            let like = format!("%{token}%");
            score_rows(
                &self.connection,
                "SELECT id FROM document WHERE lower(title) LIKE ?1",
                &like,
                20,
                &mut scores,
            )?;
            score_rows(
                &self.connection,
                "SELECT doc_id FROM document_section WHERE lower(heading) LIKE ?1",
                &like,
                8,
                &mut scores,
            )?;
            score_rows(
                &self.connection,
                "SELECT doc_id FROM document_element WHERE lower(summary) LIKE ?1",
                &like,
                4,
                &mut scores,
            )?;
            score_rows(
                &self.connection,
                "SELECT ddt.doc_id FROM document_doc_tag ddt \
                 JOIN document_tag t ON t.id = ddt.tag_id WHERE lower(t.name) LIKE ?1",
                &like,
                12,
                &mut scores,
            )?;
        }

        let mut ranked: Vec<(i64, i64)> = scores.into_iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        ranked.truncate(limit.max(1));

        let mut hits = Vec::new();
        let mut map = Vec::new();
        for (doc_id, score) in ranked {
            let (path, title, kind, format) = document_row(&self.connection, doc_id)?;
            hits.push(MapHit {
                path: path.clone(),
                title: title.clone(),
                score,
            });
            map.push(build_map_entry(
                &self.connection,
                doc_id,
                path,
                title,
                kind,
                format,
            )?);
        }

        Ok(DocumentMap {
            query: query.to_string(),
            hits,
            map,
        })
    }

    /// Return a compact summary of the document catalog for diagnostics.
    pub fn document_index_status(&self) -> Result<DocumentIndexStatus> {
        let document_count: i64 =
            self.connection
                .query_row("SELECT COUNT(*) FROM document", [], |row| row.get(0))?;
        let last_updated: Option<i64> = self
            .connection
            .query_row("SELECT MAX(updated_at) FROM document", [], |row| {
                row.get::<_, Option<i64>>(0)
            })
            .optional()?
            .flatten();
        Ok(DocumentIndexStatus {
            document_count: document_count as u64,
            last_updated,
        })
    }

    /// Render a document's section hierarchy as a top-down ASCII tree, so a learner can see
    /// its structure at a glance without reading the full text.
    pub fn diagram_from_sections(&self, path: &str) -> Result<Option<String>> {
        let doc_id: Option<i64> = self
            .connection
            .query_row("SELECT id FROM document WHERE path = ?1", [path], |row| {
                row.get(0)
            })
            .optional()?;
        let Some(doc_id) = doc_id else {
            return Ok(None);
        };

        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        let mut statement = self.connection.prepare(
            "SELECT id, heading, parent_id FROM document_section \
             WHERE doc_id = ?1 ORDER BY ord",
        )?;
        let mut rows = statement.query([doc_id])?;
        while let Some(row) = rows.next()? {
            let id: i64 = row.get(0)?;
            let heading: String = row.get(1)?;
            let parent_id: Option<i64> = row.get(2)?;
            let node_id = format!("n{id}");
            nodes.push(DiagramNode {
                id: node_id.clone(),
                label: heading,
            });
            if let Some(parent) = parent_id {
                edges.push(DiagramEdge {
                    from: format!("n{parent}"),
                    to: node_id,
                });
            }
        }
        drop(rows);
        drop(statement);
        Ok(Some(render_ascii_diagram(
            &nodes,
            &edges,
            DiagramLayout::TopDown,
        )))
    }

    /// Return one bounded section body, read fresh from the Markdown source.
    pub fn get_document_section(&self, path: &str, anchor: &str) -> Result<Option<SectionChunk>> {
        let content = fs::read_to_string(path).map_err(|_| Error::NotFound(path.to_string()))?;
        let Some((heading, body)) = extract_section(&content, anchor) else {
            return Ok(None);
        };
        Ok(Some(SectionChunk {
            path: path.to_string(),
            heading,
            anchor: anchor.to_string(),
            body,
        }))
    }
}

fn collect_markdown(root: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    if !root.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            // Skip solution and reference directories entirely.
            if entry.file_name().to_string_lossy() == "solution"
                || entry.file_name().to_string_lossy() == "reference"
            {
                continue;
            }
            collect_markdown(&path, out)?;
        } else if path
            .extension()
            .is_some_and(|ext| ext == "md" || ext == "markdown")
            && !is_answer_file(&path)
        {
            out.push(path);
        }
    }
    Ok(())
}

fn is_answer_file(path: &Path) -> bool {
    let name = path
        .file_name()
        .map(|value| value.to_string_lossy())
        .unwrap_or_default();
    name == "reference.md" || name == "hints.md" || name == "reference_answer.md"
}

fn canonical(path: &Path) -> Result<String> {
    std::path::absolute(path)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .map_err(Error::from)
}

fn score_rows(
    connection: &Connection,
    sql: &str,
    like: &str,
    weight: i64,
    scores: &mut HashMap<i64, i64>,
) -> Result<()> {
    let mut statement = connection.prepare(sql)?;
    let mut rows = statement.query([like])?;
    while let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        *scores.entry(id).or_default() += weight;
    }
    Ok(())
}

fn document_row(connection: &Connection, id: i64) -> Result<(String, String, String, String)> {
    connection
        .query_row(
            "SELECT path, title, kind, format FROM document WHERE id = ?1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .map_err(Error::from)
}

fn upsert_document(
    connection: &Connection,
    path: &str,
    content: &str,
    hash: &str,
    parsed: &ParsedDocument,
    updated_at: i64,
) -> Result<()> {
    connection.execute("DELETE FROM document WHERE path = ?1", [path])?;
    connection.execute(
        "INSERT INTO document (path, format, title, kind, content_hash, size_bytes, updated_at) \
         VALUES (?1, 'markdown', ?2, ?3, ?4, ?5, ?6)",
        params![
            path,
            parsed.title,
            classify_kind(path),
            hash,
            content.len() as i64,
            updated_at
        ],
    )?;
    let doc_id = connection.last_insert_rowid();

    let mut section_ids: HashMap<u32, i64> = HashMap::new();
    for section in &parsed.sections {
        let parent_id = section
            .parent
            .and_then(|order| section_ids.get(&order).copied());
        connection.execute(
            "INSERT INTO document_section (doc_id, level, heading, anchor, ord, parent_id) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                doc_id,
                section.level as i64,
                section.heading,
                section.anchor,
                section.order as i64,
                parent_id
            ],
        )?;
        let section_id = connection.last_insert_rowid();
        section_ids.insert(section.order, section_id);
    }

    for element in &parsed.elements {
        let section_id = element
            .section_order
            .and_then(|order| section_ids.get(&order).copied());
        connection.execute(
            "INSERT INTO document_element \
             (doc_id, section_id, element_type, anchor, summary, payload) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                doc_id,
                section_id,
                element.element_type,
                element.anchor,
                element.summary,
                element.payload
            ],
        )?;
    }

    for target in &parsed.references {
        connection.execute(
            "INSERT OR IGNORE INTO document_reference (from_doc_id, to_path, ref_type, anchor) \
             VALUES (?1, ?2, 'link', '')",
            params![doc_id, target],
        )?;
    }

    for tag in &parsed.tags {
        connection.execute(
            "INSERT OR IGNORE INTO document_tag (name) VALUES (?1)",
            [tag],
        )?;
        let tag_id: i64 = connection.query_row(
            "SELECT id FROM document_tag WHERE name = ?1",
            [tag],
            |row| row.get(0),
        )?;
        connection.execute(
            "INSERT OR IGNORE INTO document_doc_tag (doc_id, tag_id) VALUES (?1, ?2)",
            params![doc_id, tag_id],
        )?;
    }

    Ok(())
}

fn prune_missing(connection: &Connection, roots: &[PathBuf]) -> Result<usize> {
    let mut ids_to_delete: Vec<i64> = Vec::new();
    let mut statement = connection.prepare("SELECT id, path FROM document")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        let path: String = row.get(1)?;
        let under_root = roots.iter().any(|root| {
            let root = root.to_string_lossy().replace('\\', "/");
            let root = root.trim_end_matches('/');
            path == root || path.starts_with(&format!("{root}/"))
        });
        if under_root && !Path::new(&path).exists() {
            ids_to_delete.push(id);
        }
    }
    drop(rows);
    drop(statement);
    let mut pruned = 0;
    for id in ids_to_delete {
        pruned += connection.execute("DELETE FROM document WHERE id = ?1", [id])?;
    }
    Ok(pruned)
}

fn build_map_entry(
    connection: &Connection,
    doc_id: i64,
    path: String,
    title: String,
    kind: String,
    format: String,
) -> Result<DocMapEntry> {
    let mut sections: Vec<SectionEntry> = Vec::new();
    let mut anchor_by_id: HashMap<i64, String> = HashMap::new();
    {
        let mut statement = connection.prepare(
            "SELECT id, level, heading, anchor, ord, parent_id FROM document_section \
             WHERE doc_id = ?1 ORDER BY ord",
        )?;
        let mut rows = statement.query([doc_id])?;
        while let Some(row) = rows.next()? {
            let id: i64 = row.get(0)?;
            let level = row.get::<_, i64>(1)? as u32;
            let heading: String = row.get(2)?;
            let anchor: String = row.get(3)?;
            let order = row.get::<_, i64>(4)? as u32;
            let parent_id: Option<i64> = row.get(5)?;
            let parent = parent_id.and_then(|pid| anchor_by_id.get(&pid).cloned());
            sections.push(SectionEntry {
                level,
                heading: heading.clone(),
                anchor: anchor.clone(),
                order,
                parent,
            });
            anchor_by_id.insert(id, anchor);
        }
    }

    let mut elements = Vec::new();
    {
        let mut statement = connection.prepare(
            "SELECT element_type, anchor, summary FROM document_element \
             WHERE doc_id = ?1 ORDER BY id",
        )?;
        let mut rows = statement.query([doc_id])?;
        while let Some(row) = rows.next()? {
            elements.push(ElementEntry {
                element_type: row.get(0)?,
                anchor: row.get(1)?,
                summary: row.get(2)?,
            });
        }
    }

    let mut related = Vec::new();
    {
        let mut statement =
            connection.prepare("SELECT to_path FROM document_reference WHERE from_doc_id = ?1")?;
        let mut rows = statement.query([doc_id])?;
        while let Some(row) = rows.next()? {
            related.push(row.get::<_, String>(0)?);
        }
    }

    let mut tags = Vec::new();
    {
        let mut statement = connection.prepare(
            "SELECT t.name FROM document_tag t \
             JOIN document_doc_tag ddt ON ddt.tag_id = t.id \
             WHERE ddt.doc_id = ?1 ORDER BY t.name",
        )?;
        let mut rows = statement.query([doc_id])?;
        while let Some(row) = rows.next()? {
            tags.push(row.get::<_, String>(0)?);
        }
    }

    Ok(DocMapEntry {
        path,
        title,
        kind,
        format,
        sections,
        elements,
        related,
        tags,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answer_files_are_excluded_from_the_index() {
        let dir = std::env::temp_dir().join(format!("assemble-docs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("missions/m1/solution")).unwrap();
        fs::write(dir.join("missions/m1/brief.md"), "brief").unwrap();
        fs::write(dir.join("missions/m1/hints.md"), "hint").unwrap();
        fs::write(dir.join("missions/m1/reference.md"), "answer").unwrap();
        fs::write(dir.join("missions/m1/solution/service.md"), "solution").unwrap();
        let mut out = Vec::new();
        collect_markdown(&dir, &mut out).unwrap();
        let names: Vec<String> = out
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert!(names.contains(&"brief.md".to_string()));
        assert!(!names.contains(&"hints.md".to_string()));
        assert!(!names.contains(&"reference.md".to_string()));
        assert!(!names.contains(&"service.md".to_string()));
        let _ = fs::remove_dir_all(&dir);
    }
}
