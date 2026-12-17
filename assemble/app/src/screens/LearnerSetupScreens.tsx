import { useState } from "react";
import { LogoMark } from "../components/LogoMark";
import { exportBackup, resetProfile, restoreBackup } from "../mission-api";
import type {
  AvatarColor,
  ProfileInput,
  ProfileStatus,
  ProfileView,
  RoleCatalogView,
  TargetInput,
  TargetView,
} from "../mission-api";

export const TAGLINE = "It's never too late to unlearn and re-learn.";
export const PROMISE =
  "Graduate with more than knowledge. Develop the thinking, judgment, and practical capabilities to operate in a professional environment.";
export const PRIVACY_PROMISE = "Everything you do here stays on this computer.";

const ONBOARDING_STEPS = ["welcome", "profile", "target", "finish"] as const;
export type OnboardingStep = (typeof ONBOARDING_STEPS)[number];

const STEP_LABELS: Record<OnboardingStep, string> = {
  welcome: "Welcome",
  profile: "Profile",
  target: "First target",
  finish: "Finish",
};

const STATUS_LABELS: Record<ProfileStatus, string> = {
  student: "Student",
  graduate: "Graduate",
  career_switcher: "Changing careers",
  professional: "Working professional",
};

const AVATAR_COLOR_LABELS: Record<AvatarColor, string> = {
  orange: "Orange",
  teal: "Teal",
  yellow: "Yellow",
  navy: "Navy",
};

const BAND_LABELS: Record<string, string> = {
  foundation: "Foundation",
  entry: "Entry",
  practitioner: "Mid",
  advanced: "Senior",
};

function errorMessage(error: unknown, fallback: string): string {
  const message =
    typeof error === "string" ? error : error instanceof Error ? error.message : undefined;
  return message?.trim() ? message : fallback;
}

export type EmptyScreenProps = {
  heading: string;
  text: string;
};

export function EmptyScreen({ heading, text }: EmptyScreenProps) {
  return (
    <section className="screen empty-screen">
      <LogoMark width={72} />
      <h1>{heading}</h1>
      <p className="empty-state">{text}</p>
    </section>
  );
}

export type ProfileDraft = {
  displayName: string;
  status: ProfileStatus;
  avatarColor: AvatarColor;
  weeklyHours: string;
};

export function emptyProfileDraft(): ProfileDraft {
  return {
    displayName: "",
    status: "student",
    avatarColor: "orange",
    weeklyHours: "4",
  };
}

export function profileToDraft(profile: ProfileView): ProfileDraft {
  return {
    displayName: profile.displayName,
    status: profile.status,
    avatarColor: profile.avatarColor,
    weeklyHours: String(profile.weeklyHours),
  };
}

export function validateProfileDraft(draft: ProfileDraft): string[] {
  const errors: string[] = [];
  const name = draft.displayName.trim();
  if (!name) errors.push("Add your name so we know what to call you.");
  else if (name.length > 40) errors.push("Keep your name to 40 characters or fewer.");
  const hours = Number(draft.weeklyHours);
  if (!Number.isInteger(hours) || hours < 1 || hours > 40) {
    errors.push("Choose 1 to 40 hours a week so your plan fits your life.");
  }
  return errors;
}

export function toProfileInput(draft: ProfileDraft): ProfileInput {
  return {
    displayName: draft.displayName.trim(),
    status: draft.status,
    avatarColor: draft.avatarColor,
    weeklyHours: Number(draft.weeklyHours),
  };
}

function ErrorList({ errors }: { errors: string[] }) {
  if (errors.length === 0) return null;
  return (
    <ul className="field-errors" role="alert">
      {errors.map((error) => (
        <li key={error}>{error}</li>
      ))}
    </ul>
  );
}

export type ProfileFieldsProps = {
  value: ProfileDraft;
  onChange: (value: ProfileDraft) => void;
  errors: string[];
  idPrefix: string;
};

