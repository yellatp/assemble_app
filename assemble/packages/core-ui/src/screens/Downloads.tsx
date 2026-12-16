import { ScreenFrame } from "./ScreenFrame";

export type DownloadsCatalogPack = {
  id: string;
  packType: string;
  version: string;
  minAppVersion: string;
  dependencies: Record<string, string>;
  url: string;
  sha256: string;
  sizeBytes: number;
};

export type DownloadsCatalog = {
  catalogVersion: number;
  packs: DownloadsCatalogPack[];
};

export type DownloadsInstalledPack = {
  packId: string;
  packType: string;
  version: string;
  sha256: string;
  state: string;
  installedAt: number;
};

export type DownloadsInstallReport = {
  catalogVersion: number;
  installedPackIds: string[];
  missionKeys: string[];
  deferredPackIds: string[];
  activated: boolean;
};

export type DownloadsRemovalReport = {
  packId: string;
  dependentPackIds: string[];
  progressRetained: boolean;
};

export type DownloadsReport = DownloadsInstallReport | DownloadsRemovalReport;

export type DownloadsProps = {
  catalog: DownloadsCatalog | null;
  installedPacks: DownloadsInstalledPack[];
  report: DownloadsReport | null;
  selectionSummary?: string | null;
  status: string;
  error: string | null;
  onFetch: () => void;
  onInstall: () => void;
  onUpdate: (packId: string) => void;
  onRemove: (packId: string, confirm: boolean) => void;
  onImportBundle: (bundlePath: string) => void;
};

export function DownloadsScreen({
  installedPacks,
  selectionSummary,
  status,
  error,
  onFetch,
  onInstall,
  onImportBundle,
}: DownloadsProps) {
  return (
    <ScreenFrame title="Downloads">
      <p className="downloads-status" role="status">
        {status}
      </p>
      {error ? (
        <p className="app-error downloads-error" role="alert">
          {error}
        </p>
      ) : null}
      <div className="target-summary">
        <strong>{selectionSummary ?? "No target selected."}</strong>
        <span>
          {installedPacks.length === 0
            ? "This target is not downloaded yet."
            : "This target is ready offline."}
        </span>
      </div>
      <div className="screen-actions">
        <button aria-label="Check for path content" onClick={onFetch} type="button">
          Check for path content
        </button>
        <button aria-label="Install selected path" onClick={onInstall} type="button">
          Install selected path
        </button>
      </div>
      <form
        className="downloads-import"
        onSubmit={(event) => {
          event.preventDefault();
          const input = event.currentTarget.querySelector<HTMLInputElement>(
            "input[name='bundlePath']",
          );
          onImportBundle(input?.value ?? "");
        }}
      >
        <label htmlFor="downloads-bundle-path">Offline bundle path</label>
        <input id="downloads-bundle-path" name="bundlePath" required type="text" />
        <button aria-label="Import offline bundle" type="submit">
          Import bundle
        </button>
      </form>
    </ScreenFrame>
  );
}
