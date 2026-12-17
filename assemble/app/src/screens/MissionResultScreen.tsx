import type { CheckResult, MissionScores, TestView } from "../mission-api";

type MissionResultScreenProps = {
  scores: MissionScores;
  checks: CheckResult[];
  tests: TestView[];
  onReviewWork: () => void;
  onRetry: () => void;
};

export function MissionResultScreen({
  scores,
  checks,
  tests,
  onReviewWork,
  onRetry,
}: MissionResultScreenProps) {
  const failedChecks = checks.filter((check) => !check.passed);

  return (
    <section
      className="screen mission-result"
      aria-labelledby="mission-result-heading"
      id="mission-result"
    >
      <h2 id="mission-result-heading">Mission result</h2>
      <p className="mission-result-status" id="mission-result-status" role="status">
        {scores.passed ? "Pass" : "Not yet"}
      </p>
      <dl className="score-list" aria-label="Mission scores">
        <dt>Thinking</dt>
        <dd>{scores.thinking} / 100</dd>
        <dt>Judgment</dt>
        <dd>{scores.judgment} / 100</dd>
        <dt>Practical capability</dt>
        <dd>{scores.practical} / 100</dd>
        <dt>Critical tests</dt>
        <dd>{scores.critical_passed ? "Passed" : "Not passed"}</dd>
      </dl>
      <section aria-labelledby="mission-failed-checks-heading">
        <h3 id="mission-failed-checks-heading">Failed checks</h3>
        {failedChecks.length ? (
          <ul className="check-list" id="mission-failed-checks">
            {failedChecks.map((check) => {
              const test = tests.find((item) => item.id === check.test_id);
              const critical = test?.critical === true;
              return (
                <li key={check.test_id}>
                  <strong>
                    {test?.name ?? check.test_id}
                    {critical ? " (critical)" : ""}: failed
                  </strong>
                  <pre>{check.output}</pre>
                </li>
              );
            })}
          </ul>
        ) : (
          <p>No failed checks.</p>
        )}
      </section>
      <div className="screen-actions">
        <button id="mission-review-work" onClick={onReviewWork} type="button">
          Review work
        </button>
        <button id="mission-retry" onClick={onRetry} type="button">
          Retry mission
        </button>
      </div>
    </section>
  );
}