export function ProfileFields({ value, onChange, errors, idPrefix }: ProfileFieldsProps) {
  return (
    <div className="setup-form profile-fields">
      <ErrorList errors={errors} />
      <label htmlFor={`${idPrefix}-name`}>
        Your name
        <input
          id={`${idPrefix}-name`}
          maxLength={40}
          onChange={(event) => onChange({ ...value, displayName: event.target.value })}
          type="text"
          value={value.displayName}
        />
      </label>
      <label htmlFor={`${idPrefix}-status`}>
        Where you are now
        <select
          id={`${idPrefix}-status`}
          onChange={(event) => onChange({ ...value, status: event.target.value as ProfileStatus })}
          value={value.status}
        >
          {(Object.keys(STATUS_LABELS) as ProfileStatus[]).map((status) => (
            <option key={status} value={status}>
              {STATUS_LABELS[status]}
            </option>
          ))}
        </select>
      </label>
      <fieldset className="avatar-options">
        <legend>Avatar color</legend>
        {(Object.keys(AVATAR_COLOR_LABELS) as AvatarColor[]).map((color) => (
          <label className="avatar-option" key={color}>
            <input
              checked={value.avatarColor === color}
              name={`${idPrefix}-avatar`}
              onChange={() => onChange({ ...value, avatarColor: color })}
              type="radio"
              value={color}
            />
            <span aria-hidden="true" className={`avatar-swatch ${color}`} />
            {AVATAR_COLOR_LABELS[color]}
          </label>
        ))}
      </fieldset>
      <label htmlFor={`${idPrefix}-hours`}>
        Hours you can spend each week
        <input
          id={`${idPrefix}-hours`}
          max={40}
          min={1}
          onChange={(event) => onChange({ ...value, weeklyHours: event.target.value })}
          type="number"
          value={value.weeklyHours}
        />
      </label>
    </div>
  );
}

export type TargetDraft = {
  familyId: string;
  specializationId: string;
  experienceBand: string;
  primarySector: string | null;
  secondarySector: string | null;
  targetDate: string;
};

export function emptyTargetDraft(catalog: RoleCatalogView): TargetDraft {
  const family = catalog.families.find((item) => item.available);
  const specialization = catalog.specializations.find(
    (item) => item.available && item.familyId === family?.id,
  );
  return {
    familyId: family?.id ?? "",
    specializationId: specialization?.id ?? "",
    experienceBand: specialization?.bands[0] ?? "",
    primarySector: null,
    secondarySector: null,
    targetDate: "",
  };
}

export function targetToDraft(target: TargetView, catalog: RoleCatalogView): TargetDraft {
  const specialization = catalog.specializations.find(
    (item) => item.id === target.specializationId,
  );
  return {
    familyId: specialization?.familyId ?? "",
    specializationId: target.specializationId,
    experienceBand: target.experienceBand,
    primarySector: target.primarySector,
    secondarySector: target.secondarySector,
    targetDate: target.targetDate ?? "",
  };
}

export function withToggledSector(draft: TargetDraft, sectorId: string): TargetDraft {
  const chosen = [draft.primarySector, draft.secondarySector].filter(
    (id): id is string => id !== null,
  );
  let next: string[];
  if (chosen.includes(sectorId)) {
    next = chosen.filter((id) => id !== sectorId);
  } else if (chosen.length >= 2) {
    return draft;
  } else {
    next = [...chosen, sectorId];
  }
  return {
    ...draft,
    primarySector: next[0] ?? null,
    secondarySector: next[1] ?? null,
  };
}

export function validateTargetDraft(draft: TargetDraft, catalog: RoleCatalogView): string[] {
  const errors: string[] = [];
  const specialization = catalog.specializations.find(
    (item) => item.id === draft.specializationId && item.available,
  );
  if (!specialization) {
    errors.push("Choose a role that is ready to use.");
  } else {
    if (!specialization.bands.includes(draft.experienceBand)) {
      errors.push("Choose your experience level.");
    }
    const availableSectorIds = catalog.sectors
      .filter((sector) => sector.available)
      .map((sector) => sector.id);
    if (
      (draft.primarySector !== null && !availableSectorIds.includes(draft.primarySector)) ||
      (draft.secondarySector !== null && !availableSectorIds.includes(draft.secondarySector))
    ) {
      errors.push("Choose an available sector.");
    }
    if (
      draft.primarySector !== null &&
      draft.secondarySector !== null &&
      draft.primarySector === draft.secondarySector
    ) {
      errors.push("Choose two different sectors.");
    }
  }
  if (draft.targetDate && Number.isNaN(Date.parse(draft.targetDate))) {
    errors.push("Choose a valid target date.");
  }
  return [...new Set(errors)];
}

