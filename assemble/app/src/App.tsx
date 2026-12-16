import { Plus } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { LogoMark } from "./components/LogoMark";
import { QuoteFooter } from "./components/QuoteFooter";
import {
  addTarget,
  archiveTarget,
  getProfile,
  getRoleCatalog,
  listTargets,
  reorderTargets,
  saveProfile,
  setActiveTarget,
  updateTarget,
  type ProfileInput,
  type ProfileView,
  type RoleCatalogView,
  type TargetInput,
  type TargetView,
} from "./mission-api";
import {
  normalizePath,
  resolveLaunchRoute,
  resolveRoute,
  routes,
  settingsSections,
  type SettingsSection,
} from "./routes";
import {
  AboutSettings,
  AppearanceSettings,
  EmptyScreen,
  HomeScreen,
  OnboardingScreen,
  ProfileScreen,
  TargetsScreen,
  TargetTabs,
  type OnboardingStep,
} from "./screens/LearnerScreens";
import { DiagnosticsChecks } from "./screens/DiagnosticsChecks";
import { AiSettings } from "./screens/AiSettings";
import { MissionsScreen } from "./screens/MissionsScreen";
import { PathSetupScreen } from "./screens/PathSetupScreen";
import { applyThemeSetting, loadThemeSetting, saveThemeSetting, type ThemeSetting } from "./theme";

const ACTION_ERROR = "We couldn't save that change. Please try again.";

type LoadedData = {
  profile: ProfileView | null;
  targets: TargetView[];
  catalog: RoleCatalogView;
};

type LoadState = "loading" | "ready" | "error";

