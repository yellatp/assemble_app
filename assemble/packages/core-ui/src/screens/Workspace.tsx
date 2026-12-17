import { useEffect, useRef } from "react";
import { ScreenFrame } from "./ScreenFrame";

export type WorkspaceEvidence = {
  path: string;
  content: string;
};

export type WorkspaceDraft = {
  citations: string[];
  rootCause: string;
  optionId: string;
  reason: string;
  code: string;
  defendAnswers: string[];
  defendChecklist: boolean[];
  report: string;
  reportChecklist: boolean[];
};

export type WorkspaceScores = {
  thinking: number;
  judgment: number;
  practical: number;
  critical_passed: boolean;
  passed: boolean;
};

export type WorkspaceAttempt = {
  id: string;
  step: string;
  hints_used: number;
  completed: boolean;
};

export type WorkspaceCheck = {
  test_id: string;
  passed: boolean;
  output: string;
};

export type WorkspaceMission = {
  id: string;
  title: string;
  brief: string;
  steps: string[];
  evidence: WorkspaceEvidence[];
  requestable_evidence: { id: string; label: string }[];
  investigate: {
    required_citations: number;
    max_citations: number;
    root_causes: { id: string; text: string }[];
  };
  decide: {
    reason_required: boolean;
    options: { id: string; text: string }[];
  };
  build: {
    runtime: string;
    time_limit_seconds: number;
    tests: { id: string; name?: string; critical: boolean }[];
  };
  defend: { questions: string[]; checklist: string[] };
  reflect: { report_prompt: string; checklist: string[] };
};

type WorkspaceProps = {
  mission: WorkspaceMission | null;
  attempt: WorkspaceAttempt | null;
  evidence: WorkspaceEvidence[];
  requestedEvidence: string[];
  hints: string;
  draft: WorkspaceDraft;
  activeStep: string;
  status: string;
  saveStatus?: string;
  reveals: Record<string, unknown>;
  checks: WorkspaceCheck[];
  rubricAssessment?: { met: string[]; missed: string[]; feedback: string } | "not-assessed";
  mentor?: {
    tried: string;
    response: string;
    busy: boolean;
    preview: { role: string; content: string }[];
  };
  onMentorTriedChange?: (value: string) => void;
  onAskMentor?: () => void;
  scores: WorkspaceScores | null;
  onStart: () => void;
  onSelectStep: (step: string) => void;
  onRequestEvidence: (id: string) => void;
  onRequestHint: () => void;
  onToggleCitation: (citation: string) => void;
  onRootCause: (id: string) => void;
  onDecision: (id: string) => void;
  onReason: (value: string) => void;
  onCodeChange: (value: string) => void;
  onRunChecks: () => void;
  onDefendAnswer: (index: number, value: string) => void;
  onDefendChecklist: (index: number, checked: boolean) => void;
  onReportChange: (value: string) => void;
  onReportChecklist: (index: number, checked: boolean) => void;
  onSubmitStep: (step: string) => void;
};

function asObject(value: unknown): Record<string, unknown> | null {
  return value && typeof value === "object" ? (value as Record<string, unknown>) : null;
}

function stepLabel(step: string): string {
  return step.length ? `${step[0].toUpperCase()}${step.slice(1)}` : step;
}

function isCsvPath(path: string): boolean {
  return path.toLowerCase().endsWith(".csv");
}

function parseCsv(content: string): string[][] {
  const rows: string[][] = [];
  let row: string[] = [];
  let field = "";
  let inQuotes = false;
  for (let i = 0; i < content.length; i++) {
    const ch = content[i];
    if (inQuotes) {
      if (ch === '"') {
        if (content[i + 1] === '"') {
          field += '"';
          i++;
        } else {
          inQuotes = false;
        }
      } else {
        field += ch;
      }
    } else if (ch === '"') {
      inQuotes = true;
    } else if (ch === ",") {
      row.push(field);
      field = "";
    } else if (ch === "\n") {
      row.push(field);
      field = "";
      rows.push(row);
      row = [];
    } else if (ch !== "\r") {
      field += ch;
    }
  }
  if (field.length > 0 || row.length > 0) {
    row.push(field);
    rows.push(row);
  }
  return rows.filter((candidate) => candidate.some((cell) => cell.length > 0));
}