export function toTargetInput(draft: TargetDraft): TargetInput {
  return {
    specializationId: draft.specializationId,
    experienceBand: draft.experienceBand,
    primarySector: draft.primarySector,
    secondarySector: draft.secondarySector,
    targetDate: draft.targetDate || null,
  };
}

export function bandLabel(band: string): string {
  return BAND_LABELS[band] ?? band;
}

export type TargetFieldsProps = {
  catalog: RoleCatalogView;
  value: TargetDraft;
  onChange: (value: TargetDraft) => void;
  errors: string[];
  idPrefix: string;
};

export function TargetFields({ catalog, value, onChange, errors, idPrefix }: TargetFieldsProps) {
  const specialization = catalog.specializations.find((item) => item.id === value.specializationId);
  const sectorIds = new Set(specialization?.sectorsWithMissions ?? []);
  const sectors = catalog.sectors.filter((sector) => sector.available && sectorIds.has(sector.id));
  const specializations = catalog.specializations.filter(
    (item) => item.familyId === value.familyId,
  );

  return (
    <div className="setup-form target-fields">
      <ErrorList errors={errors} />
      <label htmlFor={`${idPrefix}-family`}>
        Path family
        <select
          id={`${idPrefix}-family`}
          onChange={(event) => {
            const familyId = event.target.value;
            const first = catalog.specializations.find(
              (item) => item.available && item.familyId === familyId,
            );
            onChange({
              ...value,
              familyId,
              specializationId: first?.id ?? "",
              experienceBand: first?.bands[0] ?? "",
              primarySector: null,
              secondarySector: null,
            });
          }}
          value={value.familyId}
        >
          {catalog.families.map((family) => (
            <option disabled={!family.available} key={family.id} value={family.id}>
              {family.title}
              {family.available ? "" : " — coming later"}
            </option>
          ))}
        </select>
      </label>
      <label htmlFor={`${idPrefix}-specialization`}>
        Role
        <select
          id={`${idPrefix}-specialization`}
          onChange={(event) => {
            const specializationId = event.target.value;
            const next = catalog.specializations.find((item) => item.id === specializationId);
            onChange({
              ...value,
              specializationId,
              experienceBand: next?.bands[0] ?? "",
              primarySector: null,
              secondarySector: null,
            });
          }}
          value={value.specializationId}
        >
          {specializations.map((item) => (
            <option disabled={!item.available} key={item.id} value={item.id}>
              {item.title}
              {item.available ? "" : " — coming later"}
            </option>
          ))}
        </select>
      </label>
      <label htmlFor={`${idPrefix}-band`}>
        Level
        <select
          id={`${idPrefix}-band`}
          onChange={(event) => onChange({ ...value, experienceBand: event.target.value })}
          value={value.experienceBand}
        >
          {(specialization?.bands ?? []).map((band) => (
            <option key={band} value={band}>
              {bandLabel(band)}
            </option>
          ))}
        </select>
      </label>
      {sectors.length > 0 ? (
        <>
          <label htmlFor={`${idPrefix}-primary-sector`}>
            Primary sector
            <select
              id={`${idPrefix}-primary-sector`}
              onChange={(event) =>
                onChange({ ...value, primarySector: event.target.value || null })
              }
              value={value.primarySector ?? ""}
            >
              <option value="">None</option>
              {sectors.map((sector) => (
                <option key={sector.id} value={sector.id}>
                  {sector.title}
                </option>
              ))}
            </select>
          </label>
          <label htmlFor={`${idPrefix}-secondary-sector`}>
            Secondary sector
            <select
              id={`${idPrefix}-secondary-sector`}
              onChange={(event) =>
                onChange({ ...value, secondarySector: event.target.value || null })
              }
              value={value.secondarySector ?? ""}
            >
              <option value="">None</option>
              {sectors
                .filter((sector) => sector.id !== value.primarySector)
                .map((sector) => (
                  <option key={sector.id} value={sector.id}>
                    {sector.title}
                  </option>
                ))}
            </select>
          </label>
        </>
      ) : null}
      <label htmlFor={`${idPrefix}-date`}>
        Target date, optional
        <input
          id={`${idPrefix}-date`}
          onChange={(event) => onChange({ ...value, targetDate: event.target.value })}
          type="date"
          value={value.targetDate}
        />
      </label>
    </div>
  );
}

