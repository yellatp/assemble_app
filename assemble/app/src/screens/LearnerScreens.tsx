import type { ThemeSetting } from "../theme";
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
  onOpenMissions: () => void;
  onViewEvidence: () => void;
};

export function HomeScreen({ onChooseTarget, onOpenMissions, onViewEvidence }: HomeScreenProps) {
  return (
    <section className="screen home-screen">
      <h1 className="home-title">Your workshop</h1>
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
          <h2>Work missions</h2>
          <p>Build on real synthetic systems and improve with each attempt.</p>
          <button onClick={onOpenMissions} type="button">
            Open missions
          </button>
        </article>
        <article className="home-card">
          <h2>Build evidence</h2>
          <p>Turn finished work into a record you can take with you.</p>
          <button onClick={onViewEvidence} type="button">
            View evidence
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
  return (
    <section className="screen settings-panel">
      <h1>About</h1>
      <dl className="about-facts">
        <dt>Application</dt>
        <dd>Assemble</dd>
        <dt>Version</dt>
        <dd>0.1.0</dd>
        <dt>Open-source licenses</dt>
        <dd>License notices ship with the application source.</dd>
      </dl>
    </section>
  );
}
