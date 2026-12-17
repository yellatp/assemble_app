import { WorkspaceScreen, type WorkspaceDraft } from "@assemble/core-ui";
import { runPythonProject } from "@assemble/runners";
import { useCallback, useEffect, useRef, useState } from "react";
import {
  assessText,
  getAttemptProgress,
  getMission,
  type AttemptProgress,
  type CheckResult,
  type MissionView,
  type MissionScores,
  type RubricAssessment,
  recordCheckResults,
  requestEvidence,
  requestHint,
  resumeAttempt,
  saveDraft,
  startAttempt,
  submitStep,
} from "./mission-api";
import { askAiHint, previewAiHint, type HintInput } from "./ai-api";
import { logError, logInfo } from "./logging";
import { buildPythonModules } from "./python-files";
import { MissionResultScreen } from "./screens/MissionResultScreen";

type EvidenceFile = {
  path: string;
  content: string;
};

type MissionWorkspaceProps = {
  missionKey: string | null;
};

const emptyDraft: WorkspaceDraft = {
  citations: [],
  rootCause: "",
  optionId: "",
  reason: "",
  code: "",
  defendAnswers: [],
  defendChecklist: [],
  report: "",
  reportChecklist: [],
};

function asObject(value: unknown): Record<string, unknown> | null {
  return value && typeof value === "object" ? (value as Record<string, unknown>) : null;
}

function asStringArray(value: unknown): string[] | undefined {
  return Array.isArray(value) && value.every((item) => typeof item === "string")
    ? (value as string[])
    : undefined;
}

function asBoolArray(value: unknown): boolean[] | undefined {
  return Array.isArray(value) && value.every((item) => typeof item === "boolean")
    ? (value as boolean[])
    : undefined;
}

function asString(value: unknown): string | undefined {
  return typeof value === "string" ? value : undefined;
}

function draftFromPayload(
  step: string,
  payload: unknown,
  previous: WorkspaceDraft,
): WorkspaceDraft {
  const value = asObject(payload);
  if (!value) return previous;
  if (step === "investigate") {
    return {
      ...previous,
      citations: asStringArray(value.citations) ?? previous.citations,
      rootCause: asString(value.root_cause) ?? previous.rootCause,
    };
  }
  if (step === "decide") {
    return {
      ...previous,
      optionId: asString(value.option_id) ?? previous.optionId,
      reason: asString(value.reason) ?? previous.reason,
    };
  }
  if (step === "build") {
    return { ...previous, code: asString(value.code) ?? previous.code };
  }
  if (step === "defend") {
    return {
      ...previous,
      defendAnswers: asStringArray(value.answers) ?? previous.defendAnswers,
      defendChecklist: asBoolArray(value.checklist) ?? previous.defendChecklist,
    };
  }
  if (step === "reflect") {
    return {
      ...previous,
      report: asString(value.report) ?? previous.report,
      reportChecklist: asBoolArray(value.checklist) ?? previous.reportChecklist,
    };
  }
  return previous;
}

function payloadForDraft(step: string, draft: WorkspaceDraft): unknown {
  switch (step) {
    case "investigate":
      return { citations: draft.citations, root_cause: draft.rootCause };
    case "decide":
      return { option_id: draft.optionId, reason: draft.reason };
    case "build":
      return { code: draft.code };
    case "defend":
      return { answers: draft.defendAnswers, checklist: draft.defendChecklist };
    case "reflect":
      return { report: draft.report, checklist: draft.reportChecklist };
    default:
      return draft;
  }
}

function nextStep(mission: MissionView, step: string): string {
  const index = mission.steps.indexOf(step);
  return index >= 0 && index < mission.steps.length - 1 ? mission.steps[index + 1] : step;
}

function mergeEvidence(existing: EvidenceFile[], incoming: EvidenceFile): EvidenceFile[] {
  const without = existing.filter((file) => file.path !== incoming.path);
  return [...without, incoming];
}