export function formatTargetLabel(target: TargetView, catalog: RoleCatalogView): string {
  const specialization = catalog.specializations.find(
    (item) => item.id === target.specializationId,
  );
  const sectors = [target.primarySector, target.secondarySector]
    .map((id) => catalog.sectors.find((sector) => sector.id === id)?.title)
    .filter((title): title is string => Boolean(title));
  return [specialization?.title ?? "Your target", ...sectors].join(" + ");
}

export type TargetTabsProps = {
  catalog: RoleCatalogView;
  targets: TargetView[];
  onSelect: (id: string) => void;
};

export function TargetTabs({ catalog, targets, onSelect }: TargetTabsProps) {
  const visible = [...targets]
    .filter((target) => target.archivedAt === null)
    .sort((left, right) => left.position - right.position);
  return (
    <div aria-label="Targets" className="target-tabs" role="tablist">
      {visible.length === 0 ? (
        <span className="target-tabs-empty">No targets yet</span>
      ) : (
        visible.map((target) => (
          <button
            aria-current={target.active ? "page" : undefined}
            aria-selected={target.active}
            className={target.active ? "target-tab active" : "target-tab"}
            key={target.id}
            onClick={() => onSelect(target.id)}
            role="tab"
            title={formatTargetLabel(target, catalog)}
            type="button"
          >
            {formatTargetLabel(target, catalog)}
          </button>
        ))
      )}
    </div>
  );
}

export type OnboardingScreenProps = {
  catalog: RoleCatalogView;
  profile: ProfileView | null;
  targets: TargetView[];
  step: OnboardingStep;
  onStepChange: (step: OnboardingStep) => void;
  onExit: () => void;
  onSaveProfile: (input: ProfileInput) => Promise<void>;
  onSaveTarget: (input: TargetInput) => Promise<void>;
};

