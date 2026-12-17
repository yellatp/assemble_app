use assemble_core::packs::install::install_bundled_packs;
use assemble_core::packs::load::{
    MissionBundle, MissionKey, MissionKind, RuntimeKind, load_content_packs, load_starter_pack,
};
use assemble_core::packs::registry::{MissionOrigin, MissionRegistry};
use assemble_core::packs::view::mission_view;
use assemble_core::storage::Storage;
use std::fs;
use std::path::{Path, PathBuf};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn find_bundle<'a>(
    bundles: &'a [MissionBundle],
    mission_id: &str,
    sector_id: Option<&str>,
) -> &'a MissionBundle {
    bundles
        .iter()
        .find(|bundle| bundle.mission.id == mission_id && bundle.sector_id.as_deref() == sector_id)
        .unwrap_or_else(|| panic!("missing rendered bundle for {mission_id}"))
}

#[test]
fn content_packs_render_only_compatible_versions() {
    let bundles = load_content_packs(fixture("content")).expect("content packs must load");
    assert_eq!(bundles.len(), 4);

    let alpha = find_bundle(&bundles, "fixture.shared", Some("fixture-alpha"));
    assert_eq!(
        alpha.key().to_string(),
        "fixture.shared|1.0.0|fixture-alpha"
    );
    assert_eq!(alpha.mission.title, "Stop duplicate transfers");
    assert!(alpha.file("logs/transfer.log").is_some());
    assert!(
        alpha
            .mission
            .investigate
            .accepted_citations
            .contains(&"logs/transfer.log:3".to_string())
    );
    assert_eq!(alpha.file("brief.md").expect("brief").lines().count(), 3);
    assert_eq!(
        alpha
            .file("src/service.py")
            .expect("starter")
            .lines()
            .count(),
        1
    );

    let beta = find_bundle(&bundles, "fixture.shared", Some("fixture-beta"));
    assert_eq!(beta.key().to_string(), "fixture.shared|1.0.0|fixture-beta");
    assert_eq!(beta.mission.title, "Stop duplicate claims");
    assert!(beta.file("logs/claim.log").is_some());
    assert_eq!(beta.file("brief.md").expect("brief").lines().count(), 3);

    let extra = find_bundle(&bundles, "fixture.extra", Some("fixture-alpha"));
    assert_eq!(extra.mission.title, "Review account holder access");
    assert!(find_bundle_or_none(&bundles, "fixture.extra", Some("fixture-beta")).is_none());

    let bridge = find_bundle(&bundles, "fixture.bridge", None);
    assert_eq!(bridge.mission.kind, MissionKind::Bridge);
    assert_eq!(bridge.pack.id, "fixture.bridge");
    assert!(bridge.sector_id.is_none());
    assert_eq!(
        bridge.mission.requires_sectors,
        vec!["fixture-alpha".to_string(), "fixture-beta".to_string()]
    );
    assert!(bridge.file("logs/bridge.log").is_some());
}

#[test]
fn mission_views_hide_answers_points_and_solutions() {
    let bundles = load_content_packs(fixture("content")).expect("content packs must load");
    let bundle = find_bundle(&bundles, "fixture.shared", Some("fixture-alpha"));
    let view = mission_view(bundle);
    let serialized = serde_json::to_string(&view).expect("view serializes");
    assert_eq!(view.mission_key, "fixture.shared|1.0.0|fixture-alpha");
    assert_eq!(view.sector_id.as_deref(), Some("fixture-alpha"));
    assert!(!serialized.contains("\"correct\":true"));
    assert!(!serialized.contains("\"points\":100"));
    assert!(!serialized.contains("solution/src/service.py"));
    assert!(!serialized.contains("A unique key prevents duplicate writes"));

    let bridge = find_bundle(&bundles, "fixture.bridge", None);
    let bridge_view = serde_json::to_string(&mission_view(bridge)).expect("bridge view serializes");
    assert!(!bridge_view.contains("solution/src/service.py"));
    assert!(!bridge_view.contains("\"points\":100"));
}

