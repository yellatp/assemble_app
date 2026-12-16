import { useState } from "react";
import { RunnerSpike } from "../RunnerSpike";
import { StarterProof } from "../StarterProof";
import {
  documentIndexStatus,
  getDocumentDiagram,
  getDocumentMap,
  reindexInstalledDocuments,
  type DocumentIndexStatus,
  type DocumentMap,
  type ReindexSummary,
} from "../document-api";

export function DiagnosticsChecks() {
  const [started, setStarted] = useState(false);
  const [docStatus, setDocStatus] = useState<DocumentIndexStatus | null>(null);
  const [summary, setSummary] = useState<ReindexSummary | null>(null);
  const [query, setQuery] = useState("");
  const [map, setMap] = useState<DocumentMap | null>(null);
  const [tree, setTree] = useState<{ path: string; text: string } | null>(null);
  const [docStatusText, setDocStatusText] = useState("");

  const loadStatus = async () => {
    try {
      setDocStatus(await documentIndexStatus());
      setDocStatusText("");
    } catch (reason) {
      setDocStatusText(reason instanceof Error ? reason.message : String(reason));
    }
  };

  const onReindex = async () => {
    setDocStatusText("Indexing documents…");
    try {
      const result = await reindexInstalledDocuments();
      setSummary(result);
      await loadStatus();
      setDocStatusText(
        `Indexed ${result.indexed}, skipped ${result.skipped}, pruned ${result.pruned}.`,
      );
    } catch (reason) {
      setDocStatusText(reason instanceof Error ? reason.message : String(reason));
    }
  };

  const onSearch = async () => {
    const trimmed = query.trim();
    if (!trimmed) return;
    setDocStatusText("Searching…");
    try {
      setMap(await getDocumentMap(trimmed, 10));
      setTree(null);
      setDocStatusText("");
    } catch (reason) {
      setDocStatusText(reason instanceof Error ? reason.message : String(reason));
    }
  };

  const onTree = async (path: string) => {
    try {
      const text = await getDocumentDiagram(path);
      setTree(text ? { path, text } : null);
      setDocStatusText(text ? "" : "No structure available.");
    } catch (reason) {
      setDocStatusText(reason instanceof Error ? reason.message : String(reason));
    }
  };

  return (
    <section className="screen settings-panel">
      <h1>Diagnostics</h1>
      <p className="empty-state">Technical checks run only when you ask for them.</p>
      <div className="screen-actions">
        <button disabled={started} onClick={() => setStarted(true)} type="button">
          Run checks
        </button>
      </div>
      {started ? (
        <>
          <RunnerSpike />
          <StarterProof />
        </>
      ) : null}

      <section className="diagnostics-docs">
        <h2>Document index</h2>
        <p>{docStatus ? `${docStatus.documentCount} documents indexed` : "Status not loaded."}</p>
        <div className="screen-actions">
          <button onClick={() => void loadStatus()} type="button">
            Refresh status
          </button>
          <button onClick={() => void onReindex()} type="button">
            Reindex installed packs
          </button>
        </div>
        {summary ? (
          <p>
            Last reindex: indexed {summary.indexed}, skipped {summary.skipped}, pruned{" "}
            {summary.pruned}.
          </p>
        ) : null}
        <div className="diagnostics-search">
          <input
            aria-label="Document query"
            onChange={(event) => setQuery(event.currentTarget.value)}
            placeholder="Search documents (e.g. verification)"
            value={query}
          />
          <button disabled={!query.trim()} onClick={() => void onSearch()} type="button">
            Search
          </button>
        </div>
        {map ? (
          <ul className="diagnostics-hits">
            {map.hits.length === 0 ? (
              <li>No matches.</li>
            ) : (
              map.hits.map((hit) => (
                <li key={hit.path}>
                  <strong>{hit.title}</strong> <code>{hit.score}</code>
                  <button onClick={() => void onTree(hit.path)} type="button">
                    Tree
                  </button>
                  <br />
                  <span>{hit.path}</span>
                </li>
              ))
            )}
          </ul>
        ) : null}
        {tree ? (
          <pre className="diagnostics-tree">
            <strong>{tree.path}</strong>
            {"\n"}
            {tree.text}
          </pre>
        ) : null}
        {docStatusText ? <p role="status">{docStatusText}</p> : null}
      </section>
    </section>
  );
}
