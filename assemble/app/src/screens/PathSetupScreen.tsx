import { useCallback, useEffect, useState } from "react";
import {
  getSetupOptions,
  installSelectedPath,
  setPathSelection,
  type InstallReport,
  type SelectionInput,
  type SetupView,
} from "../mission-api";

const BAND_LABELS: Record<string, string> = {
  foundation: "Foundation",
  entry: "Entry",
  practitioner: "Mid",
  advanced: "Senior",
};

function errorMessage(error: unknown, fallback: string): string {
  const message =
    typeof error === "string" ? error : error instanceof Error ? error.message : undefined;
  return message?.trim() ? message : fallback;
}

function formatSize(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB"];
  let value = bytes / 1024;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${value.toFixed(1)} ${units[unit]}`;
}

function firstSelection(view: SetupView): SelectionInput | null {
  const family = view.families.find((item) => item.available);
  if (!family) return null;
  const domain = family.domains[0];
  const specialization = family.specializations.find((item) =>
    item.domainIds.includes(domain?.id ?? ""),
  );
  const band = specialization?.bands[0];
  if (!domain || !specialization || !band) return null;
  return {
    familyId: family.id,
    domainId: domain.id,
    specializationId: specialization.id,
    experienceBand: band,
    primarySector: null,
    secondarySector: null,
  };
}

export type PathSetupScreenProps = {
  onOpenMissions: () => void;
};

export function PathSetupScreen({ onOpenMissions }: PathSetupScreenProps) {
  const [view, setView] = useState<SetupView | null>(null);
  const [draft, setDraft] = useState<SelectionInput | null>(null);
  const [status, setStatus] = useState("Loading your path options…");
  const [error, setError] = useState<string | null>(null);
  const [report, setReport] = useState<InstallReport | null>(null);
  const [installing, setInstalling] = useState(false);

  useEffect(() => {
    let active = true;
    getSetupOptions()
      .then((next) => {
        if (!active) return;
        setView(next);
        setDraft(next.selection ?? firstSelection(next));
        setStatus("Choose your path, then download it.");
      })
      .catch((err) => {
        if (!active) return;
        setError(
          errorMessage(
            err,
            "We couldn't reach the pack catalog. Start the local catalog server, then try again.",
          ),
        );
        setStatus("");
      });
    return () => {
      active = false;
    };
  }, []);

  const commit = useCallback((next: SelectionInput) => {
    setDraft(next);
    setError(null);
    setStatus("Updating download size…");
    setPathSelection(next)
      .then((updated) => {
        setView(updated);
        setStatus("Choose your path, then download it.");
      })
      .catch((err) => {
        setError(errorMessage(err, "We couldn't save that selection."));
        setStatus("");
      });
  }, []);

  const install = useCallback(() => {
    setInstalling(true);
    setError(null);
    setStatus("Downloading and verifying your path…");
    installSelectedPath()
      .then((next) => {
        setReport(next);
        setStatus("");
        setInstalling(false);
      })
      .catch((err) => {
        setError(errorMessage(err, "The download failed. Nothing on this computer changed."));
        setStatus("");
        setInstalling(false);
      });
  }, []);

  if (report) {
    return (
      <section className="screen" aria-label="Path downloaded">
        <h2>Path downloaded</h2>
        <div className="target-summary">
          <strong>Your path is ready offline.</strong>
          <span>
            {report.installedPackIds.length} pack{report.installedPackIds.length === 1 ? "" : "s"}
            {" · "}
            {report.missionKeys.length} mission
            {report.missionKeys.length === 1 ? "" : "s"}
          </span>
        </div>
        {report.deferredPackIds.length > 0 ? (
          <p className="app-error" role="alert">
            Some packs are waiting for an app update: {report.deferredPackIds.join(", ")}
          </p>
        ) : null}
        <div className="screen-actions">
          <button onClick={onOpenMissions} type="button">
            Open missions
          </button>
        </div>
      </section>
    );
  }

  const availableFamilies = view?.families.filter((family) => family.available) ?? [];
  const family = availableFamilies.find((item) => item.id === draft?.familyId);
  const domains = family?.domains ?? [];
  const specializations = (family?.specializations ?? []).filter((item) =>
    item.domainIds.includes(draft?.domainId ?? ""),
  );
  const bands = specializations.find((item) => item.id === draft?.specializationId)?.bands ?? [];
  const selectedSectorIds = [draft?.primarySector, draft?.secondarySector].filter(
    (id): id is string => Boolean(id),
  );
  const coverageWarnings = (view?.limitedCoverage ?? []).filter((id) =>
    selectedSectorIds.includes(id),
  );

  const toggleSector = (sectorId: string) => {
    if (!draft) return;
    if (draft.primarySector === sectorId) {
      commit({ ...draft, primarySector: draft.secondarySector, secondarySector: null });
      return;
    }
    if (draft.secondarySector === sectorId) {
      commit({ ...draft, secondarySector: null });
      return;
    }
    if (draft.primarySector === null) {
      commit({ ...draft, primarySector: sectorId });
      return;
    }
    if ((view?.maxSectors ?? 0) >= 2 && draft.secondarySector === null) {
      commit({ ...draft, secondarySector: sectorId });
    }
  };

  return (
    <section className="screen" aria-label="Download path">
      <h2>Download path</h2>
      <p role="status">{status}</p>
      {error ? (
        <p className="app-error" role="alert">
          {error}
        </p>
      ) : null}
      {view && draft ? (
        <div className="setup-form">
          <label htmlFor="path-family">Path family</label>
          <select
            id="path-family"
            onChange={(event) => {
              const nextFamily = availableFamilies.find((item) => item.id === event.target.value);
              const nextDomain = nextFamily?.domains[0];
              const nextSpecialization = nextFamily?.specializations.find((item) =>
                item.domainIds.includes(nextDomain?.id ?? ""),
              );
              const nextBand = nextSpecialization?.bands[0];
              if (!nextFamily || !nextDomain || !nextSpecialization || !nextBand) return;
              commit({
                familyId: nextFamily.id,
                domainId: nextDomain.id,
                specializationId: nextSpecialization.id,
                experienceBand: nextBand,
                primarySector: null,
                secondarySector: null,
              });
            }}
            value={draft.familyId}
          >
            {(view.families ?? []).map((item) => (
              <option disabled={!item.available} key={item.id} value={item.id}>
                {item.available ? item.displayName : `${item.displayName} — Coming later`}
              </option>
            ))}
          </select>

          <label htmlFor="path-domain">Domain</label>
          <select
            id="path-domain"
            onChange={(event) => {
              const nextSpecialization = (family?.specializations ?? []).find((item) =>
                item.domainIds.includes(event.target.value),
              );
              commit({
                ...draft,
                domainId: event.target.value,
                specializationId: nextSpecialization?.id ?? draft.specializationId,
                experienceBand: nextSpecialization?.bands[0] ?? draft.experienceBand,
              });
            }}
            value={draft.domainId}
          >
            {domains.map((item) => (
              <option key={item.id} value={item.id}>
                {item.displayName}
              </option>
            ))}
          </select>

          <label htmlFor="path-specialization">Specialization</label>
          <select
            id="path-specialization"
            onChange={(event) => {
              const nextSpecialization = specializations.find(
                (item) => item.id === event.target.value,
              );
              commit({
                ...draft,
                specializationId: event.target.value,
                experienceBand: nextSpecialization?.bands[0] ?? draft.experienceBand,
              });
            }}
            value={draft.specializationId}
          >
            {specializations.map((item) => (
              <option key={item.id} value={item.id}>
                {item.displayName}
              </option>
            ))}
          </select>

          <label htmlFor="path-band">Experience band</label>
          <select
            id="path-band"
            onChange={(event) => commit({ ...draft, experienceBand: event.target.value })}
            value={draft.experienceBand}
          >
            {bands.map((band) => (
              <option key={band} value={band}>
                {BAND_LABELS[band] ?? band}
              </option>
            ))}
          </select>

          <fieldset className="setup-sectors">
            <legend>Sectors</legend>
            <label>
              <input
                checked={selectedSectorIds.length === 0}
                onChange={() => commit({ ...draft, primarySector: null, secondarySector: null })}
                type="radio"
              />
              No sector
            </label>
            {view.sectors.map((sector) => (
              <label data-sector-id={sector.id} key={sector.id}>
                <input
                  checked={selectedSectorIds.includes(sector.id)}
                  disabled={
                    !selectedSectorIds.includes(sector.id) &&
                    selectedSectorIds.length >= Math.max(view.maxSectors, 0)
                  }
                  onChange={() => toggleSector(sector.id)}
                  type="checkbox"
                />
                {sector.displayName}
              </label>
            ))}
          </fieldset>

          {coverageWarnings.length > 0 ? (
            <p className="setup-warning" role="status">
              Limited coverage: {coverageWarnings.join(", ")}
            </p>
          ) : null}

          <dl className="setup-download">
            <dt>Download size</dt>
            <dd>{formatSize(view.downloadSizeBytes)}</dd>
            <dt>Packs</dt>
            <dd>{view.selection?.packIds?.join(", ") ?? "No selection saved"}</dd>
          </dl>

          <div className="screen-actions">
            <button
              disabled={installing || view.selection === null}
              onClick={install}
              type="button"
            >
              {installing ? "Downloading…" : "Download path"}
            </button>
          </div>
        </div>
      ) : (
        <p className="empty-state">No path options are available yet.</p>
      )}
    </section>
  );
}