#[test]
fn registry_keeps_bundled_starter_and_local_versions() {
    let mut registry = MissionRegistry::default();
    let starter =
        load_starter_pack(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../starter-pack"))
            .expect("starter pack must load");
    let starter_key = registry.insert_bundled(starter);
    let bundles = load_content_packs(fixture("content")).expect("content packs must load");
    registry.replace_local(bundles);

    let summaries = registry.summaries();
    assert_eq!(summaries.len(), 5);
    let bundled = summaries
        .iter()
        .find(|summary| summary.mission_key == starter_key.to_string())
        .expect("starter summary");
    assert_eq!(bundled.origin, MissionOrigin::Bundled);
    assert!(bundled.sector_id.is_none());
    let local = summaries
        .iter()
        .find(|summary| summary.sector_id.as_deref() == Some("fixture-beta"))
        .expect("local summary");
    assert_eq!(local.origin, MissionOrigin::Local);
    assert_eq!(local.pack_version, "1.2.0");
    let bridge = summaries
        .iter()
        .find(|summary| summary.mission_id == "fixture.bridge")
        .expect("bridge summary");
    assert_eq!(bridge.origin, MissionOrigin::Local);
    assert!(bridge.sector_id.is_none());

    let selected = MissionKey::parse(&local.mission_key).expect("selected key parses");
    let selected_bundle = registry.get(&selected).expect("selected mission is loaded");
    assert_eq!(selected_bundle.mission.title, "Stop duplicate claims");
    assert!(registry.get_bundled(&starter_key).is_some());

    let serialized = serde_json::to_string(&summaries).expect("summaries serialize");
    assert!(!serialized.contains("solution/"));
    assert!(!serialized.contains("\"points\""));
    assert!(!serialized.contains("A retried"));
}

#[test]
fn unresolved_placeholders_are_rejected() {
    assert!(load_content_packs(fixture("unresolved")).is_err());
}

#[test]
fn unsafe_paths_are_rejected() {
    assert!(load_content_packs(fixture("unsafe")).is_err());
}

#[test]
fn attempt_records_sector_and_resumes_selected_mission() {
    let path = std::env::temp_dir().join(format!(
        "assemble-phase5-{}-{}.db",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let _ = std::fs::remove_file(&path);

    let attempt = {
        let storage = Storage::open(&path).expect("storage opens");
        let profile_id = storage
            .ensure_profile("Test Learner")
            .expect("profile created");
        storage
            .start_attempt_with_sector(
                &profile_id,
                "fixture.shared",
                "1.0.0",
                "1.2.0",
                Some("fixture-alpha"),
            )
            .expect("attempt created")
    };
    assert_eq!(attempt.sector_id.as_deref(), Some("fixture-alpha"));

    let storage = Storage::open(&path).expect("storage reopens");
    let profile_id = storage
        .ensure_profile("Test Learner")
        .expect("profile loaded");
    let resumed = storage
        .resume_attempt_for(
            &profile_id,
            "fixture.shared",
            "1.0.0",
            "1.2.0",
            Some("fixture-alpha"),
        )
        .expect("resume query succeeds")
        .expect("selected attempt resumes");
    assert_eq!(resumed.id, attempt.id);
    assert!(
        storage
            .resume_attempt_for(
                &profile_id,
                "fixture.shared",
                "1.0.0",
                "1.2.0",
                Some("fixture-beta"),
            )
            .expect("other sector query succeeds")
            .is_none()
    );
    drop(storage);
    let _ = std::fs::remove_file(&path);
}

fn find_bundle_or_none<'a>(
    bundles: &'a [MissionBundle],
    mission_id: &str,
    sector_id: Option<&str>,
) -> Option<&'a MissionBundle> {
    bundles
        .iter()
        .find(|bundle| bundle.mission.id == mission_id && bundle.sector_id.as_deref() == sector_id)
}

#[test]
fn sector_scenarios_override_brief_per_sector() {
    let packs_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assemble-packs");
    if !packs_root.is_dir() {
        return; // content repo not present in this checkout
    }
    let bundles = load_content_packs(&packs_root).expect("real content packs must load");
    assert_eq!(
        find_bundle(
            &bundles,
            "analytics.data-analyst.revenue-trends",
            Some("banking")
        )
        .mission
        .brief,
        "brief.banking.md"
    );
    assert_eq!(
        find_bundle(
            &bundles,
            "analytics.data-analyst.revenue-trends",
            Some("healthcare")
        )
        .mission
        .brief,
        "brief.healthcare.md"
    );
    assert_eq!(
        find_bundle(
            &bundles,
            "analytics.data-analyst.revenue-trends",
            Some("insurance")
        )
        .mission
        .brief,
        "brief.insurance.md"
    );
    assert_eq!(
        find_bundle(
            &bundles,
            "analytics.data-analyst.revenue-trends",
            Some("general")
        )
        .mission
        .brief,
        "brief.md"
    );
}

#[test]
fn bundled_packs_install_offline_and_strip_solution() {
    let packs_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assemble-packs");
    if !packs_root.is_dir() {
        return; // content repo not present in this checkout
    }
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let db = std::env::temp_dir().join(format!("assemble-bundled-{suffix}.db"));
    let app_data = std::env::temp_dir().join(format!("assemble-bundled-data-{suffix}"));
    let _ = fs::remove_file(&db);
    let _ = fs::remove_dir_all(&app_data);
    let storage = Storage::open(&db).expect("storage opens");
    let pack_ids = vec![
        "analytics.data-analyst".to_string(),
        "ai.ml-engineer".to_string(),
        "data-science.data-scientist".to_string(),
        "general".to_string(),
    ];
    let installed =
        install_bundled_packs(&storage, &app_data, &packs_root, &pack_ids).expect("install");
    assert_eq!(installed.len(), 4);
    assert_eq!(storage.list_installed_packs().expect("list").len(), 4);

    let active = app_data.join("packs").join("active");
    let analyst = active.join("analytics.data-analyst-1.0.0");
    assert!(
        analyst
            .join("missions/revenue-trends/src/service.py")
            .is_file()
    );
    assert!(!analyst.join("missions/revenue-trends/solution").exists());

    let bundles = load_content_packs(&active).expect("installed packs load");
    let analyst_bundle = bundles
        .iter()
        .find(|bundle| bundle.mission.id == "analytics.data-analyst.revenue-trends")
        .expect("analyst bundle");
    assert!(analyst_bundle.mission.build.solution.is_none());

    drop(storage);
    let _ = fs::remove_file(&db);
    let _ = fs::remove_dir_all(&app_data);
}

#[test]
fn data_files_are_bundled_and_typed() {
    let packs_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assemble-packs");
    if !packs_root.is_dir() {
        return; // content repo not present in this checkout
    }
    let bundles = load_content_packs(&packs_root).expect("real content packs must load");
    let bundle = find_bundle(
        &bundles,
        "analytics.data-analyst.revenue-trends",
        Some("insurance"),
    );
    assert_eq!(bundle.mission.build.runtime, RuntimeKind::Sql);
    assert!(bundle.file("data/claims.csv").is_some());
    assert!(bundle.file("data/claims.sql").is_some());
    assert_eq!(bundle.mission.build.data.len(), 2);
    assert_eq!(
        bundle.mission.build.tests[0].name.as_deref(),
        Some("Claim summary matches the dataset")
    );
    let view = mission_view(bundle);
    assert_eq!(view.build.data_files.len(), 2);
    assert_eq!(view.build.data_files[0].kind, "csv");
    assert_eq!(view.build.data_files[1].kind, "sql");
    assert_eq!(
        view.build.tests[0].name,
        "Claim summary matches the dataset"
    );
}
