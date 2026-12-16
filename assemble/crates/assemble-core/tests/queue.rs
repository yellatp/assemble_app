use assemble_core::packs::catalog::{
    Catalog, CatalogDomain, CatalogPack, CatalogPathFamily, CatalogSpecialization, PathAvailability,
};
use assemble_core::packs::load::{MissionBundle, MissionDocument, PackManifest, PackType};
use assemble_core::packs::registry::MissionOrigin;
use assemble_core::queue::{
    SelectionInput, build_setup, diagnostic_view, limited_coverage_sectors, load_diagnostic,
    merge_attempts, plan_queue, validate_diagnostic_answer, validate_selection,
};
use assemble_core::storage::{PathSelectionRecord, Storage};
use noyalib::compat::serde_yaml;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_root(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("assemble-queue-{name}-{nanos}"));
    fs::create_dir_all(&path).expect("temp root");
    path
}

fn pack(id: &str, pack_type: PackType, neutral: bool, provides: &[&str]) -> CatalogPack {
    let mut dependencies = BTreeMap::new();
    if pack_type == PackType::Bridge {
        dependencies.insert("sector-a".to_string(), "^1.0".to_string());
        dependencies.insert("sector-b".to_string(), "^1.0".to_string());
    }
    CatalogPack {
        id: id.to_string(),
        r#type: pack_type,
        version: "1.0.0".to_string(),
        min_app_version: "0.1.0".to_string(),
        dependencies,
        display_name: Some(id.to_string()),
        neutral,
        provides: provides.iter().map(|value| value.to_string()).collect(),
        url: String::new(),
        sha256: String::new(),
        size_bytes: 10,
    }
}

fn catalog() -> Catalog {
    Catalog {
        catalog_version: 1,
        packs: vec![
            pack("spec.pack", PackType::Specialization, false, &[]),
            pack("sector.general", PackType::Sector, true, &[]),
            pack(
                "sector-a",
                PackType::Sector,
                false,
                &["non_repeatable_write", "audit_trail"],
            ),
            pack(
                "sector-b",
                PackType::Sector,
                false,
                &["non_repeatable_write"],
            ),
            pack("bridge.pack", PackType::Bridge, false, &[]),
        ],
        path_families: vec![
            CatalogPathFamily {
                id: "path.fixture".to_string(),
                display_name: "Fixture Path".to_string(),
                availability: PathAvailability::Available,
                domains: vec![CatalogDomain {
                    id: "domain.fixture".to_string(),
                    display_name: "Fixture Domain".to_string(),
                    pack_id: "domain.pack".to_string(),
                }],
                specializations: vec![CatalogSpecialization {
                    id: "sde.backend".to_string(),
                    display_name: "Backend Developer".to_string(),
                    pack_id: "spec.pack".to_string(),
                    domain_ids: vec!["domain.fixture".to_string()],
                    bands: vec!["entry".to_string()],
                    required_capabilities: vec![
                        "non_repeatable_write".to_string(),
                        "audit_trail".to_string(),
                    ],
                }],
            },
            CatalogPathFamily {
                id: "path.later".to_string(),
                display_name: "Fixture Later".to_string(),
                availability: PathAvailability::ComingLater,
                domains: Vec::new(),
                specializations: Vec::new(),
            },
        ],
    }
}

fn input(primary: Option<&str>, secondary: Option<&str>) -> SelectionInput {
    SelectionInput {
        family_id: "path.fixture".to_string(),
        domain_id: "domain.fixture".to_string(),
        specialization_id: "sde.backend".to_string(),
        experience_band: "entry".to_string(),
        primary_sector: primary.map(str::to_string),
        secondary_sector: secondary.map(str::to_string),
    }
}

