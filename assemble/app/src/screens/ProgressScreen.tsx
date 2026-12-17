import { useEffect, useState } from "react";
import {
  getPassport,
  getRoleCatalog,
  getSkillProgress,
  listTargets,
  type RoleCatalogView,
  type SkillProgressView,
  type SkillStatus,
  type TargetView,
} from "../mission-api";
import type { PassportView } from "@assemble/schemas";
import { bandLabel, formatTargetLabel } from "./LearnerSetupScreens";

type LoadedData = {
  targets: TargetView[];
  catalog: RoleCatalogView;
  passport: PassportView;
  skillProgress: SkillProgressView[];
};

const SKILL_STATUS_LABELS: Record<SkillStatus, string> = {
  not_started: "Not started",
  practised: "Practised",
  demonstrated: "Demonstrated",
};

type State = { status: "loading" } | { status: "error" } | { status: "ready"; data: LoadedData };

function formatDate(value: string | null): string {
  if (!value) return "Not set";
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return date.toLocaleDateString(undefined, { year: "numeric", month: "short", day: "numeric" });
}

export function ProgressScreen() {
  const [state, setState] = useState<State>({ status: "loading" });
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    let active = true;
    Promise.all([listTargets(), getRoleCatalog(), getPassport(), getSkillProgress()])
      .then(([targets, catalog, passport, skillProgress]) => {
        if (active)
          setState({ status: "ready", data: { targets, catalog, passport, skillProgress } });
      })
      .catch(() => {
        if (active) setState({ status: "error" });
      });
    return () => {
      active = false;
    };
  }, [reloadToken]);

  if (state.status === "loading") {
    return (
      <section className="screen" aria-label="Progress">
        <h1>Progress</h1>
        <p role="status">Loading your progress…</p>
      </section>
    );
  }

  if (state.status === "error") {
    return (
      <section className="screen" aria-label="Progress">
        <h1>Progress</h1>
        <p role="alert">We couldn't load your progress. Your data is still on this computer.</p>
        <div className="screen-actions">
          <button onClick={() => setReloadToken((value) => value + 1)} type="button">
            Try again
          </button>
        </div>
      </section>
    );
  }

  const { targets, catalog, passport, skillProgress } = state.data;
  const current = targets.filter((target) => target.active && target.archivedAt === null);
  const archived = targets.filter((target) => target.archivedAt !== null);
  const completedMissions = passport.attempts.filter((entry) => entry.attempt.completed);

  return (
    <section className="screen" aria-label="Progress">
      <h1>Progress</h1>

      <div className="analytics-grid" role="list" aria-label="Analytics">
        <div className="analytics-cell" role="listitem">
          <span className="analytics-value">{current.length}</span>
          <span className="analytics-label">Current goals</span>
        </div>
        <div className="analytics-cell" role="listitem">
          <span className="analytics-value">{completedMissions.length}</span>
          <span className="analytics-label">Missions completed</span>
        </div>
        <div className="analytics-cell" role="listitem">
          <span className="analytics-value">{archived.length}</span>
          <span className="analytics-label">Archived</span>
        </div>
        <div className="analytics-cell" role="listitem">
          <span className="analytics-value">{passport.totalHintsUsed}</span>
          <span className="analytics-label">Hints used</span>
        </div>
      </div>

      <h3>Current goals</h3>
      {current.length === 0 ? (
        <p className="empty-state">No active goals. Set a target to begin.</p>
      ) : (
        <ul className="goal-list">
          {current.map((target) => (
            <li className="goal-row" key={target.id}>
              <div>
                <strong>{formatTargetLabel(target, catalog)}</strong>
                <span>{bandLabel(target.experienceBand)}</span>
              </div>
              <span className="goal-meta">Created {formatDate(target.createdAt)}</span>
            </li>
          ))}
        </ul>
      )}

      <h3>Completed missions</h3>
      {completedMissions.length === 0 ? (
        <p className="empty-state">No completed missions yet.</p>
      ) : (
        <ul className="goal-list">
          {completedMissions.map((entry) => (
            <li className="goal-row" key={entry.attempt.id}>
              <div>
                <strong>{entry.attempt.missionId}</strong>
                <span>Completed</span>
              </div>
              <span className="goal-meta">
                {formatDate(new Date(entry.attempt.updatedAt * 1000).toISOString())}
              </span>
            </li>
          ))}
        </ul>
      )}

      <h3>Archived</h3>
      {archived.length === 0 ? (
        <p className="empty-state">Nothing archived yet.</p>
      ) : (
        <ul className="goal-list">
          {archived.map((target) => (
            <li className="goal-row" key={target.id}>
              <div>
                <strong>{formatTargetLabel(target, catalog)}</strong>
                <span>{bandLabel(target.experienceBand)}</span>
              </div>
              <span className="goal-meta">Archived</span>
            </li>
          ))}
        </ul>
      )}

      <h3>Skills</h3>
      {skillProgress.length === 0 ? (
        <p className="empty-state">No skill map loaded.</p>
      ) : (
        skillProgress.map((progress) => (
          <section key={progress.specializationId} className="skill-progress">
            <h4>{progress.specializationId}</h4>
            <ul className="skill-list">
              {progress.skills.map((skill) => (
                <li className={`skill-row ${skill.status}`} key={skill.id}>
                  <span>{skill.label}</span>
                  <span className="skill-status">{SKILL_STATUS_LABELS[skill.status]}</span>
                  {skill.status === "demonstrated" && skill.followUp ? (
                    <span className="skill-follow-up">{skill.followUp}</span>
                  ) : null}
                </li>
              ))}
            </ul>
            {progress.recommendedMissionTitle ? (
              <p className="skill-recommendation">
                Next: <strong>{progress.recommendedMissionTitle}</strong>
              </p>
            ) : null}
          </section>
        ))
      )}

      <p className="practice-disclaimer">
        This is self-recorded practice, not verified certification.
      </p>
    </section>
  );
}
