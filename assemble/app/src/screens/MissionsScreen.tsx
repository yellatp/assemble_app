import { useEffect, useState } from "react";
import { getStarterMission, type MissionView } from "../mission-api";
import { MissionWorkspace } from "../StarterWorkspace";

type MissionLoadState = {
  status: "loading" | "ready" | "error";
  mission: MissionView | null;
};

export function MissionsScreen() {
  const [reloadToken, setReloadToken] = useState(0);
  const [state, setState] = useState<MissionLoadState>({
    status: "loading",
    mission: null,
  });

  useEffect(() => {
    let active = true;
    getStarterMission()
      .then((mission) => {
        if (active) setState({ status: "ready", mission });
      })
      .catch(() => {
        if (active) setState({ status: "error", mission: null });
      });
    return () => {
      active = false;
    };
  }, [reloadToken]);

  if (state.status === "loading") {
    return (
      <section className="screen" aria-label="Missions">
        <h2>Missions</h2>
        <p role="status">Loading your mission…</p>
      </section>
    );
  }

  if (state.status === "error" || !state.mission) {
    return (
      <section className="screen" aria-label="Missions">
        <h2>Missions</h2>
        <p role="alert">
          We couldn't load your mission. Your saved work is still on this computer.
        </p>
        <button
          onClick={() => {
            setState({ status: "loading", mission: null });
            setReloadToken((value) => value + 1);
          }}
          type="button"
        >
          Try again
        </button>
      </section>
    );
  }

  return <MissionWorkspace missionKey={state.mission.mission_key} />;
}
