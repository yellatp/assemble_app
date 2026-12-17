import { useState } from "react";
import type { ThemeSetting } from "../theme";
import { checkForAppUpdate, type AppUpdateStatus } from "../update-api";
import { PROMISE } from "./LearnerSetupScreens";

export {
  EmptyScreen,
  OnboardingScreen,
  PRIVACY_PROMISE,
  ProfileFields,
  ProfileScreen,
  TAGLINE,
  TargetFields,
  TargetManager,
  TargetsScreen,
  TargetTabs,
  bandLabel,
  emptyProfileDraft,
  emptyTargetDraft,
  formatTargetLabel,
  profileToDraft,
  targetToDraft,
  toProfileInput,
  toTargetInput,
  validateProfileDraft,
  validateTargetDraft,
  withToggledSector,
} from "./LearnerSetupScreens";
export type {
  EmptyScreenProps,
  OnboardingScreenProps,
  OnboardingStep,
  ProfileDraft,
  ProfileFieldsProps,
  ProfileScreenProps,
  TargetDraft,
  TargetFieldsProps,
  TargetManagerProps,
  TargetsScreenProps,
  TargetTabsProps,
} from "./LearnerSetupScreens";

export type HomeScreenProps = {
  onChooseTarget: () => void;
  onOpenTasks: () => void;
  onViewProgress: () => void;
};

export function HomeScreen({ onChooseTarget, onOpenTasks, onViewProgress }: HomeScreenProps) {
  return (
    <section className="screen home-screen">
      <h1 className="home-title">Dashboard</h1>
      <p className="promise">{PROMISE}</p>
      <div className="home-cards">
        <article className="home-card">
          <h2>Choose a target</h2>
          <p>Set the role, level and sector you are working toward.</p>
          <button onClick={onChooseTarget} type="button">
            Choose a target
          </button>
        </article>
        <article className="home-card">
          <h2>Work tasks</h2>
          <p>Build on real systems and improve with each attempt.</p>
          <button onClick={onOpenTasks} type="button">
            Open tasks
          </button>
        </article>
        <article className="home-card">
          <h2>Track progress</h2>
          <p>See your goals, finished work and analytics in one place.</p>
          <button onClick={onViewProgress} type="button">
            View progress
          </button>
        </article>
      </div>
    </section>
  );
}

export type AppearanceSettingsProps = {
  theme: ThemeSetting;
  onThemeChange: (theme: ThemeSetting) => void;
};

export function AppearanceSettings({ theme, onThemeChange }: AppearanceSettingsProps) {
  return (
    <section className="screen settings-panel">
      <h1>Appearance</h1>
      <label className="setting-row" htmlFor="theme-setting">
        Theme
        <select
          id="theme-setting"
          onChange={(event) => onThemeChange(event.target.value as ThemeSetting)}
          value={theme}
        >
          <option value="system">System</option>
          <option value="light">Light</option>
          <option value="dark">Dark</option>
        </select>
      </label>
    </section>
  );
}

export function AboutSettings() {
  const [update, setUpdate] = useState<AppUpdateStatus | "idle">("idle");
  const [checking, setChecking] = useState(false);

  const handleCheck = async () => {
    setChecking(true);
    setUpdate(await checkForAppUpdate());
    setChecking(false);
  };

  return (
    <section className="screen settings-panel">
      <h1>About</h1>
      <dl className="about-facts">
        <dt>Application</dt>
        <dd>Assemble</dd>
        <dt>Version</dt>
        <dd>0.1.0</dd>
        <dt>Updates</dt>
        <dd>
          <button disabled={checking} onClick={handleCheck} type="button">
            {checking ? "Checking…" : "Check for updates"}
          </button>
          {update === "idle" ? null : update.state === "available" ? (
            <p role="status">Update {update.version} is available.</p>
          ) : update.state === "up-to-date" ? (
            <p role="status">You're on the latest version.</p>
          ) : (
            <p role="status">Couldn't check for updates right now.</p>
          )}
        </dd>
        <dt>Open-source licenses</dt>
        <dd>License notices ship with the application source.</dd>
      </dl>
    </section>
  );
}

export function HelpSettings() {
  return (
    <section className="screen settings-panel">
      <h1>Help</h1>
      <p>
        Setup and guide material lives in the Docs page (sidebar → Docs). Everything else is on this
        computer: your profile, targets, tasks and evidence never leave your machine.
      </p>
      <dl className="about-facts">
        <dt>Choose a target</dt>
        <dd>Dashboard → Choose a target, then its tasks download automatically.</dd>
        <dt>Work</dt>
        <dd>Tasks lists your installed missions and the starter tutorial.</dd>
        <dt>Track</dt>
        <dd>Progress shows your current goals, finished goals and analytics.</dd>
      </dl>
    </section>
  );
}