function CsvEvidence({
  path,
  content,
  citations,
  onToggleCitation,
}: {
  path: string;
  content: string;
  citations: string[];
  onToggleCitation: (citation: string) => void;
}) {
  const rows = parseCsv(content);
  if (rows.length === 0) return <p>(empty dataset)</p>;
  const [header, ...body] = rows;
  const visible = body.slice(0, 1000);
  return (
    <div className="evidence-table-wrap">
      <table className="evidence-table">
        <thead>
          <tr>
            <th aria-label="cite" />
            {header.map((cell, index) => (
              <th key={index}>{cell}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {visible.map((row, rowIndex) => {
            const citation = `${path}:${rowIndex + 2}`;
            const selected = citations.includes(citation);
            return (
              <tr key={rowIndex}>
                <td>
                  <button
                    aria-label={`${selected ? "Remove" : "Add"} citation ${citation}`}
                    aria-pressed={selected}
                    className="citation-button"
                    onClick={() => onToggleCitation(citation)}
                    type="button"
                  >
                    {selected ? "✓" : "+"}
                  </button>
                </td>
                {row.map((cell, cellIndex) => (
                  <td key={cellIndex}>{cell}</td>
                ))}
              </tr>
            );
          })}
        </tbody>
      </table>
      {body.length > visible.length ? (
        <p className="evidence-table-note">
          Showing first {visible.length} of {body.length} rows.
        </p>
      ) : null}
    </div>
  );
}

function EvidencePane({
  evidence,
  requestable,
  requested,
  citations,
  onToggleCitation,
  onRequestEvidence,
}: {
  evidence: WorkspaceEvidence[];
  requestable: { id: string; label: string }[];
  requested: string[];
  citations: string[];
  onToggleCitation: (citation: string) => void;
  onRequestEvidence: (id: string) => void;
}) {
  return (
    <section className="evidence-pane" aria-label="Evidence">
      <h3>Evidence</h3>
      {evidence.map((file) => (
        <article className="evidence-file" key={file.path}>
          <h4>{file.path}</h4>
          {isCsvPath(file.path) ? (
            <CsvEvidence
              citations={citations}
              content={file.content}
              onToggleCitation={onToggleCitation}
              path={file.path}
            />
          ) : (
            <ol className="evidence-lines">
              {file.content.split("\n").map((line, index) => {
                const citation = `${file.path}:${index + 1}`;
                const selected = citations.includes(citation);
                return (
                  <li
                    className={selected ? "evidence-line selected" : "evidence-line"}
                    key={citation}
                  >
                    <button
                      aria-label={`${selected ? "Remove" : "Add"} citation ${citation}`}
                      aria-pressed={selected}
                      className="citation-button"
                      onClick={() => onToggleCitation(citation)}
                      type="button"
                    >
                      {selected ? "✓" : "+"}
                    </button>
                    <span className="evidence-line-number">{index + 1}</span>
                    <span>{line || " "}</span>
                  </li>
                );
              })}
            </ol>
          )}
        </article>
      ))}
      <div className="evidence-requests">
        {requestable.map((request) => {
          const done = requested.includes(request.id);
          return (
            <button
              disabled={done}
              id={`evidence-request-${request.id}`}
              key={request.id}
              onClick={() => onRequestEvidence(request.id)}
              type="button"
            >
              {done ? `${request.label} — received` : request.label}
            </button>
          );
        })}
      </div>
    </section>
  );
}

type StepContentProps = Pick<
  WorkspaceProps,
  | "mission"
  | "activeStep"
  | "draft"
  | "onRootCause"
  | "onDecision"
  | "onReason"
  | "onCodeChange"
  | "onRunChecks"
  | "onDefendAnswer"
  | "onDefendChecklist"
  | "onReportChange"
  | "onReportChecklist"
  | "onSubmitStep"
>;

function StepContent(props: StepContentProps) {
  const headingRef = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    headingRef.current?.focus();
  }, [props.activeStep]);
  return (
    <div className="step-content" id="mission-step-content" tabIndex={-1}>
      <h4 className="step-heading" ref={headingRef} tabIndex={-1}>
        {stepLabel(props.activeStep)}
      </h4>
      <StepBody {...props} />
    </div>
  );
}

function StepBody({
  mission,
  activeStep,
  draft,
  onRootCause,
  onDecision,
  onReason,
  onCodeChange,
  onRunChecks,
  onDefendAnswer,
  onDefendChecklist,
  onReportChange,
  onReportChecklist,
  onSubmitStep,
}: StepContentProps) {
  if (!mission) return <p>Open a mission to begin.</p>;

  if (activeStep === "brief") {
    return (
      <div>
        <p>Review the mission context, then begin your investigation.</p>
        <button
          id="mission-begin-investigation"
          onClick={() => onSubmitStep("brief")}
          type="button"
        >
          Begin investigation
        </button>
      </div>
    );
  }

  if (activeStep === "investigate") {
    return (
      <div>
        <p>
          Cite {mission.investigate.required_citations} to {mission.investigate.max_citations} lines
          from the evidence, then name the root cause.
        </p>
        <fieldset>
          <legend>Root cause</legend>
          {mission.investigate.root_causes.map((cause) => (
            <label key={cause.id}>
              <input
                checked={draft.rootCause === cause.id}
                name="root-cause"
                onChange={() => onRootCause(cause.id)}
                type="radio"
              />
              {cause.text}
            </label>
          ))}
        </fieldset>
        <button
          disabled={!draft.rootCause}
          id="mission-submit-investigation"
          onClick={() => onSubmitStep("investigate")}
          type="button"
        >
          Submit investigation
        </button>
      </div>
    );
  }

  if (activeStep === "decide") {
    return (
      <div>
        <fieldset>
          <legend>Design choice</legend>
          {mission.decide.options.map((option) => (
            <label key={option.id}>
              <input
                checked={draft.optionId === option.id}
                name="decision"
                onChange={() => onDecision(option.id)}
                type="radio"
              />
              {option.text}
            </label>
          ))}
        </fieldset>
        <label>
          Trade-off
          <textarea
            aria-label="Decision trade-off"
            onChange={(event) => onReason(event.target.value)}
            value={draft.reason}
          />
        </label>
        <button
          disabled={!draft.optionId}
          id="mission-submit-decision"
          onClick={() => onSubmitStep("decide")}
          type="button"
        >
          Submit decision
        </button>
      </div>
    );
  }

  if (activeStep === "build") {
    return (
      <div>
        <p>
          Runtime: {mission.build.runtime}; limit: {mission.build.time_limit_seconds} seconds.
        </p>
        <textarea
          aria-label="Mission code editor"
          className="workspace-code-editor"
          onChange={(event) => onCodeChange(event.currentTarget.value)}
          spellCheck={false}
          value={draft.code}
        />
        <div className="step-actions">
          <button id="mission-save-build" onClick={() => onSubmitStep("build")} type="button">
            Save build
          </button>
          <button id="mission-run-checks" onClick={onRunChecks} type="button">
            Run checks
          </button>
        </div>
      </div>
    );
  }

  if (activeStep === "verify") {
    return (
      <div>
        <p>Run the checks and review their output before submitting your verification.</p>
        <button id="mission-run-checks-again" onClick={onRunChecks} type="button">
          Run checks again
        </button>
        <button
          id="mission-submit-verification"
          onClick={() => onSubmitStep("verify")}
          type="button"
        >
          Submit verification
        </button>
      </div>
    );
  }

  if (activeStep === "defend") {
    return (
      <div>
        {mission.defend.questions.map((question, index) => (
          <label key={question}>
            {question}
            <textarea
              onChange={(event) => onDefendAnswer(index, event.target.value)}
              value={draft.defendAnswers[index] ?? ""}
            />
          </label>
        ))}
        <fieldset className="self-review">
          <legend>Self-review (not scored)</legend>
          {mission.defend.checklist.map((item, index) => (
            <label key={item}>
              <input
                checked={draft.defendChecklist[index] ?? false}
                onChange={(event) => onDefendChecklist(index, event.target.checked)}
                type="checkbox"
              />
              {item}
            </label>
          ))}
        </fieldset>
        <button id="mission-submit-defense" onClick={() => onSubmitStep("defend")} type="button">
          Submit defense
        </button>
      </div>
    );
  }

  return (
    <div>
      <p>{mission.reflect.report_prompt}</p>
      <textarea
        aria-label="Stakeholder report"
        onChange={(event) => onReportChange(event.target.value)}
        value={draft.report}
      />
      <fieldset className="self-review">
        <legend>Self-review (not scored)</legend>
        {mission.reflect.checklist.map((item, index) => (
          <label key={item}>
            <input
              checked={draft.reportChecklist[index] ?? false}
              onChange={(event) => onReportChecklist(index, event.target.checked)}
              type="checkbox"
            />
            {item}
          </label>
        ))}
      </fieldset>
      <button id="mission-submit-reflection" onClick={() => onSubmitStep("reflect")} type="button">
        Submit reflection
      </button>
    </div>
  );
}

function RevealOutput({ activeStep, reveals }: Pick<WorkspaceProps, "activeStep" | "reveals">) {
  const reveal = asObject(reveals[activeStep]);
  if (!reveal) return null;

  if (activeStep === "investigate") {
    const accepted = Array.isArray(reveal.accepted_citations)
      ? reveal.accepted_citations.filter((item): item is string => typeof item === "string")
      : [];
    const causes = Array.isArray(reveal.root_causes) ? reveal.root_causes : [];
    return (
      <section aria-live="polite" className="reveal-panel" aria-label="Investigation answer review">
        <h4>Investigation review</h4>
        <p>Accepted citations: {accepted.join(", ")}</p>
        <ul>
          {causes.map((value, index) => {
            const cause = asObject(value);
            const correct = cause?.correct === true;
            const whyRight = typeof cause?.why_right === "string" ? cause.why_right : "";
            const whyWrong = typeof cause?.why_wrong === "string" ? cause.why_wrong : "";
            return (
              <li key={String(cause?.id ?? index)}>
                {String(cause?.text ?? "")}: {correct ? "correct" : "not correct"}
                {correct ? (
                  whyRight ? (
                    <p className="reveal-why-right">{whyRight}</p>
                  ) : null
                ) : whyWrong ? (
                  <p className="reveal-why-wrong">{whyWrong}</p>
                ) : null}
              </li>
            );
          })}
        </ul>
      </section>
    );
  }

  if (activeStep === "decide") {
    const options = Array.isArray(reveal.options) ? reveal.options : [];
    const maxPoints = Math.max(...options.map((value) => Number(asObject(value)?.points ?? 0)));
    return (
      <section aria-live="polite" className="reveal-panel" aria-label="Decision answer review">
        <h4>Decision review</h4>
        <ul>
          {options.map((value, index) => {
            const option = asObject(value);
            const points = Number(option?.points ?? 0);
            const whyRight = typeof option?.why_right === "string" ? option.why_right : "";
            const whyWrong = typeof option?.why_wrong === "string" ? option.why_wrong : "";
            return (
              <li key={String(option?.id ?? index)}>
                {String(option?.text ?? "")}: {points} points
                {points === maxPoints && whyRight ? (
                  <p className="reveal-why-right">{whyRight}</p>
                ) : points < maxPoints && whyWrong ? (
                  <p className="reveal-why-wrong">{whyWrong}</p>
                ) : null}
              </li>
            );
          })}
        </ul>
      </section>
    );
  }

  if (activeStep === "defend" && typeof reveal.reference_answer === "string") {
    return (
      <section aria-live="polite" className="reveal-panel" aria-label="Reference answer">
        <h4>Reference answer</h4>
        <p>{reveal.reference_answer}</p>
      </section>
    );
  }

  return null;
}

export function WorkspaceScreen({
  mission,
  attempt,
  evidence,
  requestedEvidence,
  hints,
  draft,
  activeStep,
  status,
  saveStatus = "Not saved yet",
  reveals,
  checks,
  rubricAssessment,
  mentor,
  onMentorTriedChange,
  onAskMentor,
  onStart,
  onSelectStep,
  onRequestEvidence,
  onRequestHint,
  onToggleCitation,
  onRootCause,
  onDecision,
  onReason,
  onCodeChange,
  onRunChecks,
  onDefendAnswer,
  onDefendChecklist,
  onReportChange,
  onReportChecklist,
  onSubmitStep,
}: WorkspaceProps) {
  return (
    <ScreenFrame title={mission ? mission.title : "Workspace"}>
      {!mission || !attempt ? (
        <div>
          <p>{status}</p>
          <button id="mission-open" onClick={onStart} type="button">
            Open mission
          </button>
        </div>
      ) : (
        <div className="workspace">
          <a className="skip-link" href="#mission-step-content">
            Skip to current step
          </a>
          <div className="workspace-panes">
            <section
              className="workspace-pane mission-context-pane"
              aria-label="Mission context and steps"
            >
              <h3>Mission context</h3>
              <pre className="brief-text">{mission.brief}</pre>
              <h3>Steps</h3>
              <ol className="workspace-steps" aria-label="Mission steps">
                {mission.steps.map((step) => (
                  <li key={step}>
                    <button
                      aria-current={step === activeStep ? "step" : undefined}
                      className={step === activeStep ? "step-button active" : "step-button"}
                      id={`mission-step-${step}`}
                      onClick={() => onSelectStep(step)}
                      type="button"
                    >
                      {stepLabel(step)}
                    </button>
                  </li>
                ))}
              </ol>
            </section>
            <section className="workspace-pane editor-pane" aria-label="Evidence and editor">
              <EvidencePane
                citations={draft.citations}
                evidence={evidence}
                onRequestEvidence={onRequestEvidence}
                onToggleCitation={onToggleCitation}
                requestable={mission.requestable_evidence}
                requested={requestedEvidence}
              />
              <StepContent
                activeStep={activeStep}
                draft={draft}
                mission={mission}
                onCodeChange={onCodeChange}
                onDecision={onDecision}
                onDefendAnswer={onDefendAnswer}
                onDefendChecklist={onDefendChecklist}
                onReason={onReason}
                onReportChange={onReportChange}
                onReportChecklist={onReportChecklist}
                onRootCause={onRootCause}
                onRunChecks={onRunChecks}
                onSubmitStep={onSubmitStep}
              />
            </section>
            <section className="workspace-pane reasoning-pane" aria-label="Output and hints">
              <h3>Output and hints</h3>
              <p className="workspace-status" id="mission-status" role="status">
                {status}
              </p>
              <p className="workspace-save-status" id="mission-save-status" role="status">
                {saveStatus}
              </p>
              {checks.length ? (
                <section aria-label="Check results" aria-live="polite">
                  <h4>Check results</h4>
                  <ul className="check-list" id="mission-check-results">
                    {checks.map((check) => {
                      const test = mission.build.tests.find((item) => item.id === check.test_id);
                      return (
                        <li key={check.test_id}>
                          <strong>
                            {test?.name ?? check.test_id}: {check.passed ? "passed" : "failed"}
                          </strong>
                          {!check.passed ? <pre>{check.output}</pre> : null}
                        </li>
                      );
                    })}
                  </ul>
                </section>
              ) : null}
              <button id="mission-request-hint" onClick={onRequestHint} type="button">
                Request a hint
              </button>
              {mentor ? (
                <section className="mentor-panel" aria-label="Mentor">
                  <h4>Mentor</h4>
                  <label htmlFor="mission-mentor-tried">
                    What have you tried?
                    <textarea
                      id="mission-mentor-tried"
                      onChange={(event) => onMentorTriedChange?.(event.target.value)}
                      value={mentor.tried}
                    />
                  </label>
                  <button disabled={mentor.busy} onClick={onAskMentor} type="button">
                    {mentor.busy ? "Asking…" : "Ask mentor"}
                  </button>
                  {mentor.response ? <p className="mentor-response">{mentor.response}</p> : null}
                  {mentor.preview.length ? (
                    <details>
                      <summary>What will be sent</summary>
                      {mentor.preview.map((message, index) => (
                        <pre className="mentor-preview" key={index}>
                          [{message.role}] {message.content}
                        </pre>
                      ))}
                    </details>
                  ) : null}
                </section>
              ) : null}
              {rubricAssessment ? (
                <section className="rubric-assessment" aria-label="AI feedback">
                  <h4>AI feedback</h4>
                  {rubricAssessment === "not-assessed" ? (
                    <p>Not assessed — add an AI API key in Settings to get feedback.</p>
                  ) : (
                    <>
                      <p>{rubricAssessment.feedback}</p>
                      <p>
                        Met:{" "}
                        {rubricAssessment.met.length ? rubricAssessment.met.join(", ") : "none"}
                      </p>
                      <p>
                        Missed:{" "}
                        {rubricAssessment.missed.length
                          ? rubricAssessment.missed.join(", ")
                          : "none"}
                      </p>
                    </>
                  )}
                </section>
              ) : null}
              {hints ? (
                <pre aria-live="polite" className="hint-panel" id="mission-hint-output">
                  {hints}
                </pre>
              ) : null}
              <RevealOutput activeStep={activeStep} reveals={reveals} />
              <section className="reasoning-record" aria-label="Reasoning record">
                <h4>Reasoning record</h4>
                <p>Citations: {draft.citations.join(", ") || "none yet"}</p>
                <p>
                  Root cause:{" "}
                  {mission.investigate.root_causes.find((cause) => cause.id === draft.rootCause)
                    ?.text ?? "none yet"}
                </p>
                <p>
                  Decision:{" "}
                  {mission.decide.options.find((option) => option.id === draft.optionId)?.text ??
                    "none yet"}
                </p>
                <p>Hints used: {attempt.hints_used}</p>
              </section>
            </section>
          </div>
        </div>
      )}
    </ScreenFrame>
  );
}
