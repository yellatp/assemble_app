use assemble_core::ai::{
    AiConfig, AiMessage, HintContext, HintResult, HttpAiTransport, RubricAssessment,
    assess_rubric as ai_assess_rubric, parse_provider, preview_hint_messages,
    request_hint as ai_request_hint,
};
use assemble_core::config::{self, AppConfig};
use assemble_core::diagnostics;
use assemble_core::docs::{DocumentIndexStatus, DocumentMap, ReindexSummary, SectionChunk};
use assemble_core::error::Error as CoreError;
use assemble_core::packs::MissionKey;
use assemble_core::packs::catalog::{Catalog, CatalogPack};
use assemble_core::packs::install::{
    DeliveryResult, HttpTransport, RemovalResult, Selection, fetch_signed_catalog,
    import_bundle as core_import_bundle, install_bundled_packs, install_signed,
    remove_pack as core_remove_pack,
};
use assemble_core::packs::load::{
    MissionBundle, PackType, load_all_pack_manifests, load_content_packs, load_starter_pack,
    quarantine_corrupt_packs, read_pack_manifest,
};
use assemble_core::packs::registry::MissionRegistry;
use assemble_core::packs::verify::compare_versions;
use assemble_core::packs::view::{
    EvidenceFileView, MISSION_STEPS, MissionSummary, MissionView, evidence_request_view,
    hints_levels, mission_view, reveal_for_step,
};
use assemble_core::passport;
use assemble_core::profile_targets::{
    ProfileInput, ProfileView, TargetInput, TargetView, normalize_profile, validate_target,
};
use assemble_core::queue::{
    DiagnosticDocument, DiagnosticView, PathSelectionView, SelectionInput, SetupView, build_setup,
    diagnostic_view, limited_coverage_sectors, load_diagnostic, merge_attempts, plan_queue,
    selection_download_size, validate_diagnostic_answer, validate_selection,
};
use assemble_core::roles::{RoleCatalog, RoleCatalogView, load as load_role_catalog};
use assemble_core::scoring::{
    CheckResult, DecidePayload, DefendPayload, InvestigatePayload, MissionScores, ReflectPayload,
    decision_points, judgment_score, mission_scores, thinking_score,
};
use assemble_core::skills::{self, AttemptSkill, SkillMap, SkillProgressView};
use assemble_core::storage::{
    Attempt, AttemptProgress, InstalledPack, PathSelectionRecord, RestoreSummary, Storage,
    create_envelope, encode_backup, restore_backup as core_restore_backup,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Manager};

const APP_CONFIG_RESOURCE: &str = "app.config.yaml";
const STARTER_PACK_RESOURCE: &str = "starter-pack";
const BUNDLED_PACKS_RESOURCE: &str = "bundled-packs";
const DATABASE_FILE: &str = "assemble.sqlite3";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogView {
    pub catalog_version: u64,
    pub packs: Vec<CatalogPackView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogPackView {
    pub id: String,
    pub pack_type: String,
    pub version: String,
    pub min_app_version: String,
    pub dependencies: std::collections::BTreeMap<String, String>,
    pub url: String,
    pub sha256: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledPackView {
    pub pack_id: String,
    pub pack_type: String,
    pub version: String,
    pub sha256: String,
    pub state: String,
    pub installed_at: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeliveryView {
    pub catalog_version: u64,
    pub installed_pack_ids: Vec<String>,
    pub mission_keys: Vec<String>,
    pub deferred_pack_ids: Vec<String>,
    pub activated: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemovalView {
    pub pack_id: String,
    pub dependent_pack_ids: Vec<String>,
    pub progress_retained: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeliveryProofView {
    pub catalog_version: u64,
    pub installed_pack_ids: Vec<String>,
    pub mission_keys: Vec<String>,
    pub root_pack: String,
    pub band: String,
    pub sectors: Vec<String>,
}

#[tauri::command]
pub fn get_app_config(app: AppHandle) -> std::result::Result<AppConfig, String> {
    let path = config_path(&app);
    log::info!("loading app config from {}", path.display());
    config::load(path).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_passport(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<passport::PassportView, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    passport::build(&storage).map_err(to_string)
}

#[tauri::command]
pub fn export_passport_html(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<String, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    passport::render_html_from_storage(&storage).map_err(to_string)
}

#[tauri::command]
pub fn export_backup(state: tauri::State<'_, AppState>) -> std::result::Result<String, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let envelope = create_envelope(&storage).map_err(to_string)?;
    encode_backup(&envelope).map_err(to_string)
}

#[tauri::command]
pub fn restore_backup(
    state: tauri::State<'_, AppState>,
    payload: String,
) -> std::result::Result<RestoreSummary, String> {
    let mut storage = state.storage.lock().map_err(storage_lock_error)?;
    core_restore_backup(&mut storage, &payload).map_err(to_string)
}

#[tauri::command]
pub fn get_profile(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<Option<ProfileView>, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    storage.get_profile().map_err(to_string)
}

#[tauri::command]
pub fn save_profile(
    state: tauri::State<'_, AppState>,
    input: ProfileInput,
) -> std::result::Result<ProfileView, String> {
    let input = normalize_profile(input).map_err(to_string)?;
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    storage.save_profile(&input).map_err(to_string)
}

#[tauri::command]
pub fn get_role_catalog(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<RoleCatalogView, String> {
    Ok(state.roles.view().clone())
}

#[tauri::command]
pub fn get_skill_progress(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<Vec<SkillProgressView>, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let profile_id = storage.ensure_profile("Local Learner").map_err(to_string)?;
    let active_spec = storage
        .list_targets()
        .map_err(to_string)?
        .into_iter()
        .find(|target| target.active && target.archived_at.is_none())
        .map(|target| target.specialization_id);
    let attempts = storage
        .attempts_for_profile(&profile_id)
        .map_err(to_string)?;
    let registry = state.registry.lock().map_err(registry_lock_error)?;
    let mut attempts_by_spec: BTreeMap<String, Vec<AttemptSkill>> = BTreeMap::new();
    for attempt in &attempts {
        let key = MissionKey::from_identity(
            &attempt.mission_id,
            &attempt.mission_version,
            attempt.sector_id.as_deref(),
        );
        let Some(bundle) = registry.get(&key) else {
            continue;
        };
        let passed = storage
            .scores(&attempt.id)
            .map_err(to_string)?
            .map_or(false, |scores| scores.passed);
        attempts_by_spec
            .entry(attempt.specialization_id.clone().unwrap_or_default())
            .or_default()
            .push(AttemptSkill {
                mission_id: attempt.mission_id.clone(),
                mission_title: bundle.mission.title.clone(),
                skills: bundle.mission.skills.clone(),
                hints_used: attempt.hints_used,
                passed,
            });
    }
    drop(registry);
    drop(storage);
    let views = state
        .skill_maps
        .iter()
        .filter(|(spec, _)| {
            active_spec
                .as_deref()
                .map_or(true, |active| active == *spec)
        })
        .map(|(spec, map)| {
            let relevant = attempts_by_spec.get(spec).cloned().unwrap_or_default();
            skills::compute_progress(map, &relevant)
        })
        .collect();
    Ok(views)
}

#[tauri::command]
pub fn list_targets(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<Vec<TargetView>, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    storage.list_targets().map_err(to_string)
}

#[tauri::command]
pub fn reset_profile(state: tauri::State<'_, AppState>) -> std::result::Result<(), String> {
    {
        let storage = state.storage.lock().map_err(storage_lock_error)?;
        storage.wipe_learner_data().map_err(to_string)?;
    }
    let active_dir = state.delivery.app_data_dir.join("packs").join("active");
    if active_dir.is_dir() {
        fs::remove_dir_all(&active_dir).map_err(|error| error.to_string())?;
    }
    if let Ok(mut registry) = state.registry.lock() {
        registry.replace_installed(Vec::new());
    }
    Ok(())
}

#[tauri::command]
pub fn add_target(
    state: tauri::State<'_, AppState>,
    input: TargetInput,
) -> std::result::Result<TargetView, String> {
    validate_target(&input, &state.roles).map_err(to_string)?;
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    storage.add_target(&input).map_err(to_string)
}

#[tauri::command]
pub fn update_target(
    state: tauri::State<'_, AppState>,
    id: String,
    input: TargetInput,
) -> std::result::Result<TargetView, String> {
    validate_target(&input, &state.roles).map_err(to_string)?;
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    storage.update_target(&id, &input).map_err(to_string)
}

#[tauri::command]
pub fn archive_target(
    state: tauri::State<'_, AppState>,
    id: String,
) -> std::result::Result<(), String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    storage.archive_target(&id).map_err(to_string)
}

#[tauri::command]
pub fn reorder_targets(
    state: tauri::State<'_, AppState>,
    ids: Vec<String>,
) -> std::result::Result<Vec<TargetView>, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    storage.reorder_targets(&ids).map_err(to_string)
}

#[tauri::command]
pub fn set_active_target(
    state: tauri::State<'_, AppState>,
    id: String,
) -> std::result::Result<(), String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    storage.set_active_target(&id).map_err(to_string)
}

#[tauri::command]
pub fn export_diagnostics(
    state: tauri::State<'_, AppState>,
    errors: Vec<String>,
) -> std::result::Result<String, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let runtime = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
    diagnostics::export_json(
        &state.delivery.config,
        &storage,
        APP_VERSION,
        &runtime,
        &errors,
    )
    .map_err(to_string)
}

#[tauri::command]
pub fn document_index_status(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<DocumentIndexStatus, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    storage.document_index_status().map_err(to_string)
}

#[tauri::command]
pub fn reindex_documents(
    state: tauri::State<'_, AppState>,
    roots: Vec<String>,
) -> std::result::Result<ReindexSummary, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let roots: Vec<std::path::PathBuf> = roots.into_iter().map(std::path::PathBuf::from).collect();
    storage.reindex_roots(&roots).map_err(to_string)
}

#[tauri::command]
pub fn reindex_installed_documents(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<ReindexSummary, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let active = state.delivery.app_data_dir.join("packs").join("active");
    storage.reindex_roots(&[active]).map_err(to_string)
}

#[tauri::command]
pub fn get_document_map(
    state: tauri::State<'_, AppState>,
    query: String,
    limit: usize,
) -> std::result::Result<DocumentMap, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    storage.get_document_map(&query, limit).map_err(to_string)
}

#[tauri::command]
pub fn get_document_section(
    state: tauri::State<'_, AppState>,
    path: String,
    anchor: String,
) -> std::result::Result<Option<SectionChunk>, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    storage
        .get_document_section(&path, &anchor)
        .map_err(to_string)
}