export function OnboardingScreen({
  catalog,
  profile,
  targets,
  step,
  onStepChange,
  onExit,
  onSaveProfile,
  onSaveTarget,
}: OnboardingScreenProps) {
  const [profileDraft, setProfileDraft] = useState<ProfileDraft>(() =>
    profile ? profileToDraft(profile) : emptyProfileDraft(),
  );
  const [targetDraft, setTargetDraft] = useState<TargetDraft>(() =>
    targets.length > 0 ? targetToDraft(targets[0], catalog) : emptyTargetDraft(catalog),
  );
  const [errors, setErrors] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const stepIndex = ONBOARDING_STEPS.indexOf(step);

  const goBack = () => {
    setErrors([]);
    if (stepIndex === 0) onExit();
    else onStepChange(ONBOARDING_STEPS[stepIndex - 1]);
  };

  const goNext = async () => {
    setErrors([]);
    if (step === "welcome") {
      onStepChange("profile");
      return;
    }
    if (step === "profile") {
      const found = validateProfileDraft(profileDraft);
      setErrors(found);
      if (found.length > 0) return;
      setBusy(true);
      try {
        await onSaveProfile(toProfileInput(profileDraft));
        onStepChange("target");
      } catch (error) {
        setErrors([errorMessage(error, "We couldn't save your profile. Please try again.")]);
      } finally {
        setBusy(false);
      }
      return;
    }
    if (step === "target") {
      const found = validateTargetDraft(targetDraft, catalog);
      setErrors(found);
      if (found.length > 0) return;
      setBusy(true);
      try {
        await onSaveTarget(toTargetInput(targetDraft));
        onStepChange("finish");
      } catch (error) {
        setErrors([errorMessage(error, "We couldn't save your target. Please try again.")]);
      } finally {
        setBusy(false);
      }
    }
  };

  return (
    <section className="screen onboarding-screen">
      <ol aria-label="Setup progress" className="onboarding-progress">
        {ONBOARDING_STEPS.map((item, index) => (
          <li
            aria-current={item === step ? "step" : undefined}
            className={item === step ? "active" : undefined}
            key={item}
          >
            <span>{index + 1}</span>
            {STEP_LABELS[item]}
          </li>
        ))}
      </ol>
      <p className="eyebrow">
        Step {stepIndex + 1} of {ONBOARDING_STEPS.length}
      </p>
      {step === "welcome" && (
        <div className="onboarding-welcome">
          <LogoMark width={64} />
          <h1>Welcome to Assemble</h1>
          <p className="tagline">{TAGLINE}</p>
          <p className="promise">{PROMISE}</p>
          <p>{PRIVACY_PROMISE}</p>
        </div>
      )}
      {step === "profile" && (
        <div className="onboarding-step">
          <h1>A little about you</h1>
          <p>This helps us keep your practice plan realistic.</p>
          <ProfileFields
            errors={errors}
            idPrefix="onboarding-profile"
            onChange={setProfileDraft}
            value={profileDraft}
          />
        </div>
      )}
      {step === "target" && (
        <div className="onboarding-step">
          <h1>Your first target</h1>
          <p>Choose a role, your level and up to two sectors. You can change these later.</p>
          <TargetFields
            catalog={catalog}
            errors={errors}
            idPrefix="onboarding-target"
            onChange={setTargetDraft}
            value={targetDraft}
          />
        </div>
      )}
      {step === "finish" && (
        <div className="onboarding-welcome">
          <h1>You&apos;re all set</h1>
          <p>Your first target is ready. Your work stays on this computer.</p>
        </div>
      )}
      <div className="screen-actions onboarding-actions">
        <button onClick={goBack} type="button">
          Back
        </button>
        {step === "finish" ? (
          <button onClick={onExit} type="button">
            Go to Home
          </button>
        ) : (
          <button disabled={busy} onClick={() => void goNext()} type="button">
            Continue
          </button>
        )}
      </div>
    </section>
  );
}

export type TargetManagerProps = {
  catalog: RoleCatalogView;
  targets: TargetView[];
  onAddTarget: (input: TargetInput) => Promise<void>;
  onUpdateTarget: (id: string, input: TargetInput) => Promise<void>;
  onArchiveTarget: (id: string) => Promise<void>;
  onReorderTargets: (ids: string[]) => Promise<void>;
  onSetActiveTarget: (id: string) => Promise<void>;
};

