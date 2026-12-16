import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState } from "react";
import { logError, logInfo } from "./logging";
import { runStarterProof, type StarterProof } from "./mission-api";

type ProofState = {
  status: "running" | "passed" | "failed";
  detail: string;
};

export function StarterProof() {
  const [state, setState] = useState<ProofState>({
    status: "running",
    detail: "Checking the bundled starter mission…",
  });

  useEffect(() => {
    let mounted = true;
    const run = async () => {
      try {
        const proof: StarterProof = await runStarterProof();
        const passed =
          proof.scores.passed && proof.scores.critical_passed && proof.checks.length > 0;
        const detail = passed
          ? `${proof.mission_id} ${proof.mission_version}: thinking ${proof.scores.thinking}, judgment ${proof.scores.judgment}, practical ${proof.scores.practical}; ${proof.checks.length} checks.`
          : `Starter proof failed: ${JSON.stringify(proof.scores)}`;
        const scope = window as unknown as { __assembleStarterProofDone?: boolean };
        scope.__assembleStarterProofDone = true;
        if (passed) await logInfo(`Starter proof passed: ${detail}`);
        else await logError(`Starter proof failed: ${detail}`);
        await getCurrentWindow().setTitle(
          passed
            ? `Assemble — starter proof passed (${proof.scores.practical} practical)`
            : "Assemble — starter proof failed",
        );
        if (mounted) setState({ status: passed ? "passed" : "failed", detail });
      } catch (reason) {
        const message = reason instanceof Error ? reason.message : String(reason);
        const scope = window as unknown as { __assembleStarterProofDone?: boolean };
        scope.__assembleStarterProofDone = true;
        await logError(`Starter proof threw: ${message}`);
        await getCurrentWindow().setTitle("Assemble — starter proof threw");
        if (mounted) setState({ status: "failed", detail: message });
      }
    };
    void run();
    return () => {
      mounted = false;
    };
  }, []);

  return (
    <section className="runner-spike" role="status" aria-live="polite">
      <strong>Starter proof: {state.status}</strong>
      <p>{state.detail}</p>
    </section>
  );
}