#[tauri::command]
pub fn get_document_diagram(
    state: tauri::State<'_, AppState>,
    path: String,
) -> std::result::Result<Option<String>, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    storage.diagram_from_sections(&path).map_err(to_string)
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HintInput {
    pub question: String,
    pub mission_id: String,
    pub mission_title: String,
    pub brief: String,
    pub step: String,
    pub learner_work: String,
    #[serde(default)]
    pub tried: String,
    #[serde(default)]
    pub attempt_id: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiConfigInput {
    pub provider: String,
    pub model: String,
    pub base_url: String,
    pub assistant_name: String,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiKeyInput {
    pub provider: String,
    pub api_key: String,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiConfigView {
    pub provider: String,
    pub model: String,
    pub base_url: String,
    pub assistant_name: String,
}

const AI_PROVIDER_KEY: &str = "ai.provider";
const AI_MODEL_KEY: &str = "ai.model";
const AI_BASE_URL_KEY: &str = "ai.base_url";
const AI_ASSISTANT_NAME_KEY: &str = "ai.assistant_name";
const DEFAULT_ASSISTANT_NAME: &str = "Dobby";

fn load_ai_config(storage: &Storage) -> std::result::Result<AiConfig, String> {
    let provider = storage
        .get_app_setting(AI_PROVIDER_KEY)
        .map_err(to_string)?
        .unwrap_or_else(|| "openai".to_string());
    let model = storage
        .get_app_setting(AI_MODEL_KEY)
        .map_err(to_string)?
        .unwrap_or_else(|| "gpt-4o-mini".to_string());
    let base_url = storage
        .get_app_setting(AI_BASE_URL_KEY)
        .map_err(to_string)?
        .filter(|value| !value.trim().is_empty());
    Ok(AiConfig {
        provider: parse_provider(&provider).map_err(to_string)?,
        model,
        base_url,
    })
}

#[tauri::command]
pub fn ask_ai_hint(
    state: tauri::State<'_, AppState>,
    input: HintInput,
) -> std::result::Result<HintResult, String> {
    // Build everything that needs the database under the lock, then drop the lock
    // before the blocking network request so the DB stays free during the call.
    let (config, api_key, map_json, context) = hint_request_parts(&state, &input)?;
    let result = ai_request_hint(
        &config,
        &context,
        &map_json,
        &api_key,
        &HttpAiTransport::default(),
    )
    .map_err(to_string)?;
    if let Some(attempt_id) = input.attempt_id.as_deref() {
        let storage = state.storage.lock().map_err(storage_lock_error)?;
        storage.mark_mentor_use(attempt_id).map_err(to_string)?;
    }
    Ok(result)
}

#[tauri::command]
pub fn preview_ai_hint(
    state: tauri::State<'_, AppState>,
    input: HintInput,
) -> std::result::Result<Vec<AiMessage>, String> {
    let (config, _api_key, map_json, context) = hint_request_parts(&state, &input)?;
    Ok(preview_hint_messages(&config, &context, &map_json))
}

fn hint_request_parts(
    state: &tauri::State<'_, AppState>,
    input: &HintInput,
) -> std::result::Result<(AiConfig, String, String, HintContext), String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let config = load_ai_config(&storage)?;
    let api_key = read_ai_api_key(config.provider)?;
    let document_map = storage
        .get_document_map(&input.question, 5)
        .map_err(to_string)?;
    let map_json = serde_json::to_string(&document_map).map_err(|error| error.to_string())?;
    let (role_guidance, sector_guidance) = active_guidance(state, &storage)?;
    let context = HintContext {
        mission_id: input.mission_id.clone(),
        mission_title: input.mission_title.clone(),
        brief: input.brief.clone(),
        step: input.step.clone(),
        learner_work: input.learner_work.clone(),
        tried: input.tried.clone(),
        question: input.question.clone(),
        role_guidance,
        sector_guidance,
    };
    Ok((config, api_key, map_json, context))
}

fn active_guidance(
    state: &tauri::State<'_, AppState>,
    storage: &Storage,
) -> std::result::Result<(String, String), String> {
    let mut role_guidance = String::new();
    let mut sector_guidance = String::new();
    if let Some(active) = storage
        .list_targets()
        .map_err(to_string)?
        .into_iter()
        .find(|target| target.active)
    {
        if let Some(role) = state.roles.specialization(&active.specialization_id) {
            role_guidance = role.view.guidance.clone();
        }
        let mut sector_bits = Vec::new();
        for sector_id in [active.primary_sector, active.secondary_sector]
            .into_iter()
            .flatten()
        {
            if let Some(sector) = state.roles.sector(&sector_id) {
                sector_bits.push(sector.guidance.clone());
            }
        }
        sector_guidance = sector_bits.join(" ");
    }
    Ok((role_guidance, sector_guidance))
}

#[tauri::command]
pub fn assess_text(
    state: tauri::State<'_, AppState>,
    attempt_id: String,
    step: String,
) -> std::result::Result<Option<RubricAssessment>, String> {
    if step != "defend" && step != "reflect" {
        return Err(format!("step cannot be assessed: {step}"));
    }
    let bundle = bundle_for_attempt(&state, &attempt_id)?;
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let config = load_ai_config(&storage)?;
    let api_key = match read_ai_api_key(config.provider) {
        Ok(key) => key,
        Err(_) => return Ok(None), // no key -> not assessed
    };
    let (text, rubric) = if step == "defend" {
        let payload = parse_required::<DefendPayload>(
            storage
                .submission_payload(&attempt_id, "defend")
                .map_err(to_string)?,
            "defend",
        )?;
        (
            payload.answers.join("\n"),
            bundle.mission.defend.checklist.clone(),
        )
    } else {
        let payload = parse_required::<ReflectPayload>(
            storage
                .submission_payload(&attempt_id, "reflect")
                .map_err(to_string)?,
            "reflect",
        )?;
        (payload.report, bundle.mission.reflect.checklist.clone())
    };
    let assessment = ai_assess_rubric(
        &config,
        &rubric,
        &text,
        &api_key,
        &HttpAiTransport::default(),
    )
    .map_err(to_string)?;
    Ok(Some(assessment))
}

#[tauri::command]
pub fn save_ai_config(
    state: tauri::State<'_, AppState>,
    input: AiConfigInput,
) -> std::result::Result<(), String> {
    parse_provider(&input.provider).map_err(to_string)?;
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    storage
        .set_app_setting(AI_PROVIDER_KEY, input.provider.trim())
        .map_err(to_string)?;
    storage
        .set_app_setting(AI_MODEL_KEY, input.model.trim())
        .map_err(to_string)?;
    storage
        .set_app_setting(AI_BASE_URL_KEY, input.base_url.trim())
        .map_err(to_string)?;
    storage
        .set_app_setting(
            AI_ASSISTANT_NAME_KEY,
            &assistant_name_or_default(&input.assistant_name),
        )
        .map_err(to_string)?;
    Ok(())
}

fn assistant_name_or_default(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        DEFAULT_ASSISTANT_NAME.to_string()
    } else {
        trimmed.to_string()
    }
}

#[tauri::command]
pub fn get_ai_config(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<AiConfigView, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    Ok(AiConfigView {
        provider: storage
            .get_app_setting(AI_PROVIDER_KEY)
            .map_err(to_string)?
            .unwrap_or_else(|| "openai".to_string()),
        model: storage
            .get_app_setting(AI_MODEL_KEY)
            .map_err(to_string)?
            .unwrap_or_else(|| "gpt-4o-mini".to_string()),
        base_url: storage
            .get_app_setting(AI_BASE_URL_KEY)
            .map_err(to_string)?
            .unwrap_or_default(),
        assistant_name: storage
            .get_app_setting(AI_ASSISTANT_NAME_KEY)
            .map_err(to_string)?
            .unwrap_or_else(|| DEFAULT_ASSISTANT_NAME.to_string()),
    })
}

#[tauri::command]
pub fn set_ai_api_key(input: AiKeyInput) -> std::result::Result<(), String> {
    let provider = parse_provider(&input.provider).map_err(to_string)?;
    let service = "dev.assemble.desktop";
    let account = format!("ai/{}", provider.id());
    keyring::Entry::new(service, &account)
        .and_then(|entry| entry.set_password(&input.api_key))
        .map_err(|error| format!("could not store AI API key: {error}"))
}

fn read_ai_api_key(provider: assemble_core::ai::AiProvider) -> std::result::Result<String, String> {
    let service = "dev.assemble.desktop";
    let account = format!("ai/{}", provider.id());
    keyring::Entry::new(service, &account)
        .and_then(|entry| entry.get_password())
        .map_err(|error| {
            format!(
                "AI API key for {} is not in the OS keychain: {error}",
                provider.id()
            )
        })
}

pub struct DeliveryState {
    pub config: AppConfig,
    pub app_data_dir: PathBuf,
}

pub struct AppState {
    pub registry: Mutex<MissionRegistry>,
    pub starter_key: MissionKey,
    pub storage: Mutex<Storage>,
    pub delivery: DeliveryState,
    pub roles: RoleCatalog,
    pub skill_maps: std::collections::BTreeMap<String, SkillMap>,
    pub startup_recovery: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StepResult {
    pub step: String,
    pub scored: bool,
    pub reveal: Value,
    pub progress: AttemptProgress,
    pub scores: Option<MissionScores>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StarterProof {
    pub mission_id: String,
    pub mission_version: String,
    pub pack_version: String,
    pub checks: Vec<String>,
    pub scores: MissionScores,
}

pub fn init_state(app: &AppHandle) -> std::result::Result<AppState, String> {
    let resource = app
        .path()
        .resolve(STARTER_PACK_RESOURCE, BaseDirectory::Resource)
        .ok()
        .filter(|path| path.is_dir())
        .unwrap_or_else(fallback_starter_pack_path);
    log::info!("loading starter pack from {}", resource.display());
    let roles = load_role_catalog(resource.join("roles")).map_err(|error| error.to_string())?;
    let skill_maps =
        skills::load_skill_maps(&resource.join("roles")).map_err(|error| error.to_string())?;
    let bundle = load_starter_pack(&resource).map_err(|error| error.to_string())?;
    let mut registry = MissionRegistry::default();
    let starter_key = registry.insert_bundled(bundle);
    let config_path = config_path(app);
    log::info!("loading app config from {}", config_path.display());
    let config = config::load(config_path).map_err(|error| error.to_string())?;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?;
    let storage = Storage::open(data_dir.join(DATABASE_FILE)).map_err(|error| error.to_string())?;
    let active_dir = data_dir.join("packs").join("active");
    let mut startup_recovery = Vec::new();
    if active_dir.is_dir() {
        startup_recovery = quarantine_corrupt_packs(&active_dir);
        if !startup_recovery.is_empty() {
            log::warn!("quarantined corrupt packs: {startup_recovery:?}");
        }
        let bundles = load_content_packs(&active_dir).unwrap_or_default();
        registry.replace_installed(bundles);
    }
    Ok(AppState {
        registry: Mutex::new(registry),
        starter_key,
        storage: Mutex::new(storage),
        delivery: DeliveryState {
            config,
            app_data_dir: data_dir,
        },
        roles,
        skill_maps,
        startup_recovery,
    })
}

#[tauri::command]
pub fn get_startup_recovery(state: tauri::State<'_, AppState>) -> Vec<String> {
    state.startup_recovery.clone()
}

#[tauri::command]
pub fn fetch_catalog(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<CatalogView, String> {
    validate_remote_config(&state.delivery.config)?;
    let signed = fetch_signed_catalog(
        &HttpTransport,
        &state.delivery.config.catalog_url,
        &state.delivery.config.catalog_public_key,
    )
    .map_err(to_string)?;
    Ok(CatalogView::from(signed.catalog))
}

#[tauri::command]
pub fn get_setup_options(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<SetupView, String> {
    validate_remote_config(&state.delivery.config)?;
    let signed = fetch_signed_catalog(
        &HttpTransport,
        &state.delivery.config.catalog_url,
        &state.delivery.config.catalog_public_key,
    )
    .map_err(to_string)?;
    let mut view = build_setup(&signed.catalog, state.delivery.config.max_sectors);
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let profile_id = storage.ensure_profile("Local Learner").map_err(to_string)?;
    if let Some(record) = storage.path_selection(&profile_id).map_err(to_string)? {
        let selection =
            selection_from_record(&signed.catalog, &record, state.delivery.config.max_sectors)?;
        view.limited_coverage =
            limited_coverage_sectors(&signed.catalog, &selection.specialization_id);
        view.download_size_bytes =
            selection_download_size(&signed.catalog, &selection).map_err(to_string)?;
        view.selection = Some(selection);
    }
    Ok(view)
}

#[tauri::command]
pub fn set_path_selection(
    state: tauri::State<'_, AppState>,
    input: SelectionInput,
) -> std::result::Result<SetupView, String> {
    validate_remote_config(&state.delivery.config)?;
    let signed = fetch_signed_catalog(
        &HttpTransport,
        &state.delivery.config.catalog_url,
        &state.delivery.config.catalog_public_key,
    )
    .map_err(to_string)?;
    let selection = validate_selection(&signed.catalog, input, state.delivery.config.max_sectors)
        .map_err(to_string)?;
    let role = state
        .roles
        .specialization(&selection.specialization_id)
        .ok_or_else(|| format!("unknown role: {}", selection.specialization_id))?;
    let family_id = role.view.family_id.clone();
    let domain_id = state
        .roles
        .domain_for(&selection.specialization_id)
        .unwrap_or(&family_id)
        .to_string();
    let root_pack = selection.specialization_id.clone();
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let profile_id = storage.ensure_profile("Local Learner").map_err(to_string)?;
    let record = PathSelectionRecord {
        profile_id: profile_id.clone(),
        family_id,
        domain_id,
        specialization_id: selection.specialization_id.clone(),
        experience_band: selection.experience_band.clone(),
        primary_sector: selection.primary_sector.clone(),
        secondary_sector: selection.secondary_sector.clone(),
        root_pack,
        active: true,
    };
    storage.set_path_selection(&record).map_err(to_string)?;
    let mut view = build_setup(&signed.catalog, state.delivery.config.max_sectors);
    view.limited_coverage = limited_coverage_sectors(&signed.catalog, &selection.specialization_id);
    view.download_size_bytes =
        selection_download_size(&signed.catalog, &selection).map_err(to_string)?;
    view.selection = Some(selection);
    Ok(view)
}

#[tauri::command]
pub fn install_selected_path(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<DeliveryView, String> {
    let config = &state.delivery.config;
    validate_remote_config(config)?;
    let signed = fetch_signed_catalog(
        &HttpTransport,
        &config.catalog_url,
        &config.catalog_public_key,
    )
    .map_err(to_string)?;
    let selection = {
        let storage = state.storage.lock().map_err(storage_lock_error)?;
        let profile_id = storage.ensure_profile("Local Learner").map_err(to_string)?;
        let record = storage
            .path_selection(&profile_id)
            .map_err(to_string)?
            .ok_or_else(|| "no path selection is active".to_string())?;
        selection_from_record(&signed.catalog, &record, config.max_sectors)?
    };
    let pack_ids = selection.pack_ids.clone();
    let sectors = [
        selection.primary_sector.clone(),
        selection.secondary_sector.clone(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    let result = {
        let storage = state.storage.lock().map_err(storage_lock_error)?;
        install_signed(
            &storage,
            &state.delivery.app_data_dir,
            &signed,
            &config.catalog_public_key,
            &HttpTransport,
            Selection {
                pack_ids: &pack_ids,
                sectors: &sectors,
            },
            APP_VERSION,
        )
        .map_err(to_string)?
    };
    reload_installed_registry(&state)?;
    Ok(DeliveryView::from(result))
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetInstallInput {
    pub specialization_id: String,
    pub primary_sector: Option<String>,
    pub secondary_sector: Option<String>,
}

#[tauri::command]
pub fn install_target(
    state: tauri::State<'_, AppState>,
    input: TargetInstallInput,
) -> std::result::Result<DeliveryView, String> {
    let config = &state.delivery.config;
    validate_remote_config(config)?;
    let signed = fetch_signed_catalog(
        &HttpTransport,
        &config.catalog_url,
        &config.catalog_public_key,
    )
    .map_err(to_string)?;
    let mut pack_ids = vec![input.specialization_id.clone()];
    let sectors = [input.primary_sector, input.secondary_sector]
        .into_iter()
        .flatten()
        .filter(|id| signed.catalog.find(id).is_some())
        .collect::<Vec<_>>();
    if sectors.is_empty() {
        if let Some(neutral) = signed.catalog.packs.iter().find(|pack| pack.neutral) {
            pack_ids.push(neutral.id.clone());
        }
    }
    let result = {
        let storage = state.storage.lock().map_err(storage_lock_error)?;
        install_signed(
            &storage,
            &state.delivery.app_data_dir,
            &signed,
            &config.catalog_public_key,
            &HttpTransport,
            Selection {
                pack_ids: &pack_ids,
                sectors: &sectors,
            },
            APP_VERSION,
        )
        .map_err(to_string)?
    };
    reload_installed_registry(&state)?;
    Ok(DeliveryView::from(result))
}

#[tauri::command]
pub fn install_bundled(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
) -> std::result::Result<DeliveryView, String> {
    let resource = app
        .path()
        .resolve(BUNDLED_PACKS_RESOURCE, BaseDirectory::Resource)
        .ok()
        .filter(|path| path.is_dir())
        .unwrap_or_else(fallback_bundled_packs_path);
    log::info!("installing bundled packs from {}", resource.display());
    let mut pack_ids = state
        .roles
        .view()
        .specializations
        .iter()
        .filter(|role| role.available)
        .map(|role| role.id.clone())
        .collect::<Vec<_>>();
    pack_ids.push("general".to_string());
    let installed = {
        let storage = state.storage.lock().map_err(storage_lock_error)?;
        install_bundled_packs(&storage, &state.delivery.app_data_dir, &resource, &pack_ids)
            .map_err(to_string)?
    };
    reload_installed_registry(&state)?;
    Ok(DeliveryView {
        catalog_version: 1,
        installed_pack_ids: installed,
        mission_keys: Vec::new(),
        deferred_pack_ids: Vec::new(),
        activated: true,
    })
}

#[tauri::command]
pub fn get_diagnostic(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<DiagnosticView, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let profile_id = storage.ensure_profile("Local Learner").map_err(to_string)?;
    let selection = storage
        .path_selection(&profile_id)
        .map_err(to_string)?
        .ok_or_else(|| "no path selection is active".to_string())?;
    let document = diagnostic_document(&state, &selection)?;
    let answers = storage
        .diagnostic_answers(&profile_id, &selection.specialization_id)
        .map_err(to_string)?;
    Ok(diagnostic_view(
        &document,
        &selection.specialization_id,
        &answers,
    ))
}

#[tauri::command]
pub fn answer_diagnostic(
    state: tauri::State<'_, AppState>,
    question_id: String,
    option_id: String,
) -> std::result::Result<DiagnosticView, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let profile_id = storage.ensure_profile("Local Learner").map_err(to_string)?;
    let selection = storage
        .path_selection(&profile_id)
        .map_err(to_string)?
        .ok_or_else(|| "no path selection is active".to_string())?;
    let document = diagnostic_document(&state, &selection)?;
    let competency =
        validate_diagnostic_answer(&document, &question_id, &option_id).map_err(to_string)?;
    storage
        .save_diagnostic_answer(
            &profile_id,
            &selection.specialization_id,
            &question_id,
            &competency,
            &option_id,
        )
        .map_err(to_string)?;
    let answers = storage
        .diagnostic_answers(&profile_id, &selection.specialization_id)
        .map_err(to_string)?;
    Ok(diagnostic_view(
        &document,
        &selection.specialization_id,
        &answers,
    ))
}

#[tauri::command]
pub fn get_mission_queue(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<Vec<MissionSummary>, String> {
    let catalog = local_catalog(&state)?;
    let queue = {
        let storage = state.storage.lock().map_err(storage_lock_error)?;
        let profile_id = storage.ensure_profile("Local Learner").map_err(to_string)?;
        let record = storage
            .path_selection(&profile_id)
            .map_err(to_string)?
            .ok_or_else(|| "no path selection is active".to_string())?;
        let attempts = storage
            .attempts_for_profile(&profile_id)
            .map_err(to_string)?;
        let selection =
            selection_from_record(&catalog, &record, state.delivery.config.max_sectors)?;
        let attempt_keys = attempts
            .into_iter()
            .map(|attempt| {
                (
                    MissionKey::from_identity(
                        &attempt.mission_id,
                        &attempt.mission_version,
                        attempt.sector_id.as_deref(),
                    ),
                    attempt.id,
                )
            })
            .collect::<BTreeMap<_, _>>();
        let registry = state.registry.lock().map_err(registry_lock_error)?;
        let mut queue = plan_queue(&catalog, registry.entries(), &selection);
        merge_attempts(&mut queue, &attempt_keys);
        queue
    };
    Ok(queue)
}

#[tauri::command]
pub fn install_path(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<DeliveryView, String> {
    let result = install_configured(&state)?;
    Ok(DeliveryView::from(result))
}

#[tauri::command]
pub fn update_pack(
    state: tauri::State<'_, AppState>,
    pack_id: String,
) -> std::result::Result<DeliveryView, String> {
    let config = &state.delivery.config;
    validate_remote_config(config)?;
    let signed = fetch_signed_catalog(
        &HttpTransport,
        &config.catalog_url,
        &config.catalog_public_key,
    )
    .map_err(to_string)?;
    let result = {
        let storage = state.storage.lock().map_err(storage_lock_error)?;
        let installed = storage
            .installed_pack(&pack_id)
            .map_err(to_string)?
            .ok_or_else(|| {
                CoreError::Pack(format!("pack is not installed: {pack_id}")).to_string()
            })?;
        let candidate = signed.catalog.find(&pack_id).ok_or_else(|| {
            CoreError::Pack(format!("pack is not in catalog: {pack_id}")).to_string()
        })?;
        if compare_versions(&candidate.version, &installed.version)
            .map_err(to_string)?
            .is_le()
        {
            return Err(
                CoreError::Pack(format!("catalog has no newer version of {pack_id}")).to_string(),
            );
        }
        let pack_ids = vec![pack_id];
        let sectors = Vec::new();
        install_signed(
            &storage,
            &state.delivery.app_data_dir,
            &signed,
            &config.catalog_public_key,
            &HttpTransport,
            Selection {
                pack_ids: &pack_ids,
                sectors: &sectors,
            },
            APP_VERSION,
        )
        .map_err(to_string)?
    };
    reload_installed_registry(&state)?;
    Ok(DeliveryView::from(result))
}

#[tauri::command]
pub fn remove_pack(
    state: tauri::State<'_, AppState>,
    pack_id: String,
    confirmed: bool,
) -> std::result::Result<RemovalView, String> {
    let result = {
        let storage = state.storage.lock().map_err(storage_lock_error)?;
        core_remove_pack(&storage, &state.delivery.app_data_dir, &pack_id, confirmed)
            .map_err(to_string)?
    };
    reload_installed_registry(&state)?;
    Ok(RemovalView::from(result))
}

#[tauri::command]
pub fn import_bundle(
    state: tauri::State<'_, AppState>,
    path: String,
) -> std::result::Result<DeliveryView, String> {
    validate_public_key(&state.delivery.config)?;
    let bundle_dir = resolve_local_path(&path);
    let result = {
        let storage = state.storage.lock().map_err(storage_lock_error)?;
        core_import_bundle(
            &storage,
            &state.delivery.app_data_dir,
            &bundle_dir,
            &state.delivery.config.catalog_public_key,
            fixed_selection(&state.delivery.config),
            APP_VERSION,
        )
        .map_err(to_string)?
    };
    reload_installed_registry(&state)?;
    Ok(DeliveryView::from(result))
}

#[tauri::command]
pub fn list_packs(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<Vec<InstalledPackView>, String> {
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let packs = storage.list_installed_packs().map_err(to_string)?;
    Ok(packs.iter().map(InstalledPackView::from).collect())
}

#[tauri::command]
pub fn run_delivery_proof(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<DeliveryProofView, String> {
    let result = install_configured(&state)?;
    Ok(DeliveryProofView {
        catalog_version: result.catalog_version,
        installed_pack_ids: result.installed_pack_ids.clone(),
        mission_keys: result.mission_keys.clone(),
        root_pack: state.delivery.config.fixed_install.root_pack.clone(),
        band: state.delivery.config.fixed_install.band.clone(),
        sectors: state.delivery.config.fixed_install.sectors.clone(),
    })
}

#[tauri::command]
pub fn list_missions(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<Vec<MissionSummary>, String> {
    let registry = state.registry.lock().map_err(registry_lock_error)?;
    Ok(registry.summaries())
}

#[tauri::command]
pub fn get_mission(
    state: tauri::State<'_, AppState>,
    mission_key: String,
) -> std::result::Result<MissionView, String> {
    let key = MissionKey::parse(&mission_key).map_err(to_string)?;
    let registry = state.registry.lock().map_err(registry_lock_error)?;
    let bundle = registry
        .get(&key)
        .ok_or_else(|| format!("mission is not loaded: {mission_key}"))?;
    Ok(mission_view(&bundle))
}

#[tauri::command]
pub fn load_local_packs(
    state: tauri::State<'_, AppState>,
    path: String,
) -> std::result::Result<Vec<MissionSummary>, String> {
    if !cfg!(debug_assertions) {
        return Err("developer-local packs are only available in debug builds".to_string());
    }
    let root = resolve_local_path(&path);
    log::info!("loading developer-local packs from {}", root.display());
    let bundles = load_content_packs(&root).map_err(to_string)?;
    let count = bundles.len();
    let mut registry = state.registry.lock().map_err(registry_lock_error)?;
    registry.replace_local(bundles);
    log::info!("loaded {count} developer-local mission version(s)");
    Ok(registry.summaries())
}

#[tauri::command]
pub fn get_starter_mission(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<Value, String> {
    let registry = state.registry.lock().map_err(registry_lock_error)?;
    let bundle = registry
        .get_bundled(&state.starter_key)
        .ok_or_else(|| "bundled starter mission is not loaded".to_string())?;
    serde_json::to_value(mission_view(&bundle)).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn run_starter_proof(
    state: tauri::State<'_, AppState>,
) -> std::result::Result<StarterProof, String> {
    let registry = state.registry.lock().map_err(registry_lock_error)?;
    let bundle = registry
        .get_bundled(&state.starter_key)
        .ok_or_else(|| "bundled starter mission is not loaded".to_string())?;
    proof_for_bundle(&bundle)
}

#[tauri::command]
pub fn start_attempt(
    state: tauri::State<'_, AppState>,
    mission_key: String,
) -> std::result::Result<Attempt, String> {
    let key = MissionKey::parse(&mission_key).map_err(to_string)?;
    let bundle = bundle_for_key(&state, &key)?;
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let profile_id = storage.ensure_profile("Local Learner").map_err(to_string)?;
    storage
        .start_attempt_for_mission(
            &profile_id,
            &bundle.mission,
            &bundle.pack.version,
            bundle.sector_id.as_deref(),
        )
        .map_err(to_string)
}

#[tauri::command]
pub fn resume_attempt(
    state: tauri::State<'_, AppState>,
    mission_key: String,
) -> std::result::Result<Option<AttemptProgress>, String> {
    let key = MissionKey::parse(&mission_key).map_err(to_string)?;
    let bundle = bundle_for_key(&state, &key)?;
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let profile_id = storage.ensure_profile("Local Learner").map_err(to_string)?;
    let Some(attempt) = storage
        .resume_attempt_for(
            &profile_id,
            &bundle.mission.id,
            &bundle.mission.version,
            &bundle.pack.version,
            bundle.sector_id.as_deref(),
        )
        .map_err(to_string)?
    else {
        return Ok(None);
    };
    let mut progress = storage.progress(&attempt.id).map_err(to_string)?;
    add_reveals(&bundle, &mut progress);
    Ok(Some(progress))
}

#[tauri::command]
pub fn get_attempt_progress(
    state: tauri::State<'_, AppState>,
    attempt_id: String,
) -> std::result::Result<AttemptProgress, String> {
    let bundle = bundle_for_attempt(&state, &attempt_id)?;
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let mut progress = storage.progress(&attempt_id).map_err(to_string)?;
    add_reveals(&bundle, &mut progress);
    Ok(progress)
}

#[tauri::command]
pub fn request_evidence(
    state: tauri::State<'_, AppState>,
    attempt_id: String,
    evidence_id: String,
) -> std::result::Result<EvidenceFileView, String> {
    let bundle = bundle_for_attempt(&state, &attempt_id)?;
    let evidence = evidence_request_view(&bundle, &evidence_id)
        .ok_or_else(|| format!("unknown evidence request: {evidence_id}"))?;
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    storage
        .record_evidence_request(&attempt_id, &evidence_id)
        .map_err(to_string)?;
    Ok(evidence)
}

#[tauri::command]
pub fn request_hint(
    state: tauri::State<'_, AppState>,
    attempt_id: String,
) -> std::result::Result<String, String> {
    let bundle = bundle_for_attempt(&state, &attempt_id)?;
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let attempt = storage.attempt(&attempt_id).map_err(to_string)?;
    let index = usize::try_from(attempt.hints_used).unwrap_or(0);
    let hint = hints_levels(&bundle)
        .get(index)
        .cloned()
        .ok_or_else(|| "No more hints are available for this mission.".to_string())?;
    storage.mark_hint(&attempt_id).map_err(to_string)?;
    Ok(hint)
}

#[tauri::command]
pub fn save_draft(
    state: tauri::State<'_, AppState>,
    attempt_id: String,
    step: String,
    payload: Value,
) -> std::result::Result<(), String> {
    if !MISSION_STEPS.contains(&step.as_str()) {
        return Err(format!("unknown step: {step}"));
    }
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    storage
        .save_draft(&attempt_id, &step, &payload)
        .map_err(to_string)
}

#[tauri::command]
pub fn record_check_results(
    state: tauri::State<'_, AppState>,
    attempt_id: String,
    checks: Vec<CheckResult>,
) -> std::result::Result<(), String> {
    let bundle = bundle_for_attempt(&state, &attempt_id)?;
    let known: std::collections::BTreeSet<&str> = bundle
        .mission
        .build
        .tests
        .iter()
        .map(|test| test.id.as_str())
        .collect();
    if checks
        .iter()
        .any(|check| !known.contains(check.test_id.as_str()))
    {
        return Err("unknown check result id".to_string());
    }
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    storage
        .record_checks(&attempt_id, &checks)
        .map_err(to_string)
}

#[tauri::command]
pub fn submit_step(
    state: tauri::State<'_, AppState>,
    attempt_id: String,
    step: String,
    payload: Value,
) -> std::result::Result<StepResult, String> {
    if !MISSION_STEPS.contains(&step.as_str()) || step == "brief" {
        return Err(format!("step cannot be submitted: {step}"));
    }
    validate_step_payload(&step, &payload)?;
    let bundle = bundle_for_attempt(&state, &attempt_id)?;
    let storage = state.storage.lock().map_err(storage_lock_error)?;
    let wants_score = matches!(
        step.as_str(),
        "investigate" | "decide" | "defend" | "reflect"
    );
    let scored = storage
        .record_submission(&attempt_id, &step, &payload, wants_score)
        .map_err(to_string)?;
    let scores = finalize_scores(&bundle, &storage, &attempt_id, &step)?;
    let mut progress = storage.progress(&attempt_id).map_err(to_string)?;
    add_reveals(&bundle, &mut progress);
    Ok(StepResult {
        step: step.clone(),
        scored,
        reveal: reveal_for_step(&bundle, &step),
        progress,
        scores,
    })
}

fn proof_for_bundle(bundle: &MissionBundle) -> std::result::Result<StarterProof, String> {
    let mission = &bundle.mission;
    let investigate = InvestigatePayload {
        citations: mission
            .investigate
            .accepted_citations
            .iter()
            .take(mission.investigate.required_citations)
            .cloned()
            .collect(),
        root_cause: mission
            .investigate
            .root_causes
            .iter()
            .find(|cause| cause.correct)
            .map(|cause| cause.id.clone())
            .ok_or_else(|| "mission has no correct root cause".to_string())?,
    };
    let best_option = mission
        .decide
        .options
        .iter()
        .max_by_key(|option| option.points)
        .ok_or_else(|| "mission has no decision options".to_string())?;
    let decide = DecidePayload {
        option_id: best_option.id.clone(),
        reason: "The proof uses the highest-scoring option with a written trade-off".to_string(),
    };
    let defend = DefendPayload {
        answers: mission.defend.questions.clone(),
        checklist: vec![true; mission.defend.checklist.len()],
    };
    let reflect = ReflectPayload {
        report: mission.reflect.report_prompt.clone(),
        checklist: vec![true; mission.reflect.checklist.len()],
    };
    let checks = mission
        .build
        .tests
        .iter()
        .map(|test| CheckResult {
            test_id: test.id.clone(),
            passed: true,
            output: "reference checks passed".to_string(),
        })
        .collect::<Vec<_>>();
    let scores = mission_scores(mission, &investigate, &decide, &defend, &reflect, &checks);
    Ok(StarterProof {
        mission_id: mission.id.clone(),
        mission_version: mission.version.clone(),
        pack_version: bundle.pack.version.clone(),
        checks: mission
            .build
            .tests
            .iter()
            .map(|test| test.id.clone())
            .collect(),
        scores,
    })
}

fn bundle_for_key(
    state: &tauri::State<'_, AppState>,
    key: &MissionKey,
) -> std::result::Result<Arc<MissionBundle>, String> {
    let registry = state.registry.lock().map_err(registry_lock_error)?;
    registry
        .get(key)
        .ok_or_else(|| format!("mission is not loaded: {key}"))
}

fn bundle_for_attempt(
    state: &tauri::State<'_, AppState>,
    attempt_id: &str,
) -> std::result::Result<Arc<MissionBundle>, String> {
    let key = {
        let storage = state.storage.lock().map_err(storage_lock_error)?;
        let attempt = storage.attempt(attempt_id).map_err(to_string)?;
        MissionKey::from_identity(
            &attempt.mission_id,
            &attempt.mission_version,
            attempt.sector_id.as_deref(),
        )
    };
    bundle_for_key(state, &key)
}

fn validate_step_payload(step: &str, payload: &Value) -> std::result::Result<(), String> {
    match step {
        "investigate" => {
            parse::<InvestigatePayload>(payload.clone())?;
        }
        "decide" => {
            parse::<DecidePayload>(payload.clone())?;
        }
        "defend" => {
            parse::<DefendPayload>(payload.clone())?;
        }
        "reflect" => {
            parse::<ReflectPayload>(payload.clone())?;
        }
        "build" | "verify" => {}
        _ => return Err(format!("unknown step: {step}")),
    }
    Ok(())
}

fn finalize_scores(
    bundle: &MissionBundle,
    storage: &Storage,
    attempt_id: &str,
    step: &str,
) -> std::result::Result<Option<MissionScores>, String> {
    let finalizing = step == "reflect"
        || (step == "defend"
            && storage
                .submission_payload(attempt_id, "reflect")
                .map_err(to_string)?
                .is_some());
    if !finalizing {
        return Ok(None);
    }
    let mission = &bundle.mission;
    let investigate = parse_required::<InvestigatePayload>(
        storage
            .submission_payload(attempt_id, "investigate")
            .map_err(to_string)?,
        "investigate",
    )?;
    let decide = parse_required::<DecidePayload>(
        storage
            .submission_payload(attempt_id, "decide")
            .map_err(to_string)?,
        "decide",
    )?;
    let defend = parse_required::<DefendPayload>(
        storage
            .submission_payload(attempt_id, "defend")
            .map_err(to_string)?,
        "defend",
    )?;
    let reflect = parse_required::<ReflectPayload>(
        storage
            .submission_payload(attempt_id, "reflect")
            .map_err(to_string)?,
        "reflect",
    )?;
    let checks = storage.checks(attempt_id).map_err(to_string)?;
    let partial = MissionScores {
        thinking: thinking_score(mission, &investigate),
        judgment: judgment_score(
            mission,
            decision_points(mission, &decide),
            &defend.checklist,
            &reflect.checklist,
        ),
        practical: 0.0,
        critical_passed: false,
        passed: false,
    };
    let scores = mission_scores(mission, &investigate, &decide, &defend, &reflect, &checks);
    if partial.thinking != scores.thinking || partial.judgment != scores.judgment {
        return Err("score computation is inconsistent".to_string());
    }
    storage
        .save_scores_for_submission(attempt_id, step, &scores)
        .map_err(to_string)?;
    Ok(Some(scores))
}

fn add_reveals(bundle: &MissionBundle, progress: &mut AttemptProgress) {
    for step in ["investigate", "decide", "defend"] {
        if progress
            .submissions
            .get(step)
            .is_some_and(|submission| submission.is_scored)
        {
            progress
                .reveals
                .insert(step.to_string(), reveal_for_step(bundle, step));
        }
    }
    if !progress.reveals.contains_key("defend") {
        progress
            .reveals
            .insert("defend".to_string(), json!({"reference_answer": null}));
    }
}

fn parse<T: DeserializeOwned>(value: Value) -> std::result::Result<T, String> {
    serde_json::from_value(value).map_err(|error| error.to_string())
}

fn parse_required<T: DeserializeOwned>(
    value: Option<Value>,
    step: &str,
) -> std::result::Result<T, String> {
    let value = value.ok_or_else(|| format!("missing scored submission for {step}"))?;
    parse(value)
}

impl From<Catalog> for CatalogView {
    fn from(catalog: Catalog) -> Self {
        Self {
            catalog_version: catalog.catalog_version,
            packs: catalog.packs.iter().map(CatalogPackView::from).collect(),
        }
    }
}

impl From<&CatalogPack> for CatalogPackView {
    fn from(pack: &CatalogPack) -> Self {
        Self {
            id: pack.id.clone(),
            pack_type: format!("{:?}", pack.r#type).to_lowercase(),
            version: pack.version.clone(),
            min_app_version: pack.min_app_version.clone(),
            dependencies: pack.dependencies.clone(),
            url: pack.url.clone(),
            sha256: pack.sha256.clone(),
            size_bytes: pack.size_bytes,
        }
    }
}

impl From<&InstalledPack> for InstalledPackView {
    fn from(pack: &InstalledPack) -> Self {
        Self {
            pack_id: pack.pack_id.clone(),
            pack_type: pack.pack_type.clone(),
            version: pack.version.clone(),
            sha256: pack.sha256.clone(),
            state: pack.state.clone(),
            installed_at: pack.installed_at,
        }
    }
}

impl From<DeliveryResult> for DeliveryView {
    fn from(result: DeliveryResult) -> Self {
        Self {
            catalog_version: result.catalog_version,
            installed_pack_ids: result.installed_pack_ids,
            mission_keys: result.mission_keys,
            deferred_pack_ids: result.deferred_pack_ids,
            activated: result.activated,
        }
    }
}

impl From<RemovalResult> for RemovalView {
    fn from(result: RemovalResult) -> Self {
        Self {
            pack_id: result.pack_id,
            dependent_pack_ids: result.dependent_pack_ids,
            progress_retained: result.progress_retained,
        }
    }
}

fn selection_from_record(
    catalog: &Catalog,
    record: &PathSelectionRecord,
    max_sectors: u8,
) -> std::result::Result<PathSelectionView, String> {
    let input = SelectionInput {
        family_id: record.family_id.clone(),
        domain_id: record.domain_id.clone(),
        specialization_id: record.specialization_id.clone(),
        experience_band: record.experience_band.clone(),
        primary_sector: record.primary_sector.clone(),
        secondary_sector: record.secondary_sector.clone(),
    };
    if let Ok(selection) = validate_selection(catalog, input, max_sectors) {
        return Ok(selection);
    }
    let mut ids = BTreeSet::new();
    ids.insert(record.root_pack.clone());
    for sector in [&record.primary_sector, &record.secondary_sector]
        .into_iter()
        .flatten()
    {
        ids.insert(sector.clone());
    }
    if record.primary_sector.is_none() {
        if let Some(neutral) = catalog
            .packs
            .iter()
            .find(|pack| pack.neutral)
            .map(|pack| pack.id.clone())
        {
            ids.insert(neutral);
        }
    }
    if let (Some(primary), Some(secondary)) = (&record.primary_sector, &record.secondary_sector) {
        for pack in &catalog.packs {
            if pack.r#type == PackType::Bridge
                && [primary, secondary]
                    .iter()
                    .all(|sector| pack.dependencies.contains_key(sector.as_str()))
            {
                ids.insert(pack.id.clone());
            }
        }
    }
    Ok(PathSelectionView {
        family_id: record.family_id.clone(),
        domain_id: record.domain_id.clone(),
        specialization_id: record.specialization_id.clone(),
        experience_band: record.experience_band.clone(),
        primary_sector: record.primary_sector.clone(),
        secondary_sector: record.secondary_sector.clone(),
        pack_ids: ids.into_iter().collect(),
    })
}

fn local_catalog(state: &tauri::State<'_, AppState>) -> std::result::Result<Catalog, String> {
    let active_dir = state.delivery.app_data_dir.join("packs").join("active");
    let manifests = load_all_pack_manifests(&active_dir).map_err(to_string)?;
    let packs = manifests
        .into_iter()
        .map(|manifest| CatalogPack {
            id: manifest.id,
            r#type: manifest.r#type,
            version: manifest.version,
            min_app_version: manifest.min_app_version,
            dependencies: manifest.dependencies,
            display_name: manifest.display_name,
            neutral: manifest.neutral,
            provides: manifest.provides,
            url: String::new(),
            sha256: String::new(),
            size_bytes: 0,
        })
        .collect();
    Ok(Catalog {
        catalog_version: 0,
        packs,
        path_families: Vec::new(),
    })
}

fn diagnostic_document(
    state: &tauri::State<'_, AppState>,
    selection: &PathSelectionRecord,
) -> std::result::Result<DiagnosticDocument, String> {
    let active_dir = state.delivery.app_data_dir.join("packs").join("active");
    let pack_dir = find_pack_dir(&active_dir, &selection.root_pack)?;
    let manifest = read_pack_manifest(&pack_dir.join("pack.yaml")).map_err(to_string)?;
    let file = manifest
        .diagnostic
        .ok_or_else(|| format!("pack {} has no diagnostic", selection.root_pack))?;
    load_diagnostic(pack_dir.join(file)).map_err(to_string)
}

fn find_pack_dir(active_dir: &PathBuf, pack_id: &str) -> std::result::Result<PathBuf, String> {
    if !active_dir.is_dir() {
        return Err(format!("no installed packs are available for {pack_id}"));
    }
    let prefix = format!("{pack_id}-");
    let entries = fs::read_dir(active_dir).map_err(|error| error.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        if path.is_dir()
            && path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(&prefix))
        {
            return Ok(path);
        }
    }
    Err(format!("pack is not installed: {pack_id}"))
}

fn config_path(app: &AppHandle) -> PathBuf {
    app.path()
        .resolve(APP_CONFIG_RESOURCE, BaseDirectory::Resource)
        .ok()
        .filter(|path| path.exists())
        .unwrap_or_else(fallback_config_path)
}

fn install_configured(
    state: &tauri::State<'_, AppState>,
) -> std::result::Result<DeliveryResult, String> {
    let config = &state.delivery.config;
    validate_remote_config(config)?;
    let signed = fetch_signed_catalog(
        &HttpTransport,
        &config.catalog_url,
        &config.catalog_public_key,
    )
    .map_err(to_string)?;
    let result = {
        let storage = state.storage.lock().map_err(storage_lock_error)?;
        install_signed(
            &storage,
            &state.delivery.app_data_dir,
            &signed,
            &config.catalog_public_key,
            &HttpTransport,
            fixed_selection(config),
            APP_VERSION,
        )
        .map_err(to_string)?
    };
    reload_installed_registry(state)?;
    Ok(result)
}

fn reload_installed_registry(
    state: &tauri::State<'_, AppState>,
) -> std::result::Result<(), String> {
    let active_dir = state.delivery.app_data_dir.join("packs").join("active");
    let bundles = if active_dir.is_dir() {
        load_content_packs(&active_dir).map_err(to_string)?
    } else {
        Vec::new()
    };
    let mut registry = state.registry.lock().map_err(registry_lock_error)?;
    registry.replace_installed(bundles);
    Ok(())
}

fn fixed_selection(config: &AppConfig) -> Selection<'_> {
    Selection {
        pack_ids: std::slice::from_ref(&config.fixed_install.root_pack),
        sectors: &config.fixed_install.sectors,
    }
}

fn validate_public_key(config: &AppConfig) -> std::result::Result<(), String> {
    if config.catalog_public_key.trim().is_empty()
        || config.catalog_public_key.trim() == "REPLACE_ME"
    {
        return Err("catalogPublicKey is still a placeholder".to_string());
    }
    Ok(())
}

fn validate_remote_config(config: &AppConfig) -> std::result::Result<(), String> {
    validate_public_key(config)?;
    if config.catalog_url.contains("example.invalid") {
        return Err("catalogUrl is still a placeholder".to_string());
    }
    Ok(())
}

fn resolve_local_path(raw: &str) -> PathBuf {
    let path = PathBuf::from(raw);
    if path.is_absolute() {
        path
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path)
    }
}

fn fallback_config_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../app/app.config.yaml")
}

fn fallback_starter_pack_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../starter-pack")
}

fn fallback_bundled_packs_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../assemble-packs")
}

fn to_string(error: CoreError) -> String {
    error.to_string()
}

fn storage_lock_error(error: std::sync::PoisonError<std::sync::MutexGuard<'_, Storage>>) -> String {
    format!("storage lock poisoned: {error}")
}

fn registry_lock_error(
    error: std::sync::PoisonError<std::sync::MutexGuard<'_, MissionRegistry>>,
) -> String {
    format!("mission registry lock poisoned: {error}")
}
