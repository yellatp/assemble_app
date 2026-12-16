CREATE TABLE IF NOT EXISTS document (
  id INTEGER PRIMARY KEY,
  path TEXT NOT NULL UNIQUE,
  format TEXT NOT NULL,
  title TEXT NOT NULL,
  kind TEXT NOT NULL,
  content_hash TEXT NOT NULL,
  size_bytes INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS document_section (
  id INTEGER PRIMARY KEY,
  doc_id INTEGER NOT NULL REFERENCES document(id) ON DELETE CASCADE,
  level INTEGER NOT NULL,
  heading TEXT NOT NULL,
  anchor TEXT NOT NULL,
  ord INTEGER NOT NULL,
  parent_id INTEGER REFERENCES document_section(id) ON DELETE SET NULL
);
CREATE INDEX IF NOT EXISTS idx_document_section_doc ON document_section(doc_id);

CREATE TABLE IF NOT EXISTS document_element (
  id INTEGER PRIMARY KEY,
  doc_id INTEGER NOT NULL REFERENCES document(id) ON DELETE CASCADE,
  section_id INTEGER REFERENCES document_section(id) ON DELETE SET NULL,
  element_type TEXT NOT NULL,
  anchor TEXT NOT NULL,
  summary TEXT NOT NULL,
  payload TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_document_element_doc ON document_element(doc_id);

CREATE TABLE IF NOT EXISTS document_reference (
  from_doc_id INTEGER NOT NULL REFERENCES document(id) ON DELETE CASCADE,
  to_path TEXT NOT NULL,
  ref_type TEXT NOT NULL,
  anchor TEXT NOT NULL,
  PRIMARY KEY (from_doc_id, to_path, ref_type, anchor)
);

CREATE TABLE IF NOT EXISTS document_tag (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE
);

CREATE TABLE IF NOT EXISTS document_doc_tag (
  doc_id INTEGER NOT NULL REFERENCES document(id) ON DELETE CASCADE,
  tag_id INTEGER NOT NULL REFERENCES document_tag(id) ON DELETE CASCADE,
  PRIMARY KEY (doc_id, tag_id)
);

INSERT OR IGNORE INTO schema_migration (version, applied_at) VALUES (6, strftime('%s', 'now'));