export function MissionWorkspace({ missionKey }: MissionWorkspaceProps) {
  const [mission, setMission] = useState<MissionView | null>(null);
  const [progress, setProgress] = useState<AttemptProgress | null>(null);
  const [draft, setDraft] = useState<WorkspaceDraft>(emptyDraft);
  const [evidence, setEvidence] = useState<EvidenceFile[]>([]);
  const [requestedEvidence, setRequestedEvidence] = useState<string[]>([]);
  const [hints, setHints] = useState("");
  const [activeStep, setActiveStep] = useState("brief");
  const [status, setStatus] = useState("Loading mission…");
  const [scores, setScores] = useState<MissionScores | null>(null);
  const [saveStatus, setSaveStatus] = useState("Not saved yet");
  const [rubric, setRubric] = useState<RubricAssessment | "not-assessed" | undefined>(undefined);
  const [mentor, setMentor] = useState<{
    tried: string;
    response: string;
    busy: boolean;
    preview: { role: string; content: string }[];
  }>({ tried: "", response: "", busy: false, preview: [] });
  const [resultVisible, setResultVisible] = useState(false);
  const [reloadToken, setReloadToken] = useState(0);
  const hydrated = useRef(false);
  const saveSequence = useRef(0);

  useEffect(() => {
    let mounted = true;
    if (!missionKey) {
      const clear = async () => {
        if (!mounted) return;
        setMission(null);
        setStatus("No mission selected.");
      };
      void clear();
      return () => {
        mounted = false;
      };
    }

    const boot = async () => {
      if (!mounted) return;
      setMission(null);
      setProgress(null);
      setDraft(emptyDraft);
      setEvidence([]);
      setRequestedEvidence([]);
      setHints("");
      setActiveStep("brief");
      setScores(null);
      setSaveStatus("Not saved yet");
      setResultVisible(false);
      setStatus("Loading mission…");
      hydrated.current = false;
      try {
        const loadedMission = await getMission(missionKey);
        let loadedProgress = await resumeAttempt(missionKey);
        if (!loadedProgress) {
          await startAttempt(missionKey);
          loadedProgress = await resumeAttempt(missionKey);
        }
        if (!loadedProgress) throw new Error("mission attempt could not be created");
        const editorFile =
          loadedMission.build.starter_files.find((file) => file.path.endsWith(".py")) ??
          loadedMission.build.starter_files[0];
        let nextDraft: WorkspaceDraft = {
          ...emptyDraft,
          code: editorFile?.content ?? "",
          defendAnswers: loadedMission.defend.questions.map(() => ""),
          defendChecklist: loadedMission.defend.checklist.map(() => false),
          reportChecklist: loadedMission.reflect.checklist.map(() => false),
        };
        for (const [step, value] of Object.entries(loadedProgress.drafts)) {
          nextDraft = draftFromPayload(step, value, nextDraft);
        }
        for (const [step, submission] of Object.entries(loadedProgress.submissions)) {
          if (!step.startsWith("evidence:")) {
            nextDraft = draftFromPayload(step, submission.payload, nextDraft);
          }
        }
        let nextEvidence = loadedMission.evidence;
        const nextRequested: string[] = [];
        for (const step of Object.keys(loadedProgress.submissions)) {
          const evidenceId = step.startsWith("evidence:") ? step.slice("evidence:".length) : null;
          if (!evidenceId) continue;
          const file = await requestEvidence(loadedProgress.attempt.id, evidenceId);
          nextEvidence = mergeEvidence(nextEvidence, file);
          nextRequested.push(evidenceId);
        }
        if (!mounted) return;
        setMission(loadedMission);
        setProgress(loadedProgress);
        setDraft(nextDraft);
        setEvidence(nextEvidence);
        setRequestedEvidence(nextRequested);
        setActiveStep(loadedProgress.attempt.step);
        setScores(loadedProgress.scores);
        hydrated.current = true;
        setStatus("Your mission is ready. Your work saves on this computer.");
      } catch (reason) {
        const message = reason instanceof Error ? reason.message : String(reason);
        if (mounted) setStatus(`Mission could not load: ${message}`);
        await logError(`Mission load failed: ${message}`);
      }
    };

    void boot();
    return () => {
      mounted = false;
    };
  }, [missionKey, reloadToken]);

  const persistDraft = useCallback(
    async (step = activeStep) => {
      if (!progress) return;
      const sequence = ++saveSequence.current;
      setSaveStatus("Saving…");
      try {
        await saveDraft(progress.attempt.id, step, payloadForDraft(step, draft));
        if (sequence === saveSequence.current) setSaveStatus("Draft saved");
      } catch (reason) {
        if (sequence === saveSequence.current) setSaveStatus("Save failed");
        await logError(`Mission autosave failed: ${String(reason)}`);
        throw reason;
      }
    },
    [activeStep, draft, progress],
  );

  useEffect(() => {
    if (!hydrated.current || !progress) return;
    const timer = window.setTimeout(() => {
      void persistDraft().catch(() => undefined);
    }, 300);
    return () => window.clearTimeout(timer);
  }, [persistDraft, progress]);

  const refreshProgress = async (attemptId: string): Promise<AttemptProgress | null> => {
    try {
      const next = await getAttemptProgress(attemptId);
      setProgress(next);
      setScores(next.scores);
      return next;
    } catch (reason) {
      await logError(`Mission progress refresh failed: ${String(reason)}`);
      return null;
    }
  };

  const onStart = async () => {
    if (!missionKey) return;
    try {
      const attempt = await startAttempt(missionKey);
      const next = await getAttemptProgress(attempt.id);
      setProgress(next);
      setScores(next.scores);
      setActiveStep(attempt.step);
      setResultVisible(false);
      setStatus("Your mission is ready.");
    } catch (reason) {
      setStatus(`Could not start mission: ${String(reason)}`);
    }
  };

  const onRetry = () => {
    setResultVisible(false);
    setReloadToken((value) => value + 1);
  };

  const onRequestEvidence = async (id: string) => {
    if (!progress || !mission) return;
    try {
      const file = await requestEvidence(progress.attempt.id, id);
      setEvidence((current) => mergeEvidence(current, file));
      setRequestedEvidence((current) => (current.includes(id) ? current : [...current, id]));
      await refreshProgress(progress.attempt.id);
    } catch (reason) {
      setStatus(`Evidence request failed: ${String(reason)}`);
    }
  };

  const onRequestHint = async () => {
    if (!progress) return;
    try {
      const text = await requestHint(progress.attempt.id);
      setHints(text);
      await refreshProgress(progress.attempt.id);
    } catch (reason) {
      setStatus(`Hint request failed: ${String(reason)}`);
    }
  };

  const onRunChecks = async () => {
    if (!mission || !progress) return;
    setStatus("Running checks in the sandbox…");
    try {
      const editorFile =
        mission.build.starter_files.find((file) => file.path.endsWith(".py")) ??
        mission.build.starter_files[0];
      const files = buildPythonModules(
        mission.build.starter_files,
        editorFile?.path ?? null,
        draft.code,
      );
      const results = await runPythonProject(
        files,
        mission.build.tests.map((test) => ({ id: test.id, source: test.source })),
        mission.build.data_files.map((file) => ({
          id: file.id,
          kind: file.kind === "sql" ? ("sql" as const) : ("csv" as const),
          content: file.content,
        })),
        { timeoutMs: mission.build.time_limit_seconds * 1000 },
      );
      const checks: CheckResult[] = results.map((result) => ({
        test_id: result.id,
        passed: result.passed,
        output: result.output,
      }));
      await recordCheckResults(progress.attempt.id, checks);
      await refreshProgress(progress.attempt.id);
      const passed = checks.filter((check) => check.passed).length;
      setStatus(`${passed} of ${checks.length} checks passed.`);
      setActiveStep("verify");
    } catch (reason) {
      const message = reason instanceof Error ? reason.message : String(reason);
      setStatus(`Checks failed to run: ${message}`);
      await logError(`Checks threw: ${message}`);
    }
  };

  const onAskMentor = async () => {
    if (!mission || !progress) return;
    setMentor((current) => ({ ...current, busy: true, preview: [], response: "" }));
    const input: HintInput = {
      question: `Give me one nudge for the ${activeStep} step.`,
      missionId: mission.mission_id,
      missionTitle: mission.title,
      brief: mission.brief,
      step: activeStep,
      learnerWork: draft.code || draft.report || draft.defendAnswers.join(" ") || "",
      tried: mentor.tried,
      attemptId: progress.attempt.id,
    };
    try {
      const preview = await previewAiHint(input);
      setMentor((current) => ({ ...current, preview }));
      const result = await askAiHint(input);
      setMentor((current) => ({ ...current, response: result.text, busy: false }));
    } catch (reason) {
      const message = reason instanceof Error ? reason.message : String(reason);
      setMentor((current) => ({ ...current, busy: false, response: message }));
    }
  };

  const onSubmitStep = async (step: string) => {
    if (!progress || !mission) return;
    if (step === "brief") {
      setActiveStep("investigate");
      return;
    }
    try {
      await persistDraft(step);
      const result = await submitStep(progress.attempt.id, step, payloadForDraft(step, draft));
      setProgress(result.progress);
      setScores(result.scores);
      setActiveStep(nextStep(mission, step));
      setResultVisible(step === "reflect" && result.scores !== null);
      const suffix = result.scored ? " Scored submission saved." : " Draft saved.";
      setStatus(`${step} submitted.${suffix}`);
      if (step === "defend" || step === "reflect") {
        setRubric(undefined);
        void assessText(progress.attempt.id, step)
          .then((assessment) => setRubric(assessment ?? "not-assessed"))
          .catch(() => setRubric("not-assessed"));
      }
      if (result.scores?.passed) {
        await logInfo(`Mission passed: ${JSON.stringify(result.scores)}`);
      }
    } catch (reason) {
      const message = reason instanceof Error ? reason.message : String(reason);
      setStatus(`${step} could not be submitted: ${message}`);
      await logError(`Mission step ${step} failed: ${message}`);
    }
  };

  if (resultVisible && scores && mission && progress) {
    return (
      <MissionResultScreen
        checks={progress.checks}
        onRetry={onRetry}
        onReviewWork={() => {
          setResultVisible(false);
          setActiveStep("build");
        }}
        scores={scores}
        tests={mission.build.tests}
      />
    );
  }

  return (
    <>
      <WorkspaceScreen
        activeStep={activeStep}
        attempt={progress?.attempt ?? null}
        checks={progress?.checks ?? []}
        draft={draft}
        evidence={evidence}
        hints={hints}
        mission={mission}
        onCodeChange={(value) => setDraft((current) => ({ ...current, code: value }))}
        onDecision={(id) => setDraft((current) => ({ ...current, optionId: id }))}
        onDefendAnswer={(index, value) =>
          setDraft((current) => {
            const answers = [...current.defendAnswers];
            answers[index] = value;
            return { ...current, defendAnswers: answers };
          })
        }
        onDefendChecklist={(index, checked) =>
          setDraft((current) => {
            const checklist = [...current.defendChecklist];
            checklist[index] = checked;
            return { ...current, defendChecklist: checklist };
          })
        }
        onReason={(value) => setDraft((current) => ({ ...current, reason: value }))}
        onReportChange={(value) => setDraft((current) => ({ ...current, report: value }))}
        onReportChecklist={(index, checked) =>
          setDraft((current) => {
            const checklist = [...current.reportChecklist];
            checklist[index] = checked;
            return { ...current, reportChecklist: checklist };
          })
        }
        mentor={mentor}
        onAskMentor={() => void onAskMentor()}
        onMentorTriedChange={(value) => setMentor((current) => ({ ...current, tried: value }))}
        onRequestEvidence={(id) => void onRequestEvidence(id)}
        onRequestHint={() => void onRequestHint()}
        onRootCause={(id) => setDraft((current) => ({ ...current, rootCause: id }))}
        onRunChecks={() => void onRunChecks()}
        onSelectStep={setActiveStep}
        onStart={() => void onStart()}
        onSubmitStep={(step) => void onSubmitStep(step)}
        onToggleCitation={(citation) =>
          setDraft((current) => ({
            ...current,
            citations: current.citations.includes(citation)
              ? current.citations.filter((item) => item !== citation)
              : [...current.citations, citation].slice(
                  0,
                  mission?.investigate.max_citations ?? current.citations.length + 1,
                ),
          }))
        }
        requestedEvidence={requestedEvidence}
        reveals={progress?.reveals ?? {}}
        rubricAssessment={rubric}
        saveStatus={saveStatus}
        scores={scores}
        status={status}
      />
    </>
  );
}
