import { useEffect, useState } from "react";
import { getMissionQueue, getStarterMission, type MissionSummary } from "../mission-api";
import { MissionWorkspace } from "../StarterWorkspace";

const BAND_LABELS: Record<string, string> = {
  foundation: "Foundation",
  entry: "Entry",
  practitioner: "Mid",
  advanced: "Senior",
};

type LoadState = {
  status: "loading" | "ready" | "error";
  installed: MissionSummary[];
  starterKey: string | null;
  starterTitle: string;
};

export type MissionsScreenProps = {
  onOpenPath: () => void;
};

export function MissionsScreen({ onOpenPath }: MissionsScreenProps) {
  const [selectedKey, setSelectedKey] = useState<string | null>(null);
  const [state, setState] = useState<LoadState>({
    status: "loading",
    installed: [],
    starterKey: null,
    starterTitle: "Starter tutorial",
  });

  useEffect(() => {
    let active = true;
    Promise.all([getMissionQueue(), getStarterMission()])
      .then(([installed, starter]) => {
        if (!active) return;
        setState({
          status: "ready",
          installed,
          starterKey: starter.mission_key,
          starterTitle: starter.title,
        });
      })
      .catch(() => {
        if (active) setState((previous) => ({ ...previous, status: "error" }));
      });
    return () => {
      active = false;
    };
  }, []);

  if (selectedKey) {
    return (
      <div className="screen" aria-label="Mission workspace">
        <div className="screen-actions">
          <button onClick={() => setSelectedKey(null)} type="button">
            ← Back to missions
          </button>
        </div>
        <MissionWorkspace missionKey={selectedKey} />
      </div>
    );
  }

  if (state.status === "loading") {
    return (
      <section className="screen" aria-label="Missions">
        <h2>Missions</h2>
        <p role="status">Loading your missions…</p>
      </section>
    );
  }

  if (state.status === "error") {
    return (
      <section className="screen" aria-label="Missions">
        <h2>Missions</h2>
        <p role="alert">
          We couldn't load your missions. Your saved work is still on this computer.
        </p>
        <div className="screen-actions">
          <button
            onClick={() => setState((previous) => ({ ...previous, status: "loading" }))}
            type="button"
          >
            Try again
          </button>
        </div>
      </section>
    );
  }

  const hasInstalled = state.installed.length > 0;

  return (
    <section className="screen" aria-label="Missions">
      <h2>Missions</h2>
      {!hasInstalled ? (
        <p className="empty-state">
          Your chosen path isn't downloaded yet. Download it to unlock your role's missions.
        </p>
      ) : null}
      {!hasInstalled ? (
        <div className="screen-actions">
          <button onClick={onOpenPath} type="button">
            Download your path
          </button>
        </div>
      ) : null}
      <ul className="mission-board-list">
        {state.starterKey ? (
          <li data-mission-key={state.starterKey}>
            <button onClick={() => setSelectedKey(state.starterKey)} type="button">
              <strong>{state.starterTitle}</strong>
              <span>Tutorial</span>
            </button>
          </li>
        ) : null}
        {state.installed.map((mission) => (
          <li data-mission-key={mission.mission_key} key={mission.mission_key}>
            <button onClick={() => setSelectedKey(mission.mission_key)} type="button">
              <strong>{mission.title}</strong>
              <span>
                {BAND_LABELS[mission.experience_band] ?? mission.experience_band}
                {mission.sector_id ? ` · ${mission.sector_id}` : ""}
              </span>
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}
