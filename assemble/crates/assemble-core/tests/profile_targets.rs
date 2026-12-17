use assemble_core::profile_targets::{
    DUPLICATE_TARGET, ProfileInput, TargetInput, normalize_profile, validate_iso_date,
    validate_target,
};
use assemble_core::roles::{RoleCatalog, load, load_from_starter_pack};
use assemble_core::storage::Storage;
use rusqlite::{Connection, params};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_db() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let mut path = std::env::temp_dir();
    path.push(format!(
        "assemble-profile-targets-{nanos}-{}.sqlite3",
        std::process::id()
    ));
    path
}

fn starter_pack() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("starter-pack")
}

fn roles() -> RoleCatalog {
    load_from_starter_pack(starter_pack()).expect("roles")
}

fn profile_input() -> ProfileInput {
    ProfileInput {
        display_name: "  Ada  ".to_string(),
        status: "student".to_string(),
        avatar_color: "teal".to_string(),
        weekly_hours: 8,
    }
}

fn target_input() -> TargetInput {
    TargetInput {
        specialization_id: "analytics.data-analyst".to_string(),
        experience_band: "entry".to_string(),
        primary_sector: Some("banking".to_string()),
        secondary_sector: None,
        target_date: Some("2026-12-31".to_string()),
    }
}

#[test]
fn role_catalog_loads_only_available_path_metadata() {
    let catalog = roles();
    let view = catalog.view();
    assert_eq!(view.families.len(), 16);
    assert_eq!(view.specializations.len(), 32);
    assert_eq!(view.sectors.len(), 33);
    let available: Vec<&str> = view
        .specializations
        .iter()
        .filter(|role| role.available)
        .map(|role| role.id.as_str())
        .collect();
    assert_eq!(available.len(), 3);
    for id in [
        "ai.ml-engineer",
        "analytics.data-analyst",
        "data-science.data-scientist",
    ] {
        assert!(available.contains(&id), "missing available role {id}");
    }
    let role = catalog
        .specialization("analytics.data-analyst")
        .expect("data analyst role");
    assert!(role.view.available);
    assert_eq!(role.view.family_id, "analytics");
    assert_eq!(role.view.bands, vec!["entry"]);
    assert!(role.view.sectors_with_missions.is_empty());
    assert_eq!(
        role.view
            .skills
            .iter()
            .map(|skill| skill.weight)
            .sum::<i64>(),
        100
    );
    assert!(
        !catalog
            .specialization("sde.backend")
            .unwrap()
            .view
            .available
    );
    assert!(catalog.sector("banking").unwrap().available);
    assert!(
        catalog
            .sector("retail-ecommerce")
            .is_some_and(|sector| sector.available)
    );
}

#[test]
fn fresh_storage_has_profile_target_and_setting_schema() {
    let db = temp_db();
    let storage = Storage::open(&db).expect("storage");
    assert!(storage.get_profile().expect("profile").is_none());
    assert!(storage.list_targets().expect("targets").is_empty());
    drop(storage);
    let connection = Connection::open(&db).expect("connection");
    let version: i64 = connection
        .query_row(
            "SELECT version FROM schema_migration WHERE version = 4",
            [],
            |row| row.get(0),
        )
        .expect("version");
    assert_eq!(version, 4);
    let columns: Vec<String> = connection
        .prepare("PRAGMA table_info(profile)")
        .unwrap()
        .query_map([], |row| row.get(1))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert!(columns.contains(&"status".to_string()));
    assert!(columns.contains(&"weekly_hours".to_string()));
    drop(connection);
    fs::remove_file(&db).expect("cleanup");
}