export default function App() {
  const [path, setPath] = useState(() => normalizePath(window.location.pathname));
  const [theme, setTheme] = useState<ThemeSetting>(() => loadThemeSetting());
  const [profile, setProfile] = useState<ProfileView | null>(null);
  const [targets, setTargets] = useState<TargetView[]>([]);
  const [catalog, setCatalog] = useState<RoleCatalogView | null>(null);
  const [loadState, setLoadState] = useState<LoadState>("loading");
  const [reloadToken, setReloadToken] = useState(0);
  const [actionError, setActionError] = useState("");
  const [onboardingStep, setOnboardingStep] = useState<OnboardingStep>("welcome");

  useEffect(() => {
    const cleanup = applyThemeSetting(theme);
    return cleanup;
  }, [theme]);

  useEffect(() => {
    const onPopState = () => setPath(normalizePath(window.location.pathname));
    window.addEventListener("popstate", onPopState);
    return () => window.removeEventListener("popstate", onPopState);
  }, []);

  const navigate = useCallback((nextPath: string) => {
    if (normalizePath(window.location.pathname) === normalizePath(nextPath)) return;
    window.history.pushState({}, "", nextPath);
    setPath(normalizePath(nextPath));
  }, []);

  const changeTheme = useCallback((value: ThemeSetting) => {
    setTheme(value);
    saveThemeSetting(value);
  }, []);

  const loadData = useCallback(async (): Promise<LoadedData> => {
    const [nextProfile, nextTargets, nextCatalog] = await Promise.all([
      getProfile(),
      listTargets(),
      getRoleCatalog(),
    ]);
    return { profile: nextProfile, targets: nextTargets, catalog: nextCatalog };
  }, []);

  const applyData = useCallback((data: LoadedData) => {
    setProfile(data.profile);
    setTargets(data.targets);
    setCatalog(data.catalog);
  }, []);

  useEffect(() => {
    let active = true;
    void loadData()
      .then((data) => {
        if (!active) return;
        applyData(data);
        setLoadState("ready");
        if (data.profile === null) navigate("/onboarding");
      })
      .catch(() => {
        if (active) setLoadState("error");
      });
    return () => {
      active = false;
    };
  }, [applyData, loadData, navigate, reloadToken]);

  const retry = useCallback(() => {
    setLoadState("loading");
    setReloadToken((value) => value + 1);
  }, []);

  const saveWithRefresh = useCallback(
    async (work: () => Promise<unknown>) => {
      setActionError("");
      try {
        await work();
        applyData(await loadData());
      } catch (error) {
        const message =
          typeof error === "string" && error.trim()
            ? error
            : error instanceof Error && error.message
              ? error.message
              : ACTION_ERROR;
        setActionError(message);
        throw new Error(message, { cause: error });
      }
    },
    [applyData, loadData],
  );

  const runSilent = useCallback(
    (work: () => Promise<unknown>) => {
      void saveWithRefresh(work).catch(() => undefined);
    },
    [saveWithRefresh],
  );

  const handleSaveProfile = useCallback(
    (input: ProfileInput) => saveWithRefresh(() => saveProfile(input)),
    [saveWithRefresh],
  );

  const handleAddTarget = useCallback(
    (input: TargetInput) => saveWithRefresh(() => addTarget(input)),
    [saveWithRefresh],
  );

  const handleUpdateTarget = useCallback(
    (id: string, input: TargetInput) => saveWithRefresh(() => updateTarget(id, input)),
    [saveWithRefresh],
  );

  const handleArchiveTarget = useCallback(
    (id: string) => saveWithRefresh(() => archiveTarget(id)),
    [saveWithRefresh],
  );

  const handleReorderTargets = useCallback(
    (ids: string[]) => saveWithRefresh(() => reorderTargets(ids)),
    [saveWithRefresh],
  );

  const handleSetActiveTarget = useCallback(
    (id: string) => saveWithRefresh(() => setActiveTarget(id)),
    [saveWithRefresh],
  );

  const route = resolveRoute(resolveLaunchRoute(profile, path));
  const activeSettings = route.section ?? "appearance";

  const renderSettings = (section: SettingsSection) => (
    <div className="settings-layout">
      <nav aria-label="Settings sections" className="settings-nav">
        {settingsSections.map((item) => (
          <button
            aria-current={item.id === section ? "page" : undefined}
            className={item.id === section ? "settings-item active" : "settings-item"}
            key={item.id}
            onClick={() => navigate(item.path)}
            type="button"
          >
            {item.label}
          </button>
        ))}
      </nav>
      {section === "appearance" ? (
        <AppearanceSettings onThemeChange={changeTheme} theme={theme} />
      ) : section === "ai" ? (
        <AiSettings />
      ) : section === "diagnostics" ? (
        <DiagnosticsChecks />
      ) : (
        <AboutSettings />
      )}
    </div>
  );

  const renderLoading = () => (
    <EmptyScreen heading="Getting things ready" text="Loading your profile and targets." />
  );

  const renderError = () => (
    <div className="load-error">
      <EmptyScreen
        heading="We couldn't load your details"
        text="Your information is still on this computer. Please try again."
      />
      <div className="screen-actions">
        <button onClick={retry} type="button">
          Try again
        </button>
      </div>
    </div>
  );

  const renderScreen = () => {
    if (loadState === "loading") return renderLoading();
    if (loadState === "error" || catalog === null) return renderError();

    switch (route.id) {
      case "home":
        return (
          <HomeScreen
            onChooseTarget={() =>
              navigate(
                targets.some((target) => target.archivedAt === null) ? "/targets" : "/onboarding",
              )
            }
            onOpenMissions={() => navigate("/missions")}
            onViewEvidence={() => navigate("/evidence")}
          />
        );
      case "onboarding":
        return (
          <OnboardingScreen
            catalog={catalog}
            onExit={() => navigate("/home")}
            onSaveProfile={handleSaveProfile}
            onSaveTarget={handleAddTarget}
            onStepChange={setOnboardingStep}
            profile={profile}
            step={onboardingStep}
            targets={targets}
          />
        );
      case "targets":
        return (
          <TargetsScreen
            catalog={catalog}
            onAddTarget={handleAddTarget}
            onArchiveTarget={handleArchiveTarget}
            onOpenHome={() => navigate("/home")}
            onReorderTargets={handleReorderTargets}
            onSetActiveTarget={handleSetActiveTarget}
            onUpdateTarget={handleUpdateTarget}
            targets={targets}
          />
        );
      case "progress":
        return (
          <EmptyScreen
            heading="No progress yet"
            text="Complete a mission or an interview answer to see your readiness."
          />
        );
      case "missions":
        return <MissionsScreen onOpenPath={() => navigate("/path")} />;
      case "path":
        return <PathSetupScreen onOpenMissions={() => navigate("/missions")} />;
      case "interview":
        return (
          <EmptyScreen
            heading="No questions yet"
            text="Interview questions for your target will appear here."
          />
        );
      case "history":
        return (
          <EmptyScreen
            heading="Nothing here yet"
            text="Your attempts and answers will be listed here."
          />
        );
      case "evidence":
        return (
          <EmptyScreen
            heading="No evidence yet"
            text="Finished missions become evidence you can export."
          />
        );
      case "profile":
        return (
          <ProfileScreen
            catalog={catalog}
            onAddTarget={handleAddTarget}
            onArchiveTarget={handleArchiveTarget}
            onOpenTargets={() => navigate("/targets")}
            onReorderTargets={handleReorderTargets}
            onSaveProfile={handleSaveProfile}
            onSetActiveTarget={handleSetActiveTarget}
            onUpdateTarget={handleUpdateTarget}
            profile={profile}
            targets={targets}
          />
        );
      case "settings":
        return renderSettings(activeSettings);
      case "help":
        return <EmptyScreen heading="Help" text="Help will appear here." />;
    }
  };

  return (
    <div className="app-shell">
      <aside className="side-nav" aria-label="Main navigation">
        <div className="side-brand">
          <LogoMark width={44} />
          <div>
            <h1>Assemble</h1>
            <p>Initiate. Gradient. Propagate.</p>
          </div>
        </div>
        {(["learn", "application", "support"] as const).map((section) => (
          <div className="side-section" key={section}>
            <p className="side-section-title">{section}</p>
            {routes
              .filter((item) => item.sidebar && item.section === section)
              .map((item) => (
                <button
                  aria-current={item.id === route.id ? "page" : undefined}
                  className={item.id === route.id ? "side-item active" : "side-item"}
                  key={item.id}
                  onClick={() => navigate(item.path)}
                  title={item.label}
                  type="button"
                >
                  <span className="side-label">{item.label}</span>
                </button>
              ))}
          </div>
        ))}
      </aside>
      <div className="main-area">
        <header className="top-bar">
          {loadState === "ready" && catalog !== null ? (
            <TargetTabs
              catalog={catalog}
              onSelect={(id) => runSilent(() => setActiveTarget(id))}
              targets={targets}
            />
          ) : (
            <div aria-label="Targets" className="target-tabs" role="tablist" />
          )}
          <button onClick={() => navigate("/targets")} title="Add a target" type="button">
            <Plus aria-hidden="true" size={16} /> Add target
          </button>
        </header>
        <main className="content">
          {actionError && (
            <p aria-live="polite" className="app-error" role="alert">
              {actionError}
            </p>
          )}
          {renderScreen()}
        </main>
      </div>
      <QuoteFooter />
    </div>
  );
}