fn mission(
    id: &str,
    sequence: usize,
    kind: &str,
    requires_sectors: &str,
    requires_capabilities: &str,
    title: &str,
) -> MissionDocument {
    let yaml = format!(
        r#"id: {id}
version: 1.0.0
kind: {kind}
experience_band: entry
sequence: {sequence}
requires_sectors: [{requires_sectors}]
specialization: sde.backend
requires_capabilities: [{requires_capabilities}]
competencies: [diagnosis]
title: "{title}"
brief: brief.md
reference_answer: reference.md
hints: hints.md
evidence: []
evidence_on_request: []
investigate:
  required_citations: 1
  max_citations: 1
  accepted_citations: []
  root_causes:
    - {{id: cause, text: "A cause", correct: true}}
decide:
  reason_required: true
  options:
    - {{id: option, points: 100, text: "An option"}}
build:
  runtime: python
  starter: src/
  solution: solution/
  time_limit_seconds: 10
  tests:
    - {{id: test, file: tests/test.py, critical: true}}
defend:
  questions:
    - Why?
  checklist:
    - Names the cause
reflect:
  report_prompt: Write a report.
  checklist:
    - States the impact
scoring:
  thinking: {{citations: 50, root_cause: 50}}
  judgment: {{decision: 70, defense_checklist: 15, report_checklist: 15}}
  practical: {{tests: 100}}
"#
    );
    serde_yaml::from_str(&yaml).expect("mission yaml")
}

fn bundle(
    id: &str,
    sequence: usize,
    sector: Option<&str>,
    kind: &str,
    requires_sectors: &str,
    requires_capabilities: &str,
    title: &str,
) -> MissionBundle {
    let pack_id = if kind == "bridge" {
        "bridge.pack"
    } else {
        "spec.pack"
    };
    MissionBundle {
        pack: PackManifest {
            id: pack_id.to_string(),
            r#type: PackType::Specialization,
            version: "1.0.0".to_string(),
            min_app_version: "0.1.0".to_string(),
            dependencies: BTreeMap::new(),
            display_name: Some(pack_id.to_string()),
            neutral: false,
            provides: Vec::new(),
            vocabulary: BTreeMap::new(),
            datasets: Vec::new(),
            constraints: Vec::new(),
            competencies: Vec::new(),
            diagnostic: None,
            review: None,
        },
        mission: mission(
            id,
            sequence,
            kind,
            requires_sectors,
            requires_capabilities,
            title,
        ),
        files: Vec::new(),
        sector_id: sector.map(str::to_string),
    }
}

fn entries(bundles: Vec<MissionBundle>) -> Vec<(Arc<MissionBundle>, MissionOrigin)> {
    bundles
        .into_iter()
        .map(|bundle| (Arc::new(bundle), MissionOrigin::Installed))
        .collect()
}

fn ids(queue: &[assemble_core::packs::view::MissionSummary]) -> Vec<&str> {
    queue
        .iter()
        .map(|summary| summary.mission_id.as_str())
        .collect()
}

#[test]
fn setup_exposes_availability_sectors_and_two_sector_limit() {
    let catalog = catalog();
    let view = build_setup(&catalog, 2);
    assert_eq!(view.families.len(), 2);
    assert_eq!(view.families[0].id, "path.fixture");
    assert_eq!(view.families[1].id, "path.later");
    assert_eq!(
        view.sectors
            .iter()
            .map(|sector| sector.id.as_str())
            .collect::<Vec<_>>(),
        vec!["sector-a", "sector-b"]
    );
    assert_eq!(view.max_sectors, 2);
    assert_eq!(view.neutral_pack_id.as_deref(), Some("sector.general"));
}

#[test]
fn selection_covers_zero_one_and_two_sectors_and_bridge_eligibility() {
    let catalog = catalog();
    let zero = validate_selection(&catalog, input(None, None), 2).expect("zero sectors");
    assert_eq!(
        zero.pack_ids,
        vec!["sector.general".to_string(), "spec.pack".to_string()]
    );

    let one = validate_selection(&catalog, input(Some("sector-a"), None), 2).expect("one sector");
    assert_eq!(one.pack_ids, vec!["sector-a", "spec.pack"]);

    let two = validate_selection(&catalog, input(Some("sector-a"), Some("sector-b")), 2)
        .expect("two sectors");
    assert_eq!(
        two.pack_ids,
        vec!["bridge.pack", "sector-a", "sector-b", "spec.pack"]
    );

    assert_eq!(
        limited_coverage_sectors(&catalog, "sde.backend"),
        vec!["sector-b".to_string()]
    );
}

