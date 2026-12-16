import { ScreenFrame } from "./ScreenFrame";

export type MissionBoardSummary = {
  mission_key: string;
  mission_id: string;
  mission_version: string;
  pack_id: string;
  pack_version: string;
  title: string;
  sector_id: string | null;
  specialization_id: string;
  experience_band: string;
  kind: string;
  sequence: number;
  origin: "bundled" | "local" | "installed";
};

export type MissionBoardProps = {
  missions: MissionBoardSummary[];
  selectedMissionKey: string | null;
  status: string;
  onSelect: (missionKey: string) => void;
};

export function MissionBoardScreen({
  missions,
  selectedMissionKey,
  status,
  onSelect,
}: MissionBoardProps) {
  return (
    <ScreenFrame title="Missions">
      <p className="mission-board-status" role="status">
        {status}
      </p>
      {missions.length === 0 ? (
        <p className="empty-state">
          No missions are ready yet. Choose and download a target first.
        </p>
      ) : (
        <ul className="mission-board-list">
          {missions.map((mission) => (
            <li data-mission-key={mission.mission_key} key={mission.mission_key}>
              <button
                aria-current={mission.mission_key === selectedMissionKey ? "true" : undefined}
                className={
                  mission.mission_key === selectedMissionKey ? "mission selected" : "mission"
                }
                onClick={() => onSelect(mission.mission_key)}
                type="button"
              >
                <strong>{mission.title}</strong>
                <span>{mission.kind}</span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </ScreenFrame>
  );
}
