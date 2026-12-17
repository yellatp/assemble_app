use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackType {
    Foundation,
    Domain,
    Specialization,
    Sector,
    Bridge,
    Starter,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackCompetency {
    pub id: String,
    pub core: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackReview {
    pub status: Option<String>,
    pub expert: Option<String>,
    pub date: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackManifest {
    pub id: String,
    pub r#type: PackType,
    pub version: String,
    pub min_app_version: String,
    pub dependencies: BTreeMap<String, String>,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub neutral: bool,
    #[serde(default)]
    pub provides: Vec<String>,
    #[serde(default)]
    pub vocabulary: BTreeMap<String, String>,
    #[serde(default)]
    pub datasets: Vec<String>,
    #[serde(default)]
    pub constraints: Vec<String>,
    #[serde(default)]
    pub competencies: Vec<PackCompetency>,
    #[serde(default)]
    pub diagnostic: Option<String>,
    #[serde(default)]
    pub review: Option<PackReview>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceRequest {
    pub id: String,
    pub label: String,
    pub file: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RootCause {
    pub id: String,
    pub text: String,
    pub correct: bool,
    #[serde(default)]
    pub why_right: Option<String>,
    #[serde(default)]
    pub why_wrong: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecisionOption {
    pub id: String,
    pub points: u8,
    pub text: String,
    #[serde(default)]
    pub why_right: Option<String>,
    #[serde(default)]
    pub why_wrong: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeKind {
    Python,
    Sql,
    Document,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestSpec {
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    pub file: String,
    pub critical: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataFileSpec {
    pub id: String,
    pub file: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvestigateSpec {
    pub required_citations: usize,
    pub max_citations: usize,
    pub accepted_citations: Vec<String>,
    pub root_causes: Vec<RootCause>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecideSpec {
    pub reason_required: bool,
    pub options: Vec<DecisionOption>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildSpec {
    pub runtime: RuntimeKind,
    pub starter: String,
    #[serde(default)]
    pub solution: Option<String>,
    pub time_limit_seconds: u64,
    #[serde(default)]
    pub data: Vec<DataFileSpec>,
    pub tests: Vec<TestSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefendSpec {
    pub questions: Vec<String>,
    pub checklist: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReflectSpec {
    pub report_prompt: String,
    pub checklist: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScoringSpec {
    pub thinking: ThinkingWeights,
    pub judgment: JudgmentWeights,
    pub practical: PracticalWeights,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThinkingWeights {
    pub citations: u8,
    pub root_cause: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JudgmentWeights {
    pub decision: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PracticalWeights {
    pub tests: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MissionKind {
    Standard,
    Transfer,
    Capstone,
    Bridge,
    Starter,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimulationType {
    Build,
    Debug,
    Analyze,
    Design,
    Respond,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectorScenario {
    pub sector_id: String,
    #[serde(default)]
    pub brief: Option<String>,
    #[serde(default)]
    pub terminology: BTreeMap<String, String>,
    #[serde(default)]
    pub kpis: Vec<String>,
    #[serde(default)]
    pub constraints: Vec<String>,
    #[serde(default)]
    pub dataset: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelAdjustment {
    #[serde(default)]
    pub hints: Option<u32>,
    #[serde(default)]
    pub guidance: Option<String>,
    #[serde(default)]
    pub ambiguity: Option<String>,
    #[serde(default)]
    pub autonomy: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExperienceBand {
    Foundation,
    Entry,
    Practitioner,
    Advanced,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionDocument {
    pub id: String,
    pub version: String,
    pub kind: MissionKind,
    #[serde(default)]
    pub simulation_type: Option<SimulationType>,
    #[serde(default)]
    pub sector_scenarios: Vec<SectorScenario>,
    #[serde(default)]
    pub level_config: BTreeMap<String, LevelAdjustment>,
    pub experience_band: ExperienceBand,
    pub sequence: usize,
    pub requires_sectors: Vec<String>,
    pub specialization: String,
    pub requires_capabilities: Vec<String>,
    pub competencies: Vec<String>,
    #[serde(default)]
    pub skills: Vec<String>,
    pub title: String,
    pub brief: String,
    pub reference_answer: String,
    pub hints: String,
    pub evidence: Vec<String>,
    pub evidence_on_request: Vec<EvidenceRequest>,
    pub investigate: InvestigateSpec,
    pub decide: DecideSpec,
    pub build: BuildSpec,
    pub defend: DefendSpec,
    pub reflect: ReflectSpec,
    pub scoring: ScoringSpec,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BundleFile {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MissionBundle {
    pub pack: PackManifest,
    pub mission: MissionDocument,
    pub files: Vec<BundleFile>,
    pub sector_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct MissionKey {
    pub mission_id: String,
    pub mission_version: String,
    pub sector_id: Option<String>,
}

impl MissionKey {
    pub fn from_bundle(bundle: &MissionBundle) -> Self {
        Self::from_identity(
            &bundle.mission.id,
            &bundle.mission.version,
            bundle.sector_id.as_deref(),
        )
    }

    pub fn from_identity(mission_id: &str, mission_version: &str, sector_id: Option<&str>) -> Self {
        Self {
            mission_id: mission_id.to_string(),
            mission_version: mission_version.to_string(),
            sector_id: sector_id.map(str::to_string),
        }
    }

    pub fn parse(raw: &str) -> Result<Self> {
        let mut parts = raw.split('|');
        let mission_id = parts.next().unwrap_or_default();
        let mission_version = parts
            .next()
            .ok_or_else(|| Error::Pack("mission key is missing a version".to_string()))?;
        let sector = parts
            .next()
            .ok_or_else(|| Error::Pack("mission key is missing a sector field".to_string()))?;
        if parts.next().is_some() {
            return Err(Error::Pack("mission key has too many fields".to_string()));
        }
        let sector_id = if sector.is_empty() {
            None
        } else {
            Some(sector.to_string())
        };
        let key = Self::from_identity(mission_id, mission_version, sector_id.as_deref());
        key.validate()?;
        Ok(key)
    }

    pub fn validate(&self) -> Result<()> {
        ensure_identifier(&self.mission_id, "mission id")?;
        ensure_identifier(&self.mission_version, "mission version")?;
        if let Some(sector_id) = &self.sector_id {
            ensure_identifier(sector_id, "sector id")?;
        }
        Ok(())
    }
}

impl fmt::Display for MissionKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}|{}|{}",
            self.mission_id,
            self.mission_version,
            self.sector_id.as_deref().unwrap_or_default()
        )
    }
}

impl MissionBundle {
    pub fn file(&self, path: &str) -> Option<&str> {
        self.files
            .iter()
            .find(|file| file.path == path)
            .map(|file| file.content.as_str())
    }

    pub fn key(&self) -> MissionKey {
        MissionKey::from_bundle(self)
    }
}

pub fn load_starter_pack(root: impl AsRef<Path>) -> Result<MissionBundle> {
    let root = root.as_ref();
    let pack = read_pack_manifest(&safe_join(root, "pack.yaml")?)?;
    validate_pack(&pack)?;
    if pack.id != "starter" || pack.r#type != PackType::Starter {
        return Err(Error::Pack("starter pack identity is invalid".to_string()));
    }

    let mission_file = discover_mission_file(root)?;
    let mission = load_mission_document(&mission_file)?;
    build_bundle(&mission_file, &mission, None, None, None)
}

pub fn load_content_packs(root: impl AsRef<Path>) -> Result<Vec<MissionBundle>> {
    let root = root.as_ref();
    if !root.is_dir() {
        return Err(Error::NotFound(root.to_string_lossy().to_string()));
    }
    let mut specializations = Vec::new();
    let mut sectors = Vec::new();
    let mut bridges = Vec::new();
    for pack_file in discover_files_named(root, "pack.yaml")? {
        let pack = read_pack_manifest(&pack_file)?;
        validate_pack(&pack)?;
        let pack_root = pack_file
            .parent()
            .ok_or_else(|| Error::Pack("pack path has no parent".to_string()))?
            .to_path_buf();
        match pack.r#type {
            PackType::Specialization => specializations.push((pack_root, pack)),
            PackType::Sector => sectors.push((pack_root, pack)),
            PackType::Bridge => bridges.push((pack_root, pack)),
            _ => {}
        }
    }

    let mut seen = BTreeSet::new();
    let mut bundles = Vec::new();
    for (pack_root, pack) in &specializations {
        let missions_root = safe_join(pack_root, "missions")?;
        for mission_file in discover_files_named(&missions_root, "mission.yaml")? {
            let mission = load_mission_document(&mission_file)?;
            if mission.specialization != pack.id {
                return Err(Error::Pack(format!(
                    "mission {} does not belong to pack {}",
                    mission.id, pack.id
                )));
            }
            for (_, sector) in &sectors {
                if !capabilities_satisfied(&mission.requires_capabilities, &sector.provides) {
                    continue;
                }
                if !mission.requires_sectors.is_empty()
                    && !mission.requires_sectors.contains(&sector.id)
                {
                    continue;
                }
                let scenario = mission
                    .sector_scenarios
                    .iter()
                    .find(|scenario| scenario.sector_id == sector.id);
                let bundle = build_bundle(
                    &mission_file,
                    &mission,
                    Some(sector.id.clone()),
                    Some(&sector.vocabulary),
                    scenario,
                )?;
                let key = bundle.key();
                if !seen.insert(key) {
                    return Err(Error::Pack("duplicate mission version".to_string()));
                }
                bundles.push(bundle);
            }
        }
    }

    for (pack_root, pack) in &bridges {
        let missions_root = safe_join(pack_root, "missions")?;
        for mission_file in discover_files_named(&missions_root, "mission.yaml")? {
            let mission = load_mission_document(&mission_file)?;
            if mission.kind != MissionKind::Bridge {
                return Err(Error::Pack(format!(
                    "bridge pack contains non-bridge mission: {}",
                    mission.id
                )));
            }
            let sector_packs = bridge_sector_packs(&mission, &sectors)?;
            let vocabulary = merged_sector_vocabulary(&sector_packs);
            let bundle = build_bundle(&mission_file, &mission, None, Some(&vocabulary), None)?;
            if bundle.pack.r#type != PackType::Bridge || bundle.pack.id != pack.id {
                return Err(Error::Pack(format!(
                    "bridge mission {} does not belong to pack {}",
                    mission.id, pack.id
                )));
            }
            let key = bundle.key();
            if !seen.insert(key) {
                return Err(Error::Pack("duplicate mission version".to_string()));
            }
            bundles.push(bundle);
        }
    }
    Ok(bundles)
}

/// Moves pack directories that cannot be parsed (a corrupt `pack.yaml` or
/// `mission.yaml`, or an invalid pack manifest) out of `root` so that a single
/// bad pack cannot block application launch. Returns the directory names that
/// were quarantined; IO failures are ignored so startup never fails here.
pub fn quarantine_corrupt_packs(root: impl AsRef<Path>) -> Vec<String> {
    let root = root.as_ref();
    let Ok(pack_files) = discover_files_named(root, "pack.yaml") else {
        return Vec::new();
    };
    let Some(parent) = root.parent() else {
        return Vec::new();
    };
    let quarantine_root = parent.join("quarantine");
    let mut quarantined = Vec::new();
    for pack_file in pack_files {
        let Some(pack_dir) = pack_file.parent() else {
            continue;
        };
        let valid = (|| -> Result<()> {
            let pack = read_pack_manifest(&pack_file)?;
            validate_pack(&pack)?;
            let missions_root = safe_join(pack_dir, "missions")?;
            for mission_file in discover_files_named(&missions_root, "mission.yaml")? {
                let _ = load_mission_document(&mission_file)?;
            }
            Ok(())
        })();
        if valid.is_ok() {
            continue;
        }
        let Some(name) = pack_dir
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
        else {
            continue;
        };
        let suffix = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let destination = quarantine_root.join(format!("{name}-{suffix}"));
        if fs::create_dir_all(&quarantine_root).is_ok()
            && fs::rename(pack_dir, &destination).is_ok()
        {
            quarantined.push(name);
        }
    }
    quarantined
}

fn bridge_sector_packs<'a>(
    mission: &MissionDocument,
    sectors: &'a [(PathBuf, PackManifest)],
) -> Result<Vec<&'a PackManifest>> {
    let mut selected = Vec::new();
    for sector_id in &mission.requires_sectors {
        let entry = sectors
            .iter()
            .find(|(_, pack)| &pack.id == sector_id)
            .ok_or_else(|| Error::Pack(format!("bridge sector not found: {sector_id}")))?;
        selected.push(&entry.1);
    }
    let available: BTreeSet<&str> = selected
        .iter()
        .flat_map(|pack| pack.provides.iter().map(String::as_str))
        .collect();
    if !mission
        .requires_capabilities
        .iter()
        .all(|capability| available.contains(capability.as_str()))
    {
        return Err(Error::Pack(format!(
            "bridge capabilities not provided for mission {}",
            mission.id
        )));
    }
    Ok(selected)
}

fn merged_sector_vocabulary(sectors: &[&PackManifest]) -> BTreeMap<String, String> {
    let mut vocabulary = BTreeMap::new();
    let mut conflicts = BTreeSet::new();
    for sector in sectors {
        for (key, value) in &sector.vocabulary {
            if let Some(existing) = vocabulary.get(key) {
                if existing != value {
                    conflicts.insert(key.clone());
                }
            } else {
                vocabulary.insert(key.clone(), value.clone());
            }
        }
    }
    for key in conflicts {
        vocabulary.remove(&key);
    }
    vocabulary
}

pub fn load_all_pack_manifests(root: impl AsRef<Path>) -> Result<Vec<PackManifest>> {
    let root = root.as_ref();
    if !root.is_dir() {
        return Ok(Vec::new());
    }
    let mut manifests = Vec::new();
    for file in discover_files_named(root, "pack.yaml")? {
        manifests.push(read_pack_manifest(&file)?);
    }
    manifests.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(manifests)
}

pub fn read_pack_manifest(path: &Path) -> Result<PackManifest> {
    let text = fs::read_to_string(path)?;
    let pack: PackManifest = noyalib::compat::serde_yaml::from_str(&text)?;
    Ok(pack)
}

fn load_mission_document(path: &Path) -> Result<MissionDocument> {
    let text = fs::read_to_string(path)?;
    let mission: MissionDocument = noyalib::compat::serde_yaml::from_str(&text)?;
    Ok(mission)
}

fn merged_vocabulary(
    vocabulary: Option<&BTreeMap<String, String>>,
    scenario: Option<&SectorScenario>,
) -> Option<BTreeMap<String, String>> {
    match (vocabulary, scenario) {
        (Some(v), Some(s)) if !s.terminology.is_empty() => {
            let mut merged = v.clone();
            merged.extend(s.terminology.clone());
            Some(merged)
        }
        (Some(v), _) => Some(v.clone()),
        (None, Some(s)) if !s.terminology.is_empty() => Some(s.terminology.clone()),
        _ => None,
    }
}

fn build_bundle(
    mission_file: &Path,
    template: &MissionDocument,
    sector_id: Option<String>,
    vocabulary: Option<&BTreeMap<String, String>>,
    scenario: Option<&SectorScenario>,
) -> Result<MissionBundle> {
    let combined = merged_vocabulary(vocabulary, scenario);
    let mut mission = match combined.as_ref() {
        Some(vocabulary) => render_mission(template, vocabulary)?,
        None => template.clone(),
    };
    if let Some(scenario) = scenario {
        if let Some(brief) = &scenario.brief {
            mission.brief = brief.clone();
        }
    }
    validate_mission(&mission)?;
    let mission_root = mission_file
        .parent()
        .ok_or_else(|| Error::Pack("mission path has no parent".to_string()))?;
    let mut files = BTreeMap::new();
    insert_file(&mut files, mission_root, &mission.brief)?;
    insert_file(&mut files, mission_root, &mission.reference_answer)?;
    insert_file(&mut files, mission_root, &mission.hints)?;
    for path in &mission.evidence {
        insert_file(&mut files, mission_root, path)?;
    }
    for request in &mission.evidence_on_request {
        insert_file(&mut files, mission_root, &request.file)?;
    }
    for test in &mission.build.tests {
        insert_file(&mut files, mission_root, &test.file)?;
    }
    for data in &mission.build.data {
        insert_file(&mut files, mission_root, &data.file)?;
    }
    collect_files(mission_root, &mission.build.starter, &mut files)?;
    if let Some(solution) = &mission.build.solution {
        collect_files_optional(mission_root, solution, &mut files)?;
    }
    if let Some(vocabulary) = combined.as_ref() {
        for content in files.values_mut() {
            render_string(content, vocabulary)?;
            ensure_no_placeholders(content)?;
        }
    }
    validate_citations(&mission, &files)?;
    ensure_no_placeholders(&mission.title)?;
    ensure_no_placeholders(&mission.brief)?;
    ensure_no_placeholders(&mission.reference_answer)?;
    ensure_no_placeholders(&mission.hints)?;
    Ok(MissionBundle {
        pack: load_pack_for_mission(mission_file, &mission)?,
        mission,
        files: files
            .into_iter()
            .map(|(path, content)| BundleFile { path, content })
            .collect(),
        sector_id,
    })
}

fn load_pack_for_mission(mission_file: &Path, mission: &MissionDocument) -> Result<PackManifest> {
    let root = mission_file
        .ancestors()
        .find(|candidate| candidate.join("pack.yaml").is_file())
        .ok_or_else(|| Error::Pack("mission has no pack manifest".to_string()))?;
    let pack = read_pack_manifest(&root.join("pack.yaml"))?;
    validate_pack(&pack)?;
    if pack.r#type == PackType::Specialization && pack.id != mission.specialization {
        return Err(Error::Pack(
            "mission specialization does not match pack".to_string(),
        ));
    }
    Ok(pack)
}

fn render_mission(
    template: &MissionDocument,
    vocabulary: &BTreeMap<String, String>,
) -> Result<MissionDocument> {
    let mut mission = template.clone();
    render_string(&mut mission.id, vocabulary)?;
    render_string(&mut mission.version, vocabulary)?;
    render_string(&mut mission.specialization, vocabulary)?;
    render_strings(&mut mission.requires_sectors, vocabulary)?;
    render_strings(&mut mission.requires_capabilities, vocabulary)?;
    render_strings(&mut mission.competencies, vocabulary)?;
    render_string(&mut mission.title, vocabulary)?;
    render_string(&mut mission.brief, vocabulary)?;
    render_string(&mut mission.reference_answer, vocabulary)?;
    render_string(&mut mission.hints, vocabulary)?;
    render_strings(&mut mission.evidence, vocabulary)?;
    for request in &mut mission.evidence_on_request {
        render_string(&mut request.id, vocabulary)?;
        render_string(&mut request.label, vocabulary)?;
        render_string(&mut request.file, vocabulary)?;
    }
    render_strings(&mut mission.investigate.accepted_citations, vocabulary)?;
    for cause in &mut mission.investigate.root_causes {
        render_string(&mut cause.id, vocabulary)?;
        render_string(&mut cause.text, vocabulary)?;
        if let Some(why_right) = &mut cause.why_right {
            render_string(why_right, vocabulary)?;
        }
        if let Some(why_wrong) = &mut cause.why_wrong {
            render_string(why_wrong, vocabulary)?;
        }
    }
    for option in &mut mission.decide.options {
        render_string(&mut option.id, vocabulary)?;
        render_string(&mut option.text, vocabulary)?;
        if let Some(why_right) = &mut option.why_right {
            render_string(why_right, vocabulary)?;
        }
        if let Some(why_wrong) = &mut option.why_wrong {
            render_string(why_wrong, vocabulary)?;
        }
    }
    render_string(&mut mission.build.starter, vocabulary)?;
    if let Some(solution) = &mut mission.build.solution {
        render_string(solution, vocabulary)?;
    }
    for test in &mut mission.build.tests {
        render_string(&mut test.id, vocabulary)?;
        if let Some(name) = &mut test.name {
            render_string(name, vocabulary)?;
        }
        render_string(&mut test.file, vocabulary)?;
    }
    for data in &mut mission.build.data {
        render_string(&mut data.id, vocabulary)?;
        render_string(&mut data.file, vocabulary)?;
    }
    render_strings(&mut mission.defend.questions, vocabulary)?;
    render_strings(&mut mission.defend.checklist, vocabulary)?;
    render_string(&mut mission.reflect.report_prompt, vocabulary)?;
    render_strings(&mut mission.reflect.checklist, vocabulary)?;
    Ok(mission)
}

fn render_strings(values: &mut [String], vocabulary: &BTreeMap<String, String>) -> Result<()> {
    for value in values {
        render_string(value, vocabulary)?;
    }
    Ok(())
}

fn render_string(value: &mut String, vocabulary: &BTreeMap<String, String>) -> Result<()> {
    let mut output = String::with_capacity(value.len());
    let mut rest = value.as_str();
    while let Some(start) = rest.find("{{") {
        output.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let end = after
            .find("}}")
            .ok_or_else(|| Error::Pack("unterminated placeholder".to_string()))?;
        let key = &after[..end];
        if key.is_empty() || key.contains('{') || key.contains('}') || key.trim() != key {
            return Err(Error::Pack(format!("invalid placeholder: {key}")));
        }
        let replacement = vocabulary
            .get(key)
            .ok_or_else(|| Error::Pack(format!("unresolved placeholder: {key}")))?;
        if replacement.contains('\n') || replacement.contains('\r') {
            return Err(Error::Pack(format!("placeholder adds a line: {key}")));
        }
        output.push_str(replacement);
        rest = &after[end + 2..];
    }
    output.push_str(rest);
    if value.lines().count() != output.lines().count() {
        return Err(Error::Pack("placeholder changed line count".to_string()));
    }
    *value = output;
    Ok(())
}

fn ensure_no_placeholders(value: &str) -> Result<()> {
    if value.contains("{{") || value.contains("}}") {
        return Err(Error::Pack("unresolved placeholder".to_string()));
    }
    Ok(())
}

fn capabilities_satisfied(required: &[String], provided: &[String]) -> bool {
    let available: BTreeSet<&str> = provided.iter().map(String::as_str).collect();
    required
        .iter()
        .all(|capability| available.contains(capability.as_str()))
}

fn ensure_identifier(value: &str, label: &str) -> Result<()> {
    if value.is_empty() || value.contains('|') || value.trim() != value {
        return Err(Error::Pack(format!("invalid {label}: {value}")));
    }
    Ok(())
}

fn validate_pack(pack: &PackManifest) -> Result<()> {
    ensure_identifier(&pack.id, "pack id")?;
    ensure_identifier(&pack.version, "pack version")?;
    if pack.min_app_version.is_empty() {
        return Err(Error::Pack("pack needs min_app_version".to_string()));
    }
    if pack.r#type == PackType::Sector && pack.provides.is_empty() {
        return Err(Error::Pack("sector pack needs capabilities".to_string()));
    }
    for (key, value) in &pack.vocabulary {
        if key.is_empty() || value.is_empty() {
            return Err(Error::Pack(
                "sector vocabulary needs non-empty keys and values".to_string(),
            ));
        }
    }
    Ok(())
}

fn safe_join(root: &Path, relative: &str) -> Result<PathBuf> {
    let mut path = root.to_path_buf();
    for component in Path::new(relative).components() {
        match component {
            Component::Normal(part) => path.push(part),
            Component::CurDir => {}
            _ => {
                return Err(Error::Pack(format!("unsafe pack path: {relative}")));
            }
        }
    }
    Ok(path)
}

fn discover_mission_file(root: &Path) -> Result<PathBuf> {
    let missions = safe_join(root, "missions")?;
    discover_files_named(&missions, "mission.yaml")?
        .into_iter()
        .next()
        .ok_or_else(|| Error::Pack("pack has no mission.yaml".to_string()))
}

fn discover_files_named(root: &Path, name: &str) -> Result<Vec<PathBuf>> {
    if !root.is_dir() {
        return Ok(Vec::new());
    }
    let mut pending = vec![root.to_path_buf()];
    let mut found = Vec::new();
    while let Some(current) = pending.pop() {
        for entry in fs::read_dir(current)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                pending.push(entry.path());
            } else if kind.is_file() && entry.file_name().to_string_lossy() == name {
                found.push(entry.path());
            }
        }
    }
    found.sort();
    Ok(found)
}

fn insert_file(files: &mut BTreeMap<String, String>, root: &Path, relative: &str) -> Result<()> {
    let path = safe_join(root, relative)?;
    if !path.is_file() {
        return Err(Error::NotFound(relative.to_string()));
    }
    files.insert(relative.to_string(), fs::read_to_string(path)?);
    Ok(())
}

fn collect_files(root: &Path, directory: &str, files: &mut BTreeMap<String, String>) -> Result<()> {
    let start = safe_join(root, directory)?;
    if !start.is_dir() {
        return Err(Error::NotFound(directory.to_string()));
    }
    collect_directory(root, start, files)
}

fn collect_files_optional(
    root: &Path,
    directory: &str,
    files: &mut BTreeMap<String, String>,
) -> Result<()> {
    let start = safe_join(root, directory)?;
    if !start.is_dir() {
        return Ok(());
    }
    collect_directory(root, start, files)
}

fn collect_directory(
    root: &Path,
    start: PathBuf,
    files: &mut BTreeMap<String, String>,
) -> Result<()> {
    let mut pending = vec![start];
    while let Some(current) = pending.pop() {
        for entry in fs::read_dir(current)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                pending.push(entry.path());
            } else if kind.is_file() {
                let relative = entry
                    .path()
                    .strip_prefix(root)
                    .map_err(|_| Error::Pack("file escapes mission root".to_string()))?
                    .to_string_lossy()
                    .replace('\\', "/");
                files.insert(relative, fs::read_to_string(entry.path())?);
            }
        }
    }
    Ok(())
}

fn validate_mission(mission: &MissionDocument) -> Result<()> {
    ensure_identifier(&mission.id, "mission id")?;
    ensure_identifier(&mission.version, "mission version")?;
    if mission.specialization.is_empty() || mission.title.is_empty() {
        return Err(Error::Pack("mission needs identity and title".to_string()));
    }
    if mission.build.starter.is_empty()
        || mission.build.solution.as_deref().is_some_and(str::is_empty)
    {
        return Err(Error::Pack("mission needs a starter path".to_string()));
    }
    if mission.kind == MissionKind::Bridge && mission.requires_sectors.len() != 2 {
        return Err(Error::Pack("bridge needs exactly two sectors".to_string()));
    }
    if mission.kind != MissionKind::Bridge && !mission.requires_sectors.is_empty() {
        return Err(Error::Pack(
            "only bridge missions may require sectors".to_string(),
        ));
    }
    let thinking = u16::from(mission.scoring.thinking.citations)
        + u16::from(mission.scoring.thinking.root_cause);
    let judgment = u16::from(mission.scoring.judgment.decision);
    let practical = u16::from(mission.scoring.practical.tests);
    if thinking != 100 || judgment != 100 || practical != 100 {
        return Err(Error::Pack("scoring weights must total 100".to_string()));
    }
    if mission.investigate.required_citations == 0 {
        return Err(Error::Pack(
            "required citations must be greater than zero".to_string(),
        ));
    }
    if mission.investigate.required_citations > mission.investigate.max_citations {
        return Err(Error::Pack("required citations exceed maximum".to_string()));
    }
    if mission
        .decide
        .options
        .iter()
        .any(|option| option.points > 100)
    {
        return Err(Error::Pack(
            "decision points must be between 0 and 100".to_string(),
        ));
    }
    if mission
        .investigate
        .root_causes
        .iter()
        .filter(|cause| cause.correct)
        .count()
        != 1
    {
        return Err(Error::Pack(
            "mission needs exactly one correct root cause".to_string(),
        ));
    }
    if mission.decide.options.is_empty() {
        return Err(Error::Pack("mission needs decision options".to_string()));
    }
    if mission.build.tests.is_empty() {
        return Err(Error::Pack("mission needs tests".to_string()));
    }
    for data in &mission.build.data {
        ensure_identifier(&data.id, "data id")?;
        if !data.file.ends_with(".csv") && !data.file.ends_with(".sql") {
            return Err(Error::Pack(format!(
                "data file must be a .csv or .sql file: {}",
                data.file
            )));
        }
    }
    Ok(())
}

fn validate_citations(mission: &MissionDocument, files: &BTreeMap<String, String>) -> Result<()> {
    for citation in &mission.investigate.accepted_citations {
        let (path, line) = citation
            .rsplit_once(':')
            .ok_or_else(|| Error::Pack(format!("invalid citation: {citation}")))?;
        let line_number: usize = line
            .parse()
            .map_err(|_| Error::Pack(format!("invalid citation line: {citation}")))?;
        let content = files
            .get(path)
            .ok_or_else(|| Error::Pack(format!("citation file missing: {path}")))?;
        if line_number == 0 || line_number > content.lines().count() {
            return Err(Error::Pack(format!(
                "citation line out of range: {citation}"
            )));
        }
    }
    Ok(())
}
