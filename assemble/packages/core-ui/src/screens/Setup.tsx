import { useState } from "react";
import { ScreenFrame } from "./ScreenFrame";

export type SetupOptionView = {
  id: string;
  displayName: string;
  packId: string | null;
};

export type SetupSpecializationView = {
  id: string;
  displayName: string;
  packId: string;
  domainIds: string[];
  bands: string[];
};

export type SetupFamilyView = {
  id: string;
  displayName: string;
  available: boolean;
  domains: SetupOptionView[];
  specializations: SetupSpecializationView[];
};

export type SectorOptionView = {
  id: string;
  displayName: string;
};

export type PathSelectionDraft = {
  familyId: string;
  domainId: string;
  specializationId: string;
  experienceBand: string;
  primarySector: string | null;
  secondarySector: string | null;
  packIds?: string[];
};

export type SetupViewData = {
  families: SetupFamilyView[];
  sectors: SectorOptionView[];
  maxSectors: number;
  neutralPackId: string | null;
  selection: PathSelectionDraft | null;
  downloadSizeBytes: number;
  limitedCoverage: string[];
};

export type SetupProps = {
  view: SetupViewData | null;
  status: string;
  error: string | null;
  onSelect: (selection: PathSelectionDraft) => void;
  onContinue: () => void;
};

function firstSelection(view: SetupViewData): PathSelectionDraft | null {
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

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB"];
  let value = bytes / 1024;
  let unitIndex = 0;
  while (value >= 1024 && unitIndex < units.length - 1) {
    value /= 1024;
    unitIndex += 1;
  }
  return `${value.toFixed(1)} ${units[unitIndex]}`;
}

export function SetupScreen({ view, status, error, onSelect, onContinue }: SetupProps) {
  const [draft, setDraft] = useState<PathSelectionDraft | null>(() =>
    view ? (view.selection ?? firstSelection(view)) : null,
  );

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

  const commit = (next: PathSelectionDraft) => {
    setDraft(next);
    onSelect(next);
  };

  const toggleSector = (sectorId: string) => {
    if (!draft) return;
    if (draft.primarySector === sectorId) {
      commit({
        ...draft,
        primarySector: draft.secondarySector,
        secondarySector: null,
      });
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
      return;
    }
    commit({ ...draft, secondarySector: sectorId });
  };

  return (
    <ScreenFrame title="Setup">
      <p className="setup-status" role="status">
        {status}
      </p>
      {error ? (
        <p className="app-error setup-error" role="alert">
          {error}
        </p>
      ) : null}
      {view && draft ? (
        <div className="setup-form">
          <label htmlFor="setup-family">Path family</label>
          <select
            id="setup-family"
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
            {(view?.families ?? []).map((item) => (
              <option disabled={!item.available} key={item.id} value={item.id}>
                {item.available ? item.displayName : `${item.displayName} — Coming later`}
              </option>
            ))}
          </select>

          <label htmlFor="setup-domain">Domain</label>
          <select
            id="setup-domain"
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

          <label htmlFor="setup-specialization">Specialization</label>
          <select
            id="setup-specialization"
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

          <label htmlFor="setup-band">Experience band</label>
          <select
            id="setup-band"
            onChange={(event) => commit({ ...draft, experienceBand: event.target.value })}
            value={draft.experienceBand}
          >
            {bands.map((band) => (
              <option key={band} value={band}>
                {band}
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

          <div className="setup-actions">
            <button aria-label="Save path selection" onClick={() => commit(draft)} type="button">
              Save path
            </button>
            <button
              aria-label="Continue to downloads"
              disabled={view.selection === null}
              onClick={onContinue}
              type="button"
            >
              Continue to downloads
            </button>
          </div>
        </div>
      ) : (
        <p>No setup options are available.</p>
      )}
    </ScreenFrame>
  );
}
