use crate::packs::load::{MissionBundle, MissionDocument, MissionKey};
use crate::packs::registry::MissionOrigin;
use serde::Serialize;
use serde_json::{Value, json};

pub const MISSION_STEPS: [&str; 7] = [
    "brief",
    "investigate",
    "decide",
    "build",
    "verify",
    "defend",
    "reflect",
];

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct EvidenceFileView {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct EvidenceRequestView {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ChoiceView {
    pub id: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct InvestigateView {
    pub required_citations: usize,
    pub max_citations: usize,
    pub root_causes: Vec<ChoiceView>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DecideView {
    pub reason_required: bool,
    pub options: Vec<ChoiceView>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TestView {
    pub id: String,
    pub name: String,
    pub source: String,
    pub critical: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DataFileView {
    pub id: String,
    pub path: String,
    pub kind: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct BuildView {
    pub runtime: String,
    pub starter_files: Vec<crate::packs::load::BundleFile>,
    pub data_files: Vec<DataFileView>,
    pub time_limit_seconds: u64,
    pub tests: Vec<TestView>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DefendView {
    pub questions: Vec<String>,
    pub checklist: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ReflectView {
    pub report_prompt: String,
    pub checklist: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MissionSummary {
    pub mission_key: String,
    pub mission_id: String,
    pub mission_version: String,
    pub pack_id: String,
    pub pack_version: String,
    pub title: String,
    pub sector_id: Option<String>,
    pub specialization_id: String,
    pub experience_band: String,
    pub kind: String,
    pub sequence: usize,
    pub origin: MissionOrigin,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MissionView {
    pub mission_key: String,
    pub mission_id: String,
    pub mission_version: String,
    pub pack_id: String,
    pub pack_version: String,
    pub sector_id: Option<String>,
    pub id: String,
    pub title: String,
    pub brief: String,
    pub steps: Vec<String>,
    pub evidence: Vec<EvidenceFileView>,
    pub requestable_evidence: Vec<EvidenceRequestView>,
    pub investigate: InvestigateView,
    pub decide: DecideView,
    pub build: BuildView,
    pub defend: DefendView,
    pub reflect: ReflectView,
}

pub fn mission_summary(
    bundle: &MissionBundle,
    key: &MissionKey,
    origin: MissionOrigin,
) -> MissionSummary {
    MissionSummary {
        mission_key: key.to_string(),
        mission_id: bundle.mission.id.clone(),
        mission_version: bundle.mission.version.clone(),
        pack_id: bundle.pack.id.clone(),
        pack_version: bundle.pack.version.clone(),
        title: bundle.mission.title.clone(),
        sector_id: bundle.sector_id.clone(),
        specialization_id: bundle.mission.specialization.clone(),
        experience_band: enum_name(&bundle.mission.experience_band),
        kind: enum_name(&bundle.mission.kind),
        sequence: bundle.mission.sequence,
        origin,
    }
}

pub fn mission_view(bundle: &MissionBundle) -> MissionView {
    let mission = &bundle.mission;
    let key = bundle.key();
    MissionView {
        mission_key: key.to_string(),
        mission_id: mission.id.clone(),
        mission_version: mission.version.clone(),
        pack_id: bundle.pack.id.clone(),
        pack_version: bundle.pack.version.clone(),
        sector_id: bundle.sector_id.clone(),
        id: mission.id.clone(),
        title: mission.title.clone(),
        brief: bundle
            .file(&mission.brief)
            .unwrap_or(&mission.brief)
            .to_string(),
        steps: MISSION_STEPS
            .iter()
            .map(|step| (*step).to_string())
            .collect(),
        evidence: mission
            .evidence
            .iter()
            .filter_map(|path| {
                bundle.file(path).map(|content| EvidenceFileView {
                    path: path.clone(),
                    content: content.to_string(),
                })
            })
            .collect(),
        requestable_evidence: mission
            .evidence_on_request
            .iter()
            .map(|request| EvidenceRequestView {
                id: request.id.clone(),
                label: request.label.clone(),
            })
            .collect(),
        investigate: InvestigateView {
            required_citations: mission.investigate.required_citations,
            max_citations: mission.investigate.max_citations,
            root_causes: mission
                .investigate
                .root_causes
                .iter()
                .map(|cause| ChoiceView {
                    id: cause.id.clone(),
                    text: cause.text.clone(),
                })
                .collect(),
        },
        decide: DecideView {
            reason_required: mission.decide.reason_required,
            options: mission
                .decide
                .options
                .iter()
                .map(|option| ChoiceView {
                    id: option.id.clone(),
                    text: option.text.clone(),
                })
                .collect(),
        },
        build: BuildView {
            runtime: format!("{:?}", mission.build.runtime).to_lowercase(),
            starter_files: bundle
                .files
                .iter()
                .filter(|file| {
                    file.path.starts_with(&mission.build.starter)
                        && mission
                            .build
                            .solution
                            .as_deref()
                            .map_or(true, |solution| !file.path.starts_with(solution))
                })
                .cloned()
                .collect(),
            time_limit_seconds: mission.build.time_limit_seconds,
            tests: mission
                .build
                .tests
                .iter()
                .filter_map(|test| {
                    bundle.file(&test.file).map(|source| TestView {
                        id: test.id.clone(),
                        name: test.name.clone().unwrap_or_else(|| test.id.clone()),
                        source: source.to_string(),
                        critical: test.critical,
                    })
                })
                .collect(),
            data_files: mission
                .build
                .data
                .iter()
                .filter_map(|data| {
                    bundle.file(&data.file).map(|content| DataFileView {
                        id: data.id.clone(),
                        path: data.file.clone(),
                        kind: data_kind(&data.file).to_string(),
                        content: content.to_string(),
                    })
                })
                .collect(),
        },
        defend: DefendView {
            questions: mission.defend.questions.clone(),
            checklist: mission.defend.checklist.clone(),
        },
        reflect: ReflectView {
            report_prompt: mission.reflect.report_prompt.clone(),
            checklist: mission.reflect.checklist.clone(),
        },
    }
}

fn enum_name<T: std::fmt::Debug>(value: &T) -> String {
    format!("{value:?}").to_lowercase()
}

fn data_kind(path: &str) -> &'static str {
    if path.ends_with(".csv") {
        "csv"
    } else if path.ends_with(".sql") {
        "sql"
    } else {
        "text"
    }
}

pub fn evidence_request_file<'a>(bundle: &'a MissionBundle, request_id: &str) -> Option<&'a str> {
    let request = bundle
        .mission
        .evidence_on_request
        .iter()
        .find(|request| request.id == request_id)?;
    bundle.file(&request.file)
}

pub fn evidence_request_view(bundle: &MissionBundle, request_id: &str) -> Option<EvidenceFileView> {
    let request = bundle
        .mission
        .evidence_on_request
        .iter()
        .find(|request| request.id == request_id)?;
    bundle.file(&request.file).map(|content| EvidenceFileView {
        path: request.file.clone(),
        content: content.to_string(),
    })
}

pub fn hints_text(bundle: &MissionBundle) -> Option<&str> {
    bundle
        .file(&bundle.mission.hints)
        .filter(|text| !text.trim().is_empty())
}

pub fn hints_levels(bundle: &MissionBundle) -> Vec<String> {
    let Some(text) = bundle.file(&bundle.mission.hints) else {
        return Vec::new();
    };
    let mut levels = Vec::new();
    let mut current = String::new();
    let mut in_hint = false;
    for line in text.lines() {
        if line.trim_start().starts_with("## Hint ") {
            if in_hint && !current.trim().is_empty() {
                levels.push(current.trim().to_string());
            }
            current = String::new();
            in_hint = true;
        } else if in_hint {
            current.push_str(line);
            current.push('\n');
        }
    }
    if in_hint && !current.trim().is_empty() {
        levels.push(current.trim().to_string());
    }
    levels
}

pub fn reveal_for_step(bundle: &MissionBundle, step: &str) -> Value {
    let mission: &MissionDocument = &bundle.mission;
    match step {
        "investigate" => json!({
            "accepted_citations": mission.investigate.accepted_citations,
            "root_causes": mission.investigate.root_causes,
        }),
        "decide" => json!({
            "options": mission.decide.options,
        }),
        "defend" => json!({
            "reference_answer": bundle.file(&mission.reference_answer),
        }),
        _ => Value::Null,
    }
}
