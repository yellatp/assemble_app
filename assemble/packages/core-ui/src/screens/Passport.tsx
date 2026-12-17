import { ScreenFrame } from "./ScreenFrame";

export type PassportAttemptView = {
  attempt: {
    missionId: string;
    missionVersion: string;
    step: string;
    hintsUsed: number;
    assisted: boolean;
    completed: boolean;
  };
  submissions: Array<{ step: string; payload: unknown; isScored: boolean }>;
  scores: Array<{ dimension: string; value: number; selfReviewed: boolean }>;
  checks: Array<{ test_id: string; passed: boolean }>;
};

export type PassportViewData = {
  profile: string;
  totalHintsUsed: number;
  selfReviewedCheckpoints: number;
  installedPacks: Array<{ packId: string; version: string; state: string }>;
  attempts: PassportAttemptView[];
};

export type PassportProps = {
  passport: PassportViewData | null;
  status: string;
  onPrint: () => void;
  onExport: () => void;
  onExportBackup: () => void;
  onRestoreBackup: (file: File) => void;
  onExportDiagnostics: () => void;
};

export function PassportScreen({
  passport,
  status,
  onPrint,
  onExport,
  onExportBackup,
  onRestoreBackup,
  onExportDiagnostics,
}: PassportProps) {
  return (
    <ScreenFrame title="Passport">
      <p role="status">{status}</p>
      <div className="passport-actions">
        <button aria-label="Print passport" onClick={onPrint} type="button">
          Print / save as PDF
        </button>
        <button aria-label="Export passport" onClick={onExport} type="button">
          Export HTML
        </button>
        <button aria-label="Export backup" onClick={onExportBackup} type="button">
          Export backup
        </button>
        <button aria-label="Export diagnostics" onClick={onExportDiagnostics} type="button">
          Export diagnostics
        </button>
        <label>
          Restore backup
          <input
            accept="application/json,.json"
            aria-label="Restore backup"
            onChange={(event) => {
              const file = event.currentTarget.files?.[0];
              if (file) onRestoreBackup(file);
            }}
            type="file"
          />
        </label>
      </div>
      {passport ? (
        <article className="passport">
          <header>
            <h2>{passport.profile}</h2>
            <p>
              {passport.attempts.length} attempt(s), {passport.totalHintsUsed} hint(s),{" "}
              {passport.selfReviewedCheckpoints} self-reviewed checkpoint(s)
            </p>
            <p className="practice-disclaimer">
              Self-recorded practice, not verified certification.
            </p>
          </header>
          <section>
            <h3>Installed packs</h3>
            <ul>
              {passport.installedPacks.map((pack) => (
                <li key={pack.packId}>
                  {pack.packId} {pack.version} ({pack.state})
                </li>
              ))}
            </ul>
          </section>
          {passport.attempts.map((item) => (
            <section key={item.attempt.missionId}>
              <h3>
                {item.attempt.missionId} {item.attempt.missionVersion}
              </h3>
              <p>
                Step {item.attempt.step} · {item.attempt.completed ? "complete" : "in progress"} ·{" "}
                {item.attempt.hintsUsed} hint(s) ·{" "}
                {item.attempt.assisted ? "mentor used" : "no mentor"}
              </p>
              <table>
                <thead>
                  <tr>
                    <th>Dimension</th>
                    <th>Value</th>
                    <th>Source</th>
                  </tr>
                </thead>
                <tbody>
                  {item.scores.map((score) => (
                    <tr key={score.dimension}>
                      <td>{score.dimension}</td>
                      <td>{score.value}</td>
                      <td>{score.selfReviewed ? "self-reviewed" : "check"}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
              <ul>
                {item.submissions.map((submission) => (
                  <li key={submission.step}>
                    {submission.step}: {JSON.stringify(submission.payload)}
                  </li>
                ))}
              </ul>
              <p>
                Checks:{" "}
                {item.checks
                  .map((check) => `${check.test_id}=${check.passed ? "pass" : "fail"}`)
                  .join(", ")}
              </p>
            </section>
          ))}
        </article>
      ) : null}
    </ScreenFrame>
  );
}
