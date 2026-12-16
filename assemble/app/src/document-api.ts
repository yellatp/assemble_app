import { invoke } from "@tauri-apps/api/core";

export type DocumentIndexStatus = {
  documentCount: number;
  lastUpdated: number | null;
};

export type ReindexSummary = {
  indexed: number;
  skipped: number;
  pruned: number;
};

export type MapHit = {
  path: string;
  title: string;
  score: number;
};

export type SectionEntry = {
  level: number;
  heading: string;
  anchor: string;
  order: number;
  parent: string | null;
};

export type ElementEntry = {
  elementType: string;
  anchor: string;
  summary: string;
};

export type DocMapEntry = {
  path: string;
  title: string;
  kind: string;
  format: string;
  sections: SectionEntry[];
  elements: ElementEntry[];
  related: string[];
  tags: string[];
};

export type DocumentMap = {
  query: string;
  hits: MapHit[];
  map: DocMapEntry[];
};

export type SectionChunk = {
  path: string;
  heading: string;
  anchor: string;
  body: string;
};

export function documentIndexStatus(): Promise<DocumentIndexStatus> {
  return invoke<DocumentIndexStatus>("document_index_status");
}

export function reindexDocuments(roots: string[]): Promise<ReindexSummary> {
  return invoke<ReindexSummary>("reindex_documents", { roots });
}

export function reindexInstalledDocuments(): Promise<ReindexSummary> {
  return invoke<ReindexSummary>("reindex_installed_documents");
}

export function getDocumentMap(query: string, limit: number): Promise<DocumentMap> {
  return invoke<DocumentMap>("get_document_map", { query, limit });
}

export function getDocumentSection(path: string, anchor: string): Promise<SectionChunk | null> {
  return invoke<SectionChunk | null>("get_document_section", { path, anchor });
}

export function getDocumentDiagram(path: string): Promise<string | null> {
  return invoke<string | null>("get_document_diagram", { path });
}