#[test]
fn legacy_selection_is_backfilled_without_changing_selection() {
    let db = temp_db();
    {
        let connection = Connection::open(&db).expect("legacy connection");
        connection
            .execute_batch(&format!(
                "{}{}{}",
                include_str!("../migrations/0001_init.sql"),
                include_str!("../migrations/0002_pack_delivery.sql"),
                include_str!("../migrations/0003_path_selection.sql")
            ))
            .expect("legacy schema");
        connection
            .execute(
                "INSERT INTO profile (id, display_name, created_at) VALUES (?1, ?2, ?3)",
                params!["legacy-profile", "Legacy Learner", 1_700_000_000],
            )
            .expect("legacy profile");
        connection
            .execute(
                "INSERT INTO selection (profile_id, specialization_id, experience_band, primary_sector, secondary_sector, active, family_id, domain_id, root_pack)
                 VALUES (?1, ?2, ?3, ?4, NULL, 1, ?5, ?5, ?2)",
                params![
                    "legacy-profile",
                    "sde.backend",
                    "entry",
                    "banking",
                    "sde"
                ],
            )
            .expect("legacy selection");
        connection
            .execute(
                "INSERT INTO attempt (id, profile_id, mission_id, mission_version, pack_version, sector_id, step, hints_used, started_at, updated_at, completed)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'brief', 0, ?7, ?7, 0)",
                params![
                    "legacy-attempt",
                    "legacy-profile",
                    "mission",
                    "1",
                    "1",
                    "banking",
                    1_700_000_000
                ],
            )
            .expect("legacy attempt");
    }
    {
        let storage = Storage::open(&db).expect("migrated storage");
        let targets = storage.list_targets().expect("targets");
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].specialization_id, "sde.backend");
        assert_eq!(targets[0].experience_band, "entry");
        assert_eq!(targets[0].primary_sector.as_deref(), Some("banking"));
        assert!(targets[0].active);
        assert_eq!(
            storage.get_app_setting("active_target_id").expect("active"),
            Some(targets[0].id.clone())
        );
        assert_eq!(
            storage
                .attempts_for_profile("legacy-profile")
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            storage.get_profile().unwrap().unwrap().created_at,
            "2023-11-14T22:13:20Z"
        );
    }
    let connection = Connection::open(&db).expect("check connection");
    let active: i64 = connection
        .query_row(
            "SELECT active FROM selection WHERE profile_id = 'legacy-profile'",
            [],
            |row| row.get(0),
        )
        .expect("selection active");
    assert_eq!(active, 1);
    drop(connection);
    fs::remove_file(&db).expect("cleanup");
}

#[test]
fn profile_save_normalizes_and_updates_default_profile() {
    let db = temp_db();
    let storage = Storage::open(&db).expect("storage");
    let input = normalize_profile(profile_input()).expect("normalized");
    assert_eq!(input.display_name, "Ada");
    let saved = storage.save_profile(&input).expect("saved");
    assert_eq!(saved.display_name, "Ada");
    assert_eq!(saved.status, "student");
    assert_eq!(saved.weekly_hours, 8);
    assert!(saved.updated_at.is_some());
    assert_eq!(saved.id.len(), 36);
    assert_eq!(&saved.id[14..15], "4");
    assert!(matches!(&saved.id[19..20], "8" | "9" | "a" | "b"));
    let loaded = storage.get_profile().expect("loaded").expect("profile");
    assert_eq!(loaded, saved);
    drop(storage);
    fs::remove_file(&db).expect("cleanup");
}

#[test]
fn duplicate_target_uses_exact_user_error() {
    let db = temp_db();
    let storage = Storage::open(&db).expect("storage");
    let profile = storage
        .save_profile(&normalize_profile(profile_input()).expect("normalized"))
        .expect("saved profile");
    let input = target_input();
    validate_target(&input, &roles()).expect("valid target");
    let first = storage
        .add_target_for_profile(&profile.id, &input)
        .expect("first target");
    assert!(first.active);
    assert_eq!(first.id.len(), 36);
    assert_eq!(&first.id[14..15], "4");
    let error = storage
        .add_target_for_profile(&profile.id, &input)
        .expect_err("duplicate");
    assert_eq!(error.to_string(), DUPLICATE_TARGET);
    drop(storage);
    fs::remove_file(&db).expect("cleanup");
}

