import { PassportScreen as PassportView, type PassportViewData } from "@assemble/core-ui";
import type { PassportView as PassportData } from "@assemble/schemas";
import { useCallback, useEffect, useState } from "react";
import {
  exportBackup,
  exportDiagnostics,
  exportPassportHtml,
  getPassport,
  restoreBackup,
} from "../mission-api";

function download(filename: string, content: string, type: string) {
  const blob = new Blob([content], { type });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  anchor.click();
  URL.revokeObjectURL(url);
}

function toViewData(view: PassportData): PassportViewData {
  return {
    profile: view.profile,
    totalHintsUsed: view.totalHintsUsed,
    selfReviewedCheckpoints: view.selfReviewedCheckpoints,
    installedPacks: view.installedPacks.map((pack) => ({
      packId: pack.packId,
      version: pack.version,
      state: pack.state,
    })),
    attempts: view.attempts.map((entry) => ({
      attempt: {
        missionId: entry.attempt.missionId,
        missionVersion: entry.attempt.missionVersion,
        step: entry.attempt.step,
        hintsUsed: entry.attempt.hintsUsed,
        assisted: entry.attempt.assisted,
        completed: entry.attempt.completed,
      },
      submissions: entry.submissions.map((submission) => ({
        step: submission.step,
        payload: submission.payload,
        isScored: submission.isScored,
      })),
      scores: entry.scores.map((score) => ({
        dimension: score.dimension,
        value: score.value,
        selfReviewed: score.selfReviewed,
      })),
      checks: entry.checks.map((check) => ({
        test_id: check.test_id,
        passed: check.passed,
      })),
    })),
  };
}

export function PassportScreen() {
  const [passport, setPassport] = useState<PassportViewData | null>(null);
  const [status, setStatus] = useState("Loading your passport…");
  const [reload, setReload] = useState(0);

  useEffect(() => {
    let active = true;
    getPassport()
      .then((view) => {
        if (active) {
          setPassport(toViewData(view));
          setStatus("Passport loaded.");
        }
      })
      .catch(() => {
        if (active) setStatus("Couldn't load your passport.");
      });
    return () => {
      active = false;
    };
  }, [reload]);

  const onExport = useCallback(async () => {
    try {
      download("assemble-passport.html", await exportPassportHtml(), "text/html");
    } catch {
      setStatus("Couldn't export the passport.");
    }
  }, []);

  const onExportBackup = useCallback(async () => {
    try {
      download("assemble-backup.json", await exportBackup(), "application/json");
    } catch {
      setStatus("Couldn't export the backup.");
    }
  }, []);

  const onRestoreBackup = useCallback(async (file: File) => {
    try {
      await restoreBackup(await file.text());
      setStatus("Backup restored.");
      setReload((value) => value + 1);
    } catch {
      setStatus("Couldn't restore that backup.");
    }
  }, []);

  const onExportDiagnostics = useCallback(async () => {
    try {
      download("assemble-diagnostics.json", await exportDiagnostics([]), "application/json");
    } catch {
      setStatus("Couldn't export diagnostics.");
    }
  }, []);

  return (
    <PassportView
      onExport={() => void onExport()}
      onExportBackup={() => void onExportBackup()}
      onExportDiagnostics={() => void onExportDiagnostics()}
      onPrint={() => window.print()}
      onRestoreBackup={onRestoreBackup}
      passport={passport}
      status={status}
    />
  );
}