#[test]
fn selection_rejects_invalid_sector_combinations() {
    let catalog = catalog();
    assert!(validate_selection(&catalog, input(None, Some("sector-a")), 2).is_err());
    assert!(validate_selection(&catalog, input(Some("sector-a"), Some("sector-a")), 2,).is_err());
    assert!(validate_selection(&catalog, input(Some("sector-a"), Some("sector-b")), 1,).is_err());
    assert!(validate_selection(&catalog, input(Some("sector.general"), None), 2).is_err());
}

#[test]
fn queue_interleaves_primary_and_secondary_and_uses_neutral_first() {
    let catalog = catalog();
    let selection = validate_selection(&catalog, input(Some("sector-a"), Some("sector-b")), 2)
        .expect("selection");
    let bundles = vec![
        bundle("neutral", 1, None, "standard", "", "", "Neutral"),
        bundle("p1", 2, Some("sector-a"), "standard", "", "", "Primary 1"),
        bundle("p2", 3, Some("sector-a"), "standard", "", "", "Primary 2"),
        bundle("p3", 4, Some("sector-a"), "standard", "", "", "Primary 3"),
        bundle("p4", 5, Some("sector-a"), "standard", "", "", "Primary 4"),
        bundle("p5", 6, Some("sector-a"), "standard", "", "", "Primary 5"),
        bundle("s6", 7, Some("sector-b"), "standard", "", "", "Primary 6"),
        bundle("s1", 8, Some("sector-b"), "standard", "", "", "Secondary 1"),
        bundle("s2", 9, Some("sector-b"), "standard", "", "", "Secondary 2"),
        bundle(
            "s3",
            10,
            Some("sector-b"),
            "standard",
            "",
            "",
            "Secondary 3",
        ),
        bundle(
            "s4",
            11,
            Some("sector-b"),
            "standard",
            "",
            "",
            "Secondary 4",
        ),
    ];
    let queue = plan_queue(&catalog, entries(bundles), &selection);
    assert_eq!(
        ids(&queue),
        vec![
            "neutral", "p1", "p2", "p3", "s6", "s1", "p4", "p5", "s2", "s3", "s4",
        ]
    );
}

#[test]
fn queue_fills_from_the_remaining_side_when_one_side_runs_out() {
    let catalog = catalog();
    let selection = validate_selection(&catalog, input(Some("sector-a"), Some("sector-b")), 2)
        .expect("selection");
    let bundles = vec![
        bundle("p1", 1, Some("sector-a"), "standard", "", "", "Primary 1"),
        bundle("p2", 2, Some("sector-a"), "standard", "", "", "Primary 2"),
        bundle("p3", 3, Some("sector-a"), "standard", "", "", "Primary 3"),
        bundle("p4", 4, Some("sector-a"), "standard", "", "", "Primary 4"),
        bundle("s1", 5, Some("sector-b"), "standard", "", "", "Secondary 1"),
    ];
    let queue = plan_queue(&catalog, entries(bundles), &selection);
    assert_eq!(ids(&queue), vec!["p1", "p2", "p3", "s1", "p4"]);
}

#[test]
fn bridge_mission_is_only_eligible_with_two_sectors() {
    let catalog = catalog();
    let one = validate_selection(&catalog, input(Some("sector-a"), None), 2).expect("one sector");
    let two = validate_selection(&catalog, input(Some("sector-a"), Some("sector-b")), 2)
        .expect("two sectors");
    let bundles = || {
        vec![bundle(
            "bridge",
            1,
            None,
            "bridge",
            "sector-a, sector-b",
            "non_repeatable_write, audit_trail",
            "Bridge",
        )]
    };
    assert!(plan_queue(&catalog, entries(bundles()), &one).is_empty());
    let queue = plan_queue(&catalog, entries(bundles()), &two);
    assert_eq!(ids(&queue), vec!["bridge"]);
}