#[test]
fn duplicate_non_archived_target_is_rejected_while_another_target_is_active() {
    let db = temp_db();
    let storage = Storage::open(&db).expect("storage");
    let profile = storage
        .save_profile(&normalize_profile(profile_input()).expect("normalized"))
        .expect("saved profile");
    let input = target_input();
    storage
        .add_target_for_profile(&profile.id, &input)
        .expect("first target");
    let mut other = target_input();
    other.primary_sector = Some("healthcare".to_string());
    let second = storage
        .add_target_for_profile(&profile.id, &other)
        .expect("second target");
    storage
        .set_active_target(&second.id)
        .expect("activate second target");
    let error = storage
        .add_target_for_profile(&profile.id, &input)
        .expect_err("duplicate");
    assert_eq!(error.to_string(), DUPLICATE_TARGET);
    drop(storage);
    fs::remove_file(&db).expect("cleanup");
}

#[test]
fn archive_keeps_attempts_and_clears_active_target() {
    let db = temp_db();
    let storage = Storage::open(&db).expect("storage");
    let profile = storage
        .save_profile(&normalize_profile(profile_input()).expect("normalized"))
        .expect("saved profile");
    let target = storage
        .add_target_for_profile(&profile.id, &target_input())
        .expect("target");
    let attempt = storage
        .start_attempt_with_sector(&profile.id, "mission", "1", "1", Some("banking"))
        .expect("attempt");
    storage.archive_target(&target.id).expect("archived");
    assert!(storage.attempt(&attempt.id).is_ok());
    assert!(
        storage
            .list_targets()
            .expect("targets")
            .first()
            .unwrap()
            .archived_at
            .is_some()
    );
    assert!(
        storage
            .get_app_setting("active_target_id")
            .expect("active")
            .is_none()
    );
    assert!(storage.set_active_target(&target.id).is_err());
    drop(storage);
    fs::remove_file(&db).expect("cleanup");
}

#[test]
fn reorder_targets_persists_requested_positions() {
    let db = temp_db();
    let storage = Storage::open(&db).expect("storage");
    let profile = storage
        .save_profile(&normalize_profile(profile_input()).expect("normalized"))
        .expect("saved profile");
    let first = storage
        .add_target_for_profile(&profile.id, &target_input())
        .expect("first target");
    let mut second_input = target_input();
    second_input.primary_sector = Some("healthcare".to_string());
    second_input.target_date = None;
    let second = storage
        .add_target_for_profile(&profile.id, &second_input)
        .expect("second target");
    let reordered = storage
        .reorder_targets(&[second.id.clone(), first.id.clone()])
        .expect("reordered");
    assert_eq!(reordered[0].id, second.id);
    assert_eq!(reordered[0].position, 0);
    assert_eq!(reordered[1].id, first.id);
    assert_eq!(reordered[1].position, 1);
    drop(storage);
    fs::remove_file(&db).expect("cleanup");
}

#[test]
fn target_validation_rejects_invalid_combinations_and_dates() {
    let catalog = roles();
    let mut input = target_input();
    input.primary_sector = None;
    input.secondary_sector = Some("banking".to_string());
    assert!(validate_target(&input, &catalog).is_err());
    input.primary_sector = Some("banking".to_string());
    input.secondary_sector = Some("banking".to_string());
    assert!(validate_target(&input, &catalog).is_err());
    input.secondary_sector = Some("retail".to_string());
    assert!(validate_target(&input, &catalog).is_err());
    input.secondary_sector = None;
    input.experience_band = "advanced".to_string();
    assert!(validate_target(&input, &catalog).is_err());
    assert!(validate_iso_date("2024-02-30").is_err());
    assert!(validate_iso_date("2024-2-03").is_err());
    assert!(validate_iso_date("2024-02-03").is_ok());
}