export function TargetManager({
  catalog,
  targets,
  onAddTarget,
  onUpdateTarget,
  onArchiveTarget,
  onReorderTargets,
  onSetActiveTarget,
}: TargetManagerProps) {
  const [draft, setDraft] = useState<TargetDraft>(() => emptyTargetDraft(catalog));
  const [editingId, setEditingId] = useState<string | null>(null);
  const [errors, setErrors] = useState<string[]>([]);
  const [confirmId, setConfirmId] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const visible = [...targets]
    .filter((target) => target.archivedAt === null)
    .sort((left, right) => left.position - right.position);
  const confirmedTarget = visible.find((target) => target.id === confirmId);

  const reset = () => {
    setEditingId(null);
    setDraft(emptyTargetDraft(catalog));
    setErrors([]);
  };

  const save = async () => {
    const found = validateTargetDraft(draft, catalog);
    setErrors(found);
    if (found.length > 0) return;
    setBusy(true);
    try {
      if (editingId === null) await onAddTarget(toTargetInput(draft));
      else await onUpdateTarget(editingId, toTargetInput(draft));
      reset();
    } catch (error) {
      setErrors([errorMessage(error, "We couldn't save this target. Please try again.")]);
    } finally {
      setBusy(false);
    }
  };

  const move = async (index: number, offset: number) => {
    const other = index + offset;
    if (other < 0 || other >= visible.length) return;
    const ids = visible.map((target) => target.id);
    [ids[index], ids[other]] = [ids[other], ids[index]];
    try {
      await onReorderTargets(ids);
    } catch (error) {
      setErrors([errorMessage(error, "We couldn't reorder your targets. Please try again.")]);
    }
  };

  const remove = async () => {
    if (confirmId === null) return;
    setBusy(true);
    try {
      await onArchiveTarget(confirmId);
      if (editingId === confirmId) reset();
    } catch (error) {
      setErrors([errorMessage(error, "We couldn't remove this target. Please try again.")]);
    } finally {
      setConfirmId(null);
      setBusy(false);
    }
  };

  return (
    <div className="target-manager">
      <h3>{editingId === null ? "Add a target" : "Edit target"}</h3>
      <TargetFields
        catalog={catalog}
        errors={errors}
        idPrefix="target-manager"
        onChange={setDraft}
        value={draft}
      />
      <div className="screen-actions">
        <button disabled={busy} onClick={() => void save()} type="button">
          {editingId === null ? "Add target" : "Save target"}
        </button>
        {editingId !== null && (
          <button onClick={reset} type="button">
            Cancel edit
          </button>
        )}
      </div>
      <h3>Your targets</h3>
      {visible.length === 0 ? (
        <EmptyScreen heading="No targets yet" text="Choose a role and a level to get started." />
      ) : (
        <ul className="target-manager-list">
          {visible.map((target, index) => (
            <li className={target.active ? "active" : undefined} key={target.id}>
              <button
                className="target-manager-label"
                disabled={target.active}
                onClick={() => {
                  void onSetActiveTarget(target.id).catch((error) => {
                    setErrors([
                      errorMessage(error, "We couldn't switch targets. Please try again."),
                    ]);
                  });
                }}
                title={target.active ? "Current target" : "Switch to this target"}
                type="button"
              >
                {formatTargetLabel(target, catalog)}
              </button>
              <span className="target-manager-meta">
                Created {target.createdAt ? new Date(target.createdAt).toLocaleDateString() : "—"}
              </span>
              <div className="screen-actions">
                <button disabled={index === 0} onClick={() => void move(index, -1)} type="button">
                  Move up
                </button>
                <button
                  disabled={index === visible.length - 1}
                  onClick={() => void move(index, 1)}
                  type="button"
                >
                  Move down
                </button>
                <button
                  onClick={() => {
                    setEditingId(target.id);
                    setDraft(targetToDraft(target, catalog));
                    setErrors([]);
                  }}
                  type="button"
                >
                  Edit
                </button>
                <button onClick={() => setConfirmId(target.id)} type="button">
                  Remove
                </button>
              </div>
            </li>
          ))}
        </ul>
      )}
      {confirmedTarget && (
        <div aria-label="Remove target" className="confirm-dialog" role="alertdialog">
          <p>Remove {formatTargetLabel(confirmedTarget, catalog)}? Your progress stays here.</p>
          <div className="screen-actions">
            <button disabled={busy} onClick={() => void remove()} type="button">
              Remove target
            </button>
            <button onClick={() => setConfirmId(null)} type="button">
              Keep target
            </button>
          </div>
        </div>
      )}
    </div>
  );
}

export type TargetsScreenProps = TargetManagerProps & {
  onOpenHome: () => void;
};

export function TargetsScreen({ onOpenHome, ...managerProps }: TargetsScreenProps) {
  return (
    <section className="screen targets-screen">
      <p className="eyebrow">Your path</p>
      <h1>Targets</h1>
      <p>
        Choose a role, your level and up to two sectors. Switching targets never loses progress.
      </p>
      <div className="screen-actions">
        <button onClick={onOpenHome} type="button">
          Home
        </button>
      </div>
      <TargetManager {...managerProps} />
    </section>
  );
}

export type ProfileScreenProps = TargetManagerProps & {
  profile: ProfileView | null;
  onSaveProfile: (input: ProfileInput) => Promise<void>;
  onOpenTargets: () => void;
};

