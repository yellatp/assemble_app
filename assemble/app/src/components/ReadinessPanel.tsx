import type { ReadinessScores } from "../readiness";

type ReadinessMeterProps = {
  label: string;
  value: number;
};

function ReadinessMeter({ label, value }: ReadinessMeterProps) {
  const filled = Math.max(0, Math.min(10, Math.floor(value / 10)));
  return (
    <div className="readiness-meter" data-label={label}>
      <div aria-hidden="true" className="readiness-blocks">
        {Array.from({ length: 10 }, (_, index) => (
          <span
            className={index < filled ? "readiness-block filled" : "readiness-block"}
            key={index}
          />
        ))}
      </div>
      <span className="readiness-value">
        {value} — {label}
      </span>
    </div>
  );
}

type ReadinessPanelProps = {
  readiness: ReadinessScores;
};

export function ReadinessPanel({ readiness }: ReadinessPanelProps) {
  return (
    <section className="readiness-panel" aria-label="Readiness">
      <ReadinessMeter label="Overall readiness" value={readiness.overall} />
      <ReadinessMeter label="Thinking" value={readiness.thinking} />
      <ReadinessMeter label="Judgment" value={readiness.judgment} />
      <ReadinessMeter label="Practical" value={readiness.practical} />
      <p className="readiness-note">
        Based on {readiness.completed} passed mission{readiness.completed === 1 ? "" : "s"}.
      </p>
    </section>
  );
}