#[test]
fn profile_validation_enforces_trimmed_name_hours_status_and_color() {
    assert_eq!(
        normalize_profile(profile_input()).unwrap().display_name,
        "Ada"
    );

    let mut empty = profile_input();
    empty.display_name = "   ".to_string();
    assert_eq!(
        normalize_profile(empty).unwrap_err().to_string(),
        "Name must be between 1 and 40 characters."
    );

    let mut long = profile_input();
    long.display_name = "a".repeat(41);
    assert_eq!(
        normalize_profile(long).unwrap_err().to_string(),
        "Name must be between 1 and 40 characters."
    );

    for hours in [0, 41] {
        let mut invalid = profile_input();
        invalid.weekly_hours = hours;
        assert_eq!(
            normalize_profile(invalid).unwrap_err().to_string(),
            "Weekly hours must be between 1 and 40."
        );
    }

    let mut status = profile_input();
    status.status = "unknown".to_string();
    assert_eq!(
        normalize_profile(status).unwrap_err().to_string(),
        "Unknown profile status."
    );

    let mut color = profile_input();
    color.avatar_color = "purple".to_string();
    assert_eq!(
        normalize_profile(color).unwrap_err().to_string(),
        "Unknown avatar color."
    );
}

#[test]
fn targets_allow_zero_one_and_two_sectors() {
    let db = temp_db();
    let storage = Storage::open(&db).expect("storage");
    let profile = storage
        .save_profile(&normalize_profile(profile_input()).expect("normalized"))
        .expect("saved profile");
    let catalog = roles();

    let mut zero = target_input();
    zero.primary_sector = None;
    zero.secondary_sector = None;
    zero.target_date = None;
    validate_target(&zero, &catalog).expect("zero sectors");
    let zero = storage
        .add_target_for_profile(&profile.id, &zero)
        .expect("zero-sector target");

    let mut one = target_input();
    one.secondary_sector = None;
    one.target_date = None;
    validate_target(&one, &catalog).expect("one sector");
    let one = storage
        .add_target_for_profile(&profile.id, &one)
        .expect("one-sector target");

    let mut two = target_input();
    two.secondary_sector = Some("healthcare".to_string());
    two.target_date = None;
    validate_target(&two, &catalog).expect("two sectors");
    let two = storage
        .add_target_for_profile(&profile.id, &two)
        .expect("two-sector target");

    let targets = storage.list_targets().expect("targets");
    assert_eq!(targets.len(), 3);
    assert_eq!(
        targets
            .iter()
            .map(|target| target.id.as_str())
            .collect::<Vec<_>>(),
        vec![zero.id.as_str(), one.id.as_str(), two.id.as_str()]
    );
    assert_eq!(targets[0].primary_sector, None);
    assert_eq!(targets[0].secondary_sector, None);
    assert_eq!(targets[1].primary_sector.as_deref(), Some("banking"));
    assert_eq!(targets[1].secondary_sector, None);
    assert_eq!(targets[2].primary_sector.as_deref(), Some("banking"));
    assert_eq!(targets[2].secondary_sector.as_deref(), Some("healthcare"));
    assert!(targets[0].active);
    assert!(!targets[1].active);
    assert!(!targets[2].active);
    drop(storage);
    fs::remove_file(&db).expect("cleanup");
}

#[test]
fn profile_and_two_targets_survive_reopen_and_active_switching() {
    let db = temp_db();
    let saved_profile = {
        let storage = Storage::open(&db).expect("storage");
        let input = normalize_profile(profile_input()).expect("normalized");
        let profile = storage.save_profile(&input).expect("saved profile");
        storage
            .add_target_for_profile(&profile.id, &target_input())
            .expect("banking target");
        let mut healthcare = target_input();
        healthcare.primary_sector = Some("healthcare".to_string());
        healthcare.secondary_sector = None;
        let healthcare = storage
            .add_target_for_profile(&profile.id, &healthcare)
            .expect("healthcare target");
        storage
            .set_active_target(&healthcare.id)
            .expect("activate healthcare");
        profile
    };

    {
        let reopened = Storage::open(&db).expect("reopened storage");
        assert_eq!(
            reopened.get_profile().expect("profile"),
            Some(saved_profile)
        );
        let targets = reopened.list_targets().expect("targets");
        assert_eq!(targets.len(), 2);
        let active = targets
            .iter()
            .find(|target| target.active)
            .expect("active target");
        assert_eq!(active.primary_sector.as_deref(), Some("healthcare"));
        assert_eq!(
            reopened
                .get_app_setting("active_target_id")
                .expect("setting"),
            Some(active.id.clone())
        );
        let banking = targets
            .iter()
            .find(|target| target.primary_sector.as_deref() == Some("banking"))
            .expect("banking target");
        reopened
            .set_active_target(&banking.id)
            .expect("activate banking");
        assert!(
            reopened
                .target(&banking.id)
                .expect("banking")
                .unwrap()
                .active
        );
        assert!(
            !reopened
                .target(&active.id)
                .expect("healthcare")
                .unwrap()
                .active
        );
        assert_eq!(
            reopened
                .get_app_setting("active_target_id")
                .expect("setting"),
            Some(banking.id.clone())
        );
    }
    fs::remove_file(&db).expect("cleanup");
}

