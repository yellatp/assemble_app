import { runSelfTest } from "@assemble/runners";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState } from "react";
import { logError, logInfo } from "./logging";

type SpikeState = {
  status: "running" | "passed" | "failed";
  detail: string;
};

export function RunnerSpike() {
  const [state, setState] = useState<SpikeState>({
    status: "running",
    detail: "Running sandbox self-tests…",
  });

  useEffect(() => {
    let mounted = true;

    const run = async () => {
      let heartbeats = 0;
      const heartbeat = window.setInterval(() => {
        heartbeats += 1;
      }, 50);
      try {
        const result = await runSelfTest();
        window.clearInterval(heartbeat);
        const passed = result.passed && heartbeats >= 2;
        const failed = result.checks.filter((check) => !check.passed);
        const detail = passed
          ? `${result.checks.length} checks passed in ${Math.round(
              result.durationMs,
            )} ms; ${heartbeats} UI heartbeats during worker execution.`
          : `Failed checks: ${failed.map((check) => `${check.name}: ${check.detail}`).join("; ")}; ${heartbeats} UI heartbeats.`;

        const failedNames = failed.map((check) => check.name).join(", ");
        if (!passed) await logError(`Sandbox self-tests failed: ${detail}`);
        else await logInfo(`Sandbox self-tests passed: ${detail}`);
        const scope = window as unknown as { __assembleStarterProofDone?: boolean };
        if (!scope.__assembleStarterProofDone) {
          await getCurrentWindow().setTitle(
            passed
              ? "Assemble — sandbox self-tests passed"
              : `Assemble — failed: ${failedNames || "ui-heartbeat"}`,
          );
        }
        if (mounted) setState({ status: passed ? "passed" : "failed", detail });
      } catch (reason) {
        window.clearInterval(heartbeat);
        const message = reason instanceof Error ? reason.message : String(reason);
        await logError(`Sandbox self-tests threw: ${message}`);
        const scope = window as unknown as { __assembleStarterProofDone?: boolean };
        if (!scope.__assembleStarterProofDone) {
          await getCurrentWindow().setTitle(`Assemble — threw: ${message.slice(0, 120)}`);
        }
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
      <strong>Sandbox self-tests: {state.status}</strong>
      <p>{state.detail}</p>
    </section>
  );
}