#[test]
fn switching_paths_retains_attempts_and_marks_queue_entries() {
    let catalog = catalog();
    let root = temp_root("switch");
    let storage = Storage::open(root.join("assemble.sqlite3")).expect("storage opens");
    let profile = storage.ensure_profile("Local Learner").expect("profile");
    let attempt = storage
        .start_attempt_with_sector(&profile, "p1", "1.0.0", "1.0.0", Some("sector-a"))
        .expect("attempt");
    for (primary, root_pack) in [("sector-a", "spec.pack"), ("sector-b", "spec.pack")] {
        storage
            .set_path_selection(&PathSelectionRecord {
                profile_id: profile.clone(),
                family_id: "path.fixture".to_string(),
                domain_id: "domain.fixture".to_string(),
                specialization_id: "sde.backend".to_string(),
                experience_band: "entry".to_string(),
                primary_sector: Some(primary.to_string()),
                secondary_sector: None,
                root_pack: root_pack.to_string(),
                active: true,
            })
            .expect("selection saved");
    }
    let retained = storage.attempts_for_profile(&profile).expect("attempts");
    assert_eq!(retained.len(), 1);
    assert_eq!(retained[0].id, attempt.id);

    let selection =
        validate_selection(&catalog, input(Some("sector-a"), None), 2).expect("selection");
    let bundles = vec![bundle(
        "p1",
        1,
        Some("sector-a"),
        "standard",
        "",
        "",
        "Primary 1",
    )];
    let mut queue = plan_queue(&catalog, entries(bundles), &selection);
    let mut attempts = BTreeMap::new();
    attempts.insert(
        assemble_core::packs::load::MissionKey::from_identity("p1", "1.0.0", Some("sector-a")),
        attempt.id.clone(),
    );
    merge_attempts(&mut queue, &attempts);
    assert_eq!(queue[0].title, "Primary 1 (in progress)");
}

#[test]
fn diagnostic_answers_keep_question_and_competency_without_storing_levels() {
    let root = temp_root("diagnostic");
    let file = root.join("diagnostic.yaml");
    let mut questions = String::new();
    for index in 1..=5 {
        questions.push_str(&format!(
            "- {{id: q{index}, prompt: \"Question {index}?\", competency: competency-{index}, options: [{{id: a, text: \"Answer A\"}}, {{id: b, text: \"Answer B\"}}], correct_option: b}}\n"
        ));
    }
    fs::write(&file, format!("questions:\n{questions}")).expect("diagnostic yaml");
    let document = load_diagnostic(&file).expect("diagnostic loads");
    assert_eq!(
        validate_diagnostic_answer(&document, "q3", "b").expect("competency"),
        "competency-3"
    );
    assert!(validate_diagnostic_answer(&document, "q3", "missing").is_err());

    let mut answers = BTreeMap::new();
    answers.insert("q1".to_string(), "a".to_string());
    let view = diagnostic_view(&document, "sde.backend", &answers);
    assert_eq!(view.questions.len(), 5);
    assert_eq!(view.questions[0].answer.as_deref(), Some("a"));
    assert_eq!(view.questions[1].answer, None);
}

#[test]
fn catalog_rejects_duplicate_families_and_unknown_domains() {
    let mut duplicate = catalog();
    duplicate.path_families[1].id = "path.fixture".to_string();
    assert!(Catalog::parse(&serde_json::to_vec(&duplicate).expect("json")).is_err());

    let mut unknown = catalog();
    unknown.path_families[0].specializations[0].domain_ids = vec!["unknown".to_string()];
    assert!(Catalog::parse(&serde_json::to_vec(&unknown).expect("json")).is_err());

    let mut empty_bands = catalog();
    empty_bands.path_families[0].specializations[0]
        .bands
        .clear();
    assert!(Catalog::parse(&serde_json::to_vec(&empty_bands).expect("json")).is_err());
}

#[test]
fn selection_download_size_covers_selected_packs() {
    let catalog = catalog();
    let selection = validate_selection(&catalog, input(Some("sector-a"), Some("sector-b")), 2)
        .expect("selection");
    let size = assemble_core::queue::selection_download_size(&catalog, &selection).expect("size");
    assert_eq!(size, 40);
}