#[test]
fn archive_keeps_attempt_submissions_and_answers() {
    let db = temp_db();
    let storage = Storage::open(&db).expect("storage");
    let profile = storage
        .save_profile(&normalize_profile(profile_input()).expect("normalized"))
        .expect("saved profile");
    let target = storage
        .add_target_for_profile(&profile.id, &target_input())
        .expect("target");
    let attempt = storage
        .start_attempt_with_sector(&profile.id, "mission", "1", "1", Some("banking"))
        .expect("attempt");
    let answer = json!({ "rootCause": "retry-as-new" });
    storage
        .record_submission(&attempt.id, "investigate", &answer, true)
        .expect("submission");
    storage.archive_target(&target.id).expect("archived");
    assert!(storage.attempt(&attempt.id).is_ok());
    assert_eq!(
        storage
            .submission_payload(&attempt.id, "investigate")
            .expect("answer"),
        Some(answer)
    );
    drop(storage);
    fs::remove_file(&db).expect("cleanup");
}

#[test]
fn role_catalog_rejects_skill_weights_that_do_not_total_100() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "assemble-role-weights-{nanos}-{}",
        std::process::id()
    ));
    let roles_dir = root.join("roles");
    fs::create_dir_all(&roles_dir).expect("roles dir");
    fs::write(
        roles_dir.join("catalog.yaml"),
        "families:\n  - id: fixture\n    title: Fixture\n    available: true\nspecializations:\n  - id: fixture.role\n    family_id: fixture\n    title: Fixture role\n    available: true\n    role_file: role.yaml\n",
    )
    .expect("catalog");
    fs::write(
        roles_dir.join("sectors.yaml"),
        "sectors:\n  - id: sector-a\n    title: Sector A\n    available: true\n",
    )
    .expect("sectors");
    fs::write(
        roles_dir.join("role.yaml"),
        "role_id: fixture.role\nfamily: fixture\ntitle: Fixture role\nbands: [entry]\nsectors_with_missions: [sector-a]\nskills:\n  - {id: first, label: First, weight: 30}\n  - {id: second, label: Second, weight: 30}\n  - {id: third, label: Third, weight: 20}\n  - {id: fourth, label: Fourth, weight: 19}\n",
    )
    .expect("role file");
    let error = load(&roles_dir).expect_err("invalid weights");
    assert!(
        error
            .to_string()
            .contains("role skill weights must sum to 100"),
        "unexpected error: {error}"
    );
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn wipe_learner_data_clears_profile_targets_and_settings() {
    let db = temp_db();
    let storage = Storage::open(&db).expect("storage");
    let profile = storage
        .save_profile(&normalize_profile(profile_input()).expect("normalized"))
        .expect("saved profile");
    storage
        .add_target_for_profile(&profile.id, &target_input())
        .expect("target");
    storage
        .set_app_setting("ai.provider", "openai")
        .expect("setting");

    storage.wipe_learner_data().expect("wipe");

    assert!(storage.get_profile().expect("profile").is_none());
    assert!(storage.list_targets().expect("targets").is_empty());
    assert!(
        storage
            .get_app_setting("ai.provider")
            .expect("setting")
            .is_none()
    );
    drop(storage);
    fs::remove_file(&db).expect("cleanup");
}
