use crate::error::{Error, Result};
use crate::packs::catalog::{Catalog, CatalogPathFamily, CatalogSpecialization, PathAvailability};
use crate::packs::install::{Selection as PackSelection, download_size};
use crate::packs::load::MissionBundle;
use crate::packs::registry::MissionOrigin;
use crate::packs::view::{MissionSummary, mission_summary};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupOptionView {
    pub id: String,
    pub display_name: String,
    pub pack_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupSpecializationView {
    pub id: String,
    pub display_name: String,
    pub pack_id: String,
    pub domain_ids: Vec<String>,
    pub bands: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupFamilyView {
    pub id: String,
    pub display_name: String,
    pub available: bool,
    pub domains: Vec<SetupOptionView>,
    pub specializations: Vec<SetupSpecializationView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectorOptionView {
    pub id: String,
    pub display_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PathSelectionView {
    pub family_id: String,
    pub domain_id: String,
    pub specialization_id: String,
    pub experience_band: String,
    pub primary_sector: Option<String>,
    pub secondary_sector: Option<String>,
    pub pack_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupView {
    pub families: Vec<SetupFamilyView>,
    pub sectors: Vec<SectorOptionView>,
    pub max_sectors: u8,
    pub neutral_pack_id: Option<String>,
    pub selection: Option<PathSelectionView>,
    pub download_size_bytes: u64,
    pub limited_coverage: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectionInput {
    pub family_id: String,
    pub domain_id: String,
    pub specialization_id: String,
    pub experience_band: String,
    pub primary_sector: Option<String>,
    pub secondary_sector: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticOptionView {
    pub id: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticQuestionView {
    pub id: String,
    pub prompt: String,
    pub competency: String,
    pub options: Vec<DiagnosticOptionView>,
    pub answer: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticView {
    pub specialization_id: String,
    pub questions: Vec<DiagnosticQuestionView>,
}

#[derive(Debug, Clone, Deserialize)]
struct DiagnosticOptionDocument {
    id: String,
    text: String,
}

#[derive(Debug, Clone, Deserialize)]
struct DiagnosticQuestionDocument {
    id: String,
    prompt: String,
    competency: String,
    options: Vec<DiagnosticOptionDocument>,
    correct_option: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DiagnosticDocument {
    questions: Vec<DiagnosticQuestionDocument>,
}

pub fn build_setup(catalog: &Catalog, max_sectors: u8) -> SetupView {
    let families = catalog
        .path_families
        .iter()
        .map(|family| SetupFamilyView {
            id: family.id.clone(),
            display_name: family.display_name.clone(),
            available: family.availability == PathAvailability::Available,
            domains: family
                .domains
                .iter()
                .map(|domain| SetupOptionView {
                    id: domain.id.clone(),
                    display_name: domain.display_name.clone(),
                    pack_id: Some(domain.pack_id.clone()),
                })
                .collect(),
            specializations: family
                .specializations
                .iter()
                .map(|specialization| SetupSpecializationView {
                    id: specialization.id.clone(),
                    display_name: specialization.display_name.clone(),
                    pack_id: specialization.pack_id.clone(),
                    domain_ids: specialization.domain_ids.clone(),
                    bands: specialization.bands.clone(),
                })
                .collect(),
        })
        .collect();
    let sectors = catalog
        .packs
        .iter()
        .filter(|pack| pack.r#type == crate::packs::load::PackType::Sector && !pack.neutral)
        .map(|pack| SectorOptionView {
            id: pack.id.clone(),
            display_name: pack.display_name.clone().unwrap_or_else(|| pack.id.clone()),
        })
        .collect();
    let neutral_pack_id = catalog
        .packs
        .iter()
        .find(|pack| pack.neutral)
        .map(|pack| pack.id.clone());
    SetupView {
        families,
        sectors,
        max_sectors,
        neutral_pack_id,
        selection: None,
        download_size_bytes: 0,
        limited_coverage: Vec::new(),
    }
}

pub fn find_specialization<'a>(
    catalog: &'a Catalog,
    family_id: &str,
    specialization_id: &str,
) -> Result<(&'a CatalogPathFamily, &'a CatalogSpecialization)> {
    let family = catalog
        .path_families
        .iter()
        .find(|family| family.id == family_id)
        .ok_or_else(|| Error::Pack(format!("unknown path family: {family_id}")))?;
    if family.availability != PathAvailability::Available {
        return Err(Error::Pack(format!(
            "path family is coming later: {family_id}"
        )));
    }
    let specialization = family
        .specializations
        .iter()
        .find(|specialization| specialization.id == specialization_id)
        .ok_or_else(|| Error::Pack(format!("unknown specialization: {specialization_id}")))?;
    Ok((family, specialization))
}

pub fn validate_selection(
    catalog: &Catalog,
    input: SelectionInput,
    max_sectors: u8,
) -> Result<PathSelectionView> {
    let (family, specialization) =
        find_specialization(catalog, &input.family_id, &input.specialization_id)?;
    let domain = family
        .domains
        .iter()
        .find(|domain| domain.id == input.domain_id)
        .ok_or_else(|| Error::Pack(format!("unknown domain: {}", input.domain_id)))?;
    if !specialization.domain_ids.contains(&domain.id) {
        return Err(Error::Pack(format!(
            "specialization {} does not belong to domain {}",
            specialization.id, domain.id
        )));
    }
    if !specialization.bands.contains(&input.experience_band) {
        return Err(Error::Pack(format!(
            "unsupported experience band: {}",
            input.experience_band
        )));
    }
    if input.primary_sector.is_none() && input.secondary_sector.is_some() {
        return Err(Error::Pack(
            "secondary sector needs a primary sector".to_string(),
        ));
    }
    if input.primary_sector == input.secondary_sector && input.primary_sector.is_some() {
        return Err(Error::Pack("a sector cannot be selected twice".to_string()));
    }
    let sector_count =
        usize::from(input.primary_sector.is_some()) + usize::from(input.secondary_sector.is_some());
    if sector_count > usize::from(max_sectors) {
        return Err(Error::Pack(format!(
            "at most {} sector(s) may be selected",
            max_sectors
        )));
    }
    for sector_id in [&input.primary_sector, &input.secondary_sector]
        .into_iter()
        .flatten()
    {
        let pack = catalog
            .find(sector_id)
            .ok_or_else(|| Error::Pack(format!("unknown sector: {sector_id}")))?;
        if pack.r#type != crate::packs::load::PackType::Sector || pack.neutral {
            return Err(Error::Pack(format!("not a selectable sector: {sector_id}")));
        }
    }
    let selection = PathSelectionView {
        family_id: input.family_id,
        domain_id: input.domain_id,
        specialization_id: specialization.id.clone(),
        experience_band: input.experience_band,
        primary_sector: input.primary_sector,
        secondary_sector: input.secondary_sector,
        pack_ids: Vec::new(),
    };
    let mut complete = selection;
    complete.pack_ids = selection_pack_ids(catalog, &complete);
    Ok(complete)
}

pub fn selection_pack_ids(catalog: &Catalog, selection: &PathSelectionView) -> Vec<String> {
    let mut ids = BTreeSet::new();
    if let Ok((_, specialization)) =
        find_specialization(catalog, &selection.family_id, &selection.specialization_id)
    {
        ids.insert(specialization.pack_id.clone());
    }
    if let Some(primary) = &selection.primary_sector {
        ids.insert(primary.clone());
    }
    if let Some(secondary) = &selection.secondary_sector {
        ids.insert(secondary.clone());
    }
    if selection.primary_sector.is_none() {
        if let Some(neutral) = catalog
            .packs
            .iter()
            .find(|pack| pack.neutral)
            .map(|pack| pack.id.clone())
        {
            ids.insert(neutral);
        }
    }
    if let (Some(primary), Some(secondary)) =
        (&selection.primary_sector, &selection.secondary_sector)
    {
        for pack in &catalog.packs {
            if pack.r#type != crate::packs::load::PackType::Bridge {
                continue;
            }
            if [primary, secondary]
                .iter()
                .all(|sector| pack.dependencies.contains_key(sector.as_str()))
            {
                ids.insert(pack.id.clone());
            }
        }
    }
    ids.into_iter().collect()
}

pub fn selection_download_size(catalog: &Catalog, selection: &PathSelectionView) -> Result<u64> {
    let pack_ids = selection_pack_ids(catalog, selection);
    let sectors: Vec<String> = [
        selection.primary_sector.clone(),
        selection.secondary_sector.clone(),
    ]
    .into_iter()
    .flatten()
    .collect();
    download_size(
        catalog,
        PackSelection {
            pack_ids: &pack_ids,
            sectors: &sectors,
        },
    )
}

pub fn limited_coverage_sectors(catalog: &Catalog, specialization_id: &str) -> Vec<String> {
    let Some((_, specialization)) = catalog
        .path_families
        .iter()
        .flat_map(|family| {
            family
                .specializations
                .iter()
                .map(move |item| (family, item))
        })
        .find(|(_, item)| item.id == specialization_id)
    else {
        return Vec::new();
    };
    catalog
        .packs
        .iter()
        .filter(|pack| {
            pack.r#type == crate::packs::load::PackType::Sector
                && !pack.neutral
                && !specialization
                    .required_capabilities
                    .iter()
                    .all(|capability| pack.provides.contains(capability))
        })
        .map(|pack| pack.id.clone())
        .collect()
}

pub fn load_diagnostic(path: impl AsRef<Path>) -> Result<DiagnosticDocument> {
    let text = std::fs::read_to_string(path)?;
    let document: DiagnosticDocument = noyalib::compat::serde_yaml::from_str(&text)?;
    if document.questions.is_empty() || document.questions.len() > 5 {
        return Err(Error::Pack(
            "diagnostic must have one to five questions".to_string(),
        ));
    }
    let mut ids = BTreeSet::new();
    for question in &document.questions {
        if !ids.insert(question.id.as_str()) {
            return Err(Error::Pack(format!(
                "duplicate diagnostic question: {}",
                question.id
            )));
        }
        if question.options.len() < 2
            || !question
                .options
                .iter()
                .any(|option| option.id == question.correct_option)
        {
            return Err(Error::Pack(format!(
                "diagnostic question has invalid options: {}",
                question.id
            )));
        }
    }
    Ok(document)
}

pub fn diagnostic_view(
    document: &DiagnosticDocument,
    specialization_id: &str,
    answers: &BTreeMap<String, String>,
) -> DiagnosticView {
    DiagnosticView {
        specialization_id: specialization_id.to_string(),
        questions: document
            .questions
            .iter()
            .map(|question| DiagnosticQuestionView {
                id: question.id.clone(),
                prompt: question.prompt.clone(),
                competency: question.competency.clone(),
                options: question
                    .options
                    .iter()
                    .map(|option| DiagnosticOptionView {
                        id: option.id.clone(),
                        text: option.text.clone(),
                    })
                    .collect(),
                answer: answers.get(&question.id).cloned(),
            })
            .collect(),
    }
}

pub fn validate_diagnostic_answer(
    document: &DiagnosticDocument,
    question_id: &str,
    option_id: &str,
) -> Result<String> {
    let question = document
        .questions
        .iter()
        .find(|question| question.id == question_id)
        .ok_or_else(|| Error::Pack(format!("unknown diagnostic question: {question_id}")))?;
    if !question.options.iter().any(|option| option.id == option_id) {
        return Err(Error::Pack(format!(
            "unknown diagnostic option: {option_id}"
        )));
    }
    Ok(question.competency.clone())
}

pub fn plan_queue(
    catalog: &Catalog,
    bundles: Vec<(Arc<MissionBundle>, MissionOrigin)>,
    selection: &PathSelectionView,
) -> Vec<MissionSummary> {
    let selected_sectors: Vec<String> = [
        selection.primary_sector.clone(),
        selection.secondary_sector.clone(),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut capabilities = BTreeSet::new();
    for sector in &selected_sectors {
        if let Some(pack) = catalog.find(sector) {
            capabilities.extend(pack.provides.iter().cloned());
        }
    }
    if let Some(neutral) = catalog.packs.iter().find(|pack| pack.neutral) {
        capabilities.extend(neutral.provides.iter().cloned());
    }
    let eligible: Vec<(Arc<MissionBundle>, MissionOrigin)> = bundles
        .into_iter()
        .filter(|(bundle, _)| is_eligible(bundle, selection, &selected_sectors, &capabilities))
        .collect();
    let neutral: Vec<_> = eligible
        .iter()
        .filter(|(bundle, _)| {
            bundle.sector_id.is_none()
                && bundle.mission.kind != crate::packs::load::MissionKind::Bridge
        })
        .cloned()
        .collect();
    let primary: Vec<_> = eligible
        .iter()
        .filter(|(bundle, _)| {
            selection
                .primary_sector
                .as_ref()
                .is_some_and(|sector| bundle.sector_id.as_ref() == Some(sector))
        })
        .cloned()
        .collect();
    let secondary: Vec<_> = eligible
        .iter()
        .filter(|(bundle, _)| {
            selection
                .secondary_sector
                .as_ref()
                .is_some_and(|sector| bundle.sector_id.as_ref() == Some(sector))
        })
        .cloned()
        .collect();
    let bridges: Vec<_> = eligible
        .iter()
        .filter(|(bundle, _)| bundle.mission.kind == crate::packs::load::MissionKind::Bridge)
        .cloned()
        .collect();
    let mut ordered: Vec<(Arc<MissionBundle>, MissionOrigin)> = sort_entries(neutral);
    if selection.primary_sector.is_none() {
        ordered.extend(sort_entries(primary));
        ordered.extend(sort_entries(secondary));
    } else {
        let mut primary = sort_entries(primary).into_iter();
        let mut secondary = sort_entries(secondary).into_iter();
        let take = |source: &mut std::vec::IntoIter<(Arc<MissionBundle>, MissionOrigin)>,
                    count: usize|
         -> Vec<(Arc<MissionBundle>, MissionOrigin)> {
            source.by_ref().take(count).collect()
        };
        loop {
            let primary_count = if secondary.len() == 0 { 5 } else { 3 };
            let secondary_count = if primary.len() == 0 { 5 } else { 2 };
            let block_primary = take(&mut primary, primary_count);
            let block_secondary = take(&mut secondary, secondary_count);
            if block_primary.is_empty() && block_secondary.is_empty() {
                break;
            }
            let primary_len = block_primary.len();
            let secondary_len = block_secondary.len();
            ordered.extend(block_primary);
            ordered.extend(block_secondary);
            if primary_len < 3 && secondary.len() > 0 {
                ordered.extend(take(&mut secondary, 3 - primary_len));
            }
            if secondary_len < 2 && primary.len() > 0 {
                ordered.extend(take(&mut primary, 2 - secondary_len));
            }
        }
    }
    ordered.extend(sort_entries(bridges));
    ordered
        .into_iter()
        .map(|(bundle, origin)| {
            let key = bundle.key();
            mission_summary(&bundle, &key, origin)
        })
        .collect()
}

fn is_eligible(
    bundle: &MissionBundle,
    selection: &PathSelectionView,
    selected_sectors: &[String],
    capabilities: &BTreeSet<String>,
) -> bool {
    if bundle.mission.specialization != selection.specialization_id {
        return false;
    }
    let band = format!("{:?}", bundle.mission.experience_band).to_lowercase();
    if band != selection.experience_band {
        return false;
    }
    if !bundle
        .mission
        .requires_capabilities
        .iter()
        .all(|capability| capabilities.contains(capability))
    {
        return false;
    }
    if !bundle
        .mission
        .requires_sectors
        .iter()
        .all(|sector| selected_sectors.contains(sector))
    {
        return false;
    }
    if bundle.mission.kind == crate::packs::load::MissionKind::Bridge
        && (selection.primary_sector.is_none() || selection.secondary_sector.is_none())
    {
        return false;
    }
    match &bundle.sector_id {
        None => true,
        Some(sector) => selected_sectors.contains(sector),
    }
}

fn sort_entries(
    entries: Vec<(Arc<MissionBundle>, MissionOrigin)>,
) -> Vec<(Arc<MissionBundle>, MissionOrigin)> {
    let mut sorted = entries;
    sorted.sort_by(|left, right| {
        left.0
            .mission
            .sequence
            .cmp(&right.0.mission.sequence)
            .then_with(|| left.0.mission.id.cmp(&right.0.mission.id))
            .then_with(|| left.0.sector_id.cmp(&right.0.sector_id))
    });
    sorted
}

pub fn merge_attempts(
    queue: &mut [MissionSummary],
    attempts: &BTreeMap<crate::packs::load::MissionKey, String>,
) {
    for summary in queue.iter_mut() {
        if let Ok(key) = crate::packs::load::MissionKey::parse(&summary.mission_key) {
            if let Some(attempt_id) = attempts.get(&key) {
                summary.title = format!("{} (in progress)", summary.title);
                let _ = attempt_id;
            }
        }
    }
}
