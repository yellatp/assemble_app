use crate::error::{Error, Result};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

const BANDS: [&str; 4] = ["foundation", "entry", "practitioner", "advanced"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleSkillView {
    pub id: String,
    pub label: String,
    pub weight: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleSpecializationView {
    pub id: String,
    pub family_id: String,
    pub title: String,
    pub available: bool,
    pub bands: Vec<String>,
    pub sectors_with_missions: Vec<String>,
    pub skills: Vec<RoleSkillView>,
    pub guidance: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleFamilyView {
    pub id: String,
    pub title: String,
    pub available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleSectorView {
    pub id: String,
    pub title: String,
    pub available: bool,
    #[serde(default)]
    pub guidance: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleCatalogView {
    pub families: Vec<RoleFamilyView>,
    pub specializations: Vec<RoleSpecializationView>,
    pub sectors: Vec<RoleSectorView>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleSpecialization {
    pub view: RoleSpecializationView,
    pub domain_id: String,
    pub role_file: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleCatalog {
    pub view: RoleCatalogView,
    pub specializations: BTreeMap<String, RoleSpecialization>,
    pub sectors: BTreeMap<String, RoleSectorView>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
struct FamilyDocument {
    id: String,
    title: String,
    available: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
struct SpecializationDocument {
    id: String,
    family_id: String,
    title: String,
    available: bool,
    #[serde(default)]
    domain: Option<String>,
    #[serde(default)]
    bands: Vec<String>,
    #[serde(default)]
    sectors_with_missions: Vec<String>,
    #[serde(default)]
    skills: Vec<RoleSkillView>,
    #[serde(default)]
    role_file: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
struct CatalogDocument {
    families: Vec<FamilyDocument>,
    specializations: Vec<SpecializationDocument>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
struct SectorsDocument {
    sectors: Vec<RoleSectorView>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
struct RoleFileDocument {
    role_id: String,
    family: String,
    title: String,
    bands: Vec<String>,
    sectors_with_missions: Vec<String>,
    skills: Vec<RoleSkillView>,
    #[serde(default)]
    domain: Option<String>,
    #[serde(default)]
    guidance: String,
}

impl RoleCatalog {
    pub fn view(&self) -> &RoleCatalogView {
        &self.view
    }

    pub fn specialization(&self, id: &str) -> Option<&RoleSpecialization> {
        self.specializations.get(id)
    }

    pub fn sector(&self, id: &str) -> Option<&RoleSectorView> {
        self.sectors.get(id)
    }

    pub fn domain_for(&self, specialization_id: &str) -> Option<&str> {
        self.specializations
            .get(specialization_id)
            .map(|role| role.domain_id.as_str())
    }
}

pub fn load(dir: impl AsRef<Path>) -> Result<RoleCatalog> {
    let root = dir.as_ref();
    if !root.is_dir() {
        return Err(Error::Pack(format!(
            "roles directory is missing: {}",
            root.display()
        )));
    }
    let catalog = read_yaml::<CatalogDocument>(&root.join("catalog.yaml"))?;
    let sectors = read_yaml::<SectorsDocument>(&root.join("sectors.yaml"))?;
    validate_families(&catalog)?;
    let sector_map = validate_sectors(&sectors)?;
    let mut family_ids = BTreeSet::new();
    for family in &catalog.families {
        if !family_ids.insert(family.id.as_str()) {
            return Err(Error::Pack(format!("duplicate family id: {}", family.id)));
        }
    }
    let mut specialization_ids = BTreeSet::new();
    let mut role_files = BTreeSet::new();
    let mut specializations = BTreeMap::new();
    let mut views = Vec::new();
    for specification in &catalog.specializations {
        if !specialization_ids.insert(specification.id.as_str()) {
            return Err(Error::Pack(format!(
                "duplicate specialization id: {}",
                specification.id
            )));
        }
        if !family_ids.contains(specification.family_id.as_str()) {
            return Err(Error::Pack(format!(
                "unknown family for specialization: {}",
                specification.id
            )));
        }
        if specification.available {
            let relative = specification.role_file.as_deref().ok_or_else(|| {
                Error::Pack(format!(
                    "available specialization has no role file: {}",
                    specification.id
                ))
            })?;
            let role_path = resolve_role_file(root, relative)?;
            let canonical = fs::canonicalize(&role_path)?;
            if !role_files.insert(canonical.clone()) {
                return Err(Error::Pack(format!("duplicate role file: {}", relative)));
            }
            let role = read_yaml::<RoleFileDocument>(&role_path)?;
            if role.role_id != specification.id || role.family != specification.family_id {
                return Err(Error::Pack(format!(
                    "role id or family does not match catalog: {}",
                    specification.id
                )));
            }
            let bands = validate_bands(&role.bands, &specification.id)?;
            validate_sectors_with_missions(&role.sectors_with_missions, &sector_map)?;
            validate_skills(&role.skills, &specification.id)?;
            let domain_id = role
                .domain
                .clone()
                .or_else(|| specification.domain.clone())
                .unwrap_or_else(|| specification.family_id.clone());
            let view = RoleSpecializationView {
                id: specification.id.clone(),
                family_id: specification.family_id.clone(),
                title: role.title.clone(),
                available: true,
                bands,
                sectors_with_missions: role.sectors_with_missions.clone(),
                skills: role.skills.clone(),
                guidance: role.guidance.clone(),
            };
            specializations.insert(
                specification.id.clone(),
                RoleSpecialization {
                    view: view.clone(),
                    domain_id,
                    role_file: Some(relative.to_string()),
                },
            );
            views.push(view);
        } else {
            // Inactive roles keep their role file on disk for future activation;
            // reference it so the file is not flagged as unreferenced, but do not
            // load it into the active learning experience.
            if let Some(relative) = specification.role_file.as_deref() {
                let role_path = resolve_role_file(root, relative)?;
                let canonical = fs::canonicalize(&role_path)?;
                role_files.insert(canonical);
            }
            let view = RoleSpecializationView {
                id: specification.id.clone(),
                family_id: specification.family_id.clone(),
                title: specification.title.clone(),
                available: false,
                bands: specification.bands.clone(),
                sectors_with_missions: specification.sectors_with_missions.clone(),
                skills: specification.skills.clone(),
                guidance: String::new(),
            };
            specializations.insert(
                specification.id.clone(),
                RoleSpecialization {
                    view: view.clone(),
                    domain_id: specification
                        .domain
                        .clone()
                        .unwrap_or_else(|| specification.family_id.clone()),
                    role_file: None,
                },
            );
            views.push(view);
        }
    }
    validate_role_files(root, &role_files)?;
    Ok(RoleCatalog {
        view: RoleCatalogView {
            families: catalog
                .families
                .iter()
                .map(|family| RoleFamilyView {
                    id: family.id.clone(),
                    title: family.title.clone(),
                    available: family.available,
                })
                .collect(),
            specializations: views,
            sectors: sectors.sectors,
        },
        specializations,
        sectors: sector_map,
    })
}

pub fn load_role_catalog(dir: impl AsRef<Path>) -> Result<RoleCatalog> {
    load(dir)
}

pub fn load_from_starter_pack(dir: impl AsRef<Path>) -> Result<RoleCatalog> {
    load(dir.as_ref().join("roles"))
}

fn read_yaml<T: DeserializeOwned + 'static>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path)?;
    noyalib::compat::serde_yaml::from_str(&text).map_err(Error::from)
}

fn validate_families(catalog: &CatalogDocument) -> Result<()> {
    let mut available = BTreeSet::new();
    for specification in &catalog.specializations {
        if specification.available {
            available.insert(specification.family_id.as_str());
        }
    }
    for family in &catalog.families {
        if family.available != available.contains(family.id.as_str()) {
            return Err(Error::Pack(format!(
                "family availability does not match specializations: {}",
                family.id
            )));
        }
    }
    Ok(())
}

fn validate_sectors(document: &SectorsDocument) -> Result<BTreeMap<String, RoleSectorView>> {
    let mut sectors = BTreeMap::new();
    for sector in &document.sectors {
        if sector.id.trim().is_empty() {
            return Err(Error::Pack("sector id is empty".to_string()));
        }
        if sectors.insert(sector.id.clone(), sector.clone()).is_some() {
            return Err(Error::Pack(format!("duplicate sector id: {}", sector.id)));
        }
    }
    Ok(sectors)
}

fn validate_bands(bands: &[String], id: &str) -> Result<Vec<String>> {
    if bands.is_empty() {
        return Err(Error::Pack(format!("role has no bands: {id}")));
    }
    let mut seen = BTreeSet::new();
    for band in bands {
        if !BANDS.contains(&band.as_str()) {
            return Err(Error::Pack(format!(
                "unknown experience band {band} in {id}"
            )));
        }
        if !seen.insert(band.as_str()) {
            return Err(Error::Pack(format!("duplicate experience band in {id}")));
        }
    }
    Ok(bands.to_vec())
}

fn validate_sectors_with_missions(
    sectors: &[String],
    available: &BTreeMap<String, RoleSectorView>,
) -> Result<()> {
    let mut seen = BTreeSet::new();
    for sector in sectors {
        if !available.contains_key(sector) {
            return Err(Error::Pack(format!("unknown sector: {sector}")));
        }
        if !seen.insert(sector.as_str()) {
            return Err(Error::Pack(format!("duplicate sector: {sector}")));
        }
    }
    Ok(())
}

fn validate_skills(skills: &[RoleSkillView], id: &str) -> Result<()> {
    if skills.is_empty() {
        return Err(Error::Pack(format!("role has no skills: {id}")));
    }
    let mut seen = BTreeSet::new();
    let mut total = 0i64;
    for skill in skills {
        if skill.id.trim().is_empty() {
            return Err(Error::Pack(format!("skill id is empty in {id}")));
        }
        if skill.label.trim().is_empty() {
            return Err(Error::Pack(format!("skill label is empty in {id}")));
        }
        if skill.weight < 0 {
            return Err(Error::Pack(format!("negative skill weight in {id}")));
        }
        if !seen.insert(skill.id.as_str()) {
            return Err(Error::Pack(format!(
                "duplicate skill id in {id}: {}",
                skill.id
            )));
        }
        total += skill.weight;
    }
    if total != 100 {
        return Err(Error::Pack(format!(
            "role skill weights must sum to 100: {id}"
        )));
    }
    Ok(())
}

fn resolve_role_file(root: &Path, relative: &str) -> Result<PathBuf> {
    let path = Path::new(relative);
    if relative.trim().is_empty() || path.is_absolute() {
        return Err(Error::Pack(format!("unsafe role file path: {relative}")));
    }
    for component in path.components() {
        if !matches!(component, Component::Normal(_)) {
            return Err(Error::Pack(format!("unsafe role file path: {relative}")));
        }
    }
    let candidate = root.join(path);
    let root_canonical = fs::canonicalize(root)?;
    if candidate.exists() {
        let canonical = fs::canonicalize(&candidate)?;
        if !canonical.starts_with(&root_canonical) {
            return Err(Error::Pack(format!(
                "role file escapes roles dir: {relative}"
            )));
        }
    }
    Ok(candidate)
}

fn validate_role_files(root: &Path, referenced: &BTreeSet<PathBuf>) -> Result<()> {
    let root_canonical = fs::canonicalize(root)?;
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_yaml = path
            .extension()
            .and_then(|value| value.to_str())
            .is_some_and(|value| value == "yaml" || value == "yml");
        if !is_yaml {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or_default();
        if name == "catalog.yaml"
            || name == "sectors.yaml"
            || name == "domain-groups.yaml"
            || name == "skill-maps.yaml"
        {
            continue;
        }
        let canonical = fs::canonicalize(&path)?;
        if !canonical.starts_with(&root_canonical) {
            return Err(Error::Pack(format!(
                "role file escapes roles dir: {}",
                path.display()
            )));
        }
        if !referenced.contains(&canonical) {
            return Err(Error::Pack(format!(
                "unreferenced role file: {}",
                path.display()
            )));
        }
    }
    Ok(())
}