export function ProfileScreen({
  profile,
  onSaveProfile,
  onOpenTargets,
  ...managerProps
}: ProfileScreenProps) {
  const [draft, setDraft] = useState<ProfileDraft>(() =>
    profile ? profileToDraft(profile) : emptyProfileDraft(),
  );
  const [errors, setErrors] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [confirmingReset, setConfirmingReset] = useState(false);
  const [resetStatus, setResetStatus] = useState("");
  const [backup, setBackup] = useState("");
  const [restorePayload, setRestorePayload] = useState("");
  const [backupStatus, setBackupStatus] = useState("");
  const [confirmingRestore, setConfirmingRestore] = useState(false);

  const resetAll = async () => {
    setResetStatus("Resetting…");
    try {
      await resetProfile();
      setResetStatus("Cleared. Restarting on a clean slate…");
      window.setTimeout(() => window.location.reload(), 900);
    } catch (error) {
      setResetStatus(errorMessage(error, "We couldn't reset. Please try again."));
      setConfirmingReset(false);
    }
  };

  const doExport = async () => {
    setBackupStatus("Exporting…");
    try {
      const data = await exportBackup();
      setBackup(data);
      await navigator.clipboard.writeText(data);
      setBackupStatus("Backup copied to your clipboard.");
    } catch (error) {
      setBackupStatus(errorMessage(error, "We couldn't export. Please try again."));
    }
  };

  const doRestore = async () => {
    setBackupStatus("Restoring…");
    try {
      await restoreBackup(restorePayload.trim());
      setBackupStatus("Restored. Reloading…");
      window.setTimeout(() => window.location.reload(), 900);
    } catch (error) {
      setBackupStatus(errorMessage(error, "We couldn't restore. Please try again."));
      setConfirmingRestore(false);
    }
  };

  const save = async () => {
    const found = validateProfileDraft(draft);
    setErrors(found);
    if (found.length > 0) return;
    setBusy(true);
    try {
      await onSaveProfile(toProfileInput(draft));
      setErrors([]);
    } catch (error) {
      setErrors([errorMessage(error, "We couldn't save your profile. Please try again.")]);
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="screen profile-screen">
      <p className="eyebrow">Personalization</p>
      <h1>Profile</h1>
      <p>Keep your details current so your practice fits your week.</p>
      <div className="setup-form">
        <ProfileFields errors={errors} idPrefix="profile" onChange={setDraft} value={draft} />
        <div className="screen-actions">
          <button disabled={busy} onClick={() => void save()} type="button">
            Save profile
          </button>
          <button onClick={onOpenTargets} type="button">
            Manage targets
          </button>
        </div>
      </div>
      <h2>Your targets</h2>
      <TargetManager {...managerProps} />
      <div className="backup-section">
        <h2>Backup &amp; restore</h2>
        <p>Save your progress to a file or clipboard, and restore it on another computer.</p>
        <div className="screen-actions">
          <button onClick={() => void doExport()} type="button">
            Export backup
          </button>
        </div>
        {backup ? (
          <label className="backup-field">
            Backup (copied to clipboard)
            <textarea readOnly rows={4} value={backup} />
          </label>
        ) : null}
        <label className="backup-field">
          Restore from backup
          <textarea
            onChange={(event) => setRestorePayload(event.currentTarget.value)}
            placeholder="Paste your backup here"
            rows={4}
            value={restorePayload}
          />
        </label>
        {confirmingRestore ? (
          <div className="screen-actions">
            <button onClick={() => void doRestore()} type="button">
              Yes, restore this backup
            </button>
            <button onClick={() => setConfirmingRestore(false)} type="button">
              Cancel
            </button>
          </div>
        ) : (
          <div className="screen-actions">
            <button
              disabled={!restorePayload.trim()}
              onClick={() => setConfirmingRestore(true)}
              type="button"
            >
              Restore backup
            </button>
          </div>
        )}
        {backupStatus ? (
          <p className="ai-settings-status" role="status">
            {backupStatus}
          </p>
        ) : null}
      </div>
      <div className="about-danger">
        <h2>Reset</h2>
        <p>Delete your profile, targets, progress and downloaded packs to start over.</p>
        {confirmingReset ? (
          <div className="screen-actions">
            <button onClick={() => void resetAll()} type="button">
              Yes, delete everything
            </button>
            <button onClick={() => setConfirmingReset(false)} type="button">
              Cancel
            </button>
          </div>
        ) : (
          <button onClick={() => setConfirmingReset(true)} type="button">
            Reset all data
          </button>
        )}
        {resetStatus ? (
          <p className="ai-settings-status" role="status">
            {resetStatus}
          </p>
        ) : null}
      </div>
    </section>
  );
}
