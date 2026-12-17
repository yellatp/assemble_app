//! Proves learner work survives storage failure modes: backup/restore, schema
//! migration from every earlier version, interrupted writes, and a corrupt
//! installed pack at launch.

use assemble_core::packs::install::install_bundled_packs;
use assemble_core::packs::load::{load_content_packs, quarantine_corrupt_packs};
use assemble_core::scoring::{CheckResult, MissionScores};
use assemble_core::storage::{
    InstalledPack, PathSelectionRecord, Storage, create_envelope, encode_backup, restore_backup,
};
use rusqlite::Connection;
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_root(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "assemble-recovery-{name}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&path).expect("temp root");
    path
}

fn apply_upto(connection: &Connection, upto: usize) {
    let migrations: [&str; 6] = [
        include_str!("../migrations/0001_init.sql"),
        include_str!("../migrations/0002_pack_delivery.sql"),
        include_str!("../migrations/0003_path_selection.sql"),
        include_str!("../migrations/0004_profile_targets.sql"),
        include_str!("../migrations/0005_attempt_n4.sql"),
        include_str!("../migrations/0006_documents.sql"),
    ];
    for migration in migrations.iter().take(upto) {
        connection
            .execute_batch(migration)
            .expect("migration applies");
    }
}

/// Seeds learner work using only the 0001 schema columns, which are valid at
/// every migration version (later columns have defaults and stay NULL/0).
fn seed_learner_work(connection: &Connection) {
    connection
        .execute(
            "INSERT INTO profile (id, display_name, created_at) VALUES ('p1', 'Learner', 1000)",
            [],
        )
        .expect("profile seed");
    connection
        .execute(
            "INSERT INTO attempt (id, profile_id, mission_id, mission_version, pack_version, sector_id, step, hints_used, started_at, updated_at, completed)
             VALUES ('a1', 'p1', 'm1', '1.0.0', '2.0.0', NULL, 'brief', 0, 10, 20, 0)",
            [],
        )
        .expect("attempt seed");
    connection
        .execute(
            "INSERT INTO submission (attempt_id, step, payload_json, is_scored, created_at)
             VALUES ('a1', 'investigate', '{\"citations\":[],\"root_cause\":\"slow-db\"}', 1, 30)",
            [],
        )
        .expect("submission seed");
    connection
        .execute(
            "INSERT INTO check_result (attempt_id, test_id, passed, output, created_at)
             VALUES ('a1', 't1', 1, 'ok', 40)",
            [],
        )
        .expect("check seed");
    connection
        .execute(
            "INSERT INTO score (attempt_id, dimension, value, self_reviewed, created_at)
             VALUES ('a1', 'thinking', 4.0, 0, 50)",
            [],
        )
        .expect("score seed");
}

fn selection(profile_id: &str) -> PathSelectionRecord {
    PathSelectionRecord {
        profile_id: profile_id.to_owned(),
        family_id: "engineering".to_owned(),
        domain_id: "backend".to_owned(),
        specialization_id: "sde.backend".to_owned(),
        experience_band: "Entry".to_owned(),
        primary_sector: Some("banking".to_owned()),
        secondary_sector: None,
        root_pack: "sde.backend".to_owned(),
        active: true,
    }
}

fn pack() -> InstalledPack {
    InstalledPack {
        pack_id: "sde.backend.core".to_owned(),
        pack_type: "specialization".to_owned(),
        version: "0.1.0".to_owned(),
        sha256: "abc123".to_owned(),
        state: "active".to_owned(),
        installed_at: 1,
    }
}

#[test]
fn full_backup_round_trip_preserves_all_learner_work() {
    let root = temp_root("full-round-trip");
    let source = Storage::open(root.join("source.sqlite3")).expect("source opens");
    let profile_id = source.ensure_profile("Local Learner").expect("profile");
    source
        .set_path_selection(&selection(&profile_id))
        .expect("selection");
    source.set_installed_packs(&[pack()]).expect("packs");
    source.set_catalog_version(7).expect("catalog");
    let attempt = source
        .start_attempt(&profile_id, "m1", "1.0.0", "0.1.0")
        .expect("attempt");
    source
        .save_draft(&attempt.id, "investigate", &json!({"root_cause": "draft"}))
        .expect("draft");
    source
        .record_submission(&attempt.id, "reflect", &json!({"report": "done"}), true)
        .expect("submission");
    source
        .record_checks(
            &attempt.id,
            &[CheckResult {
                test_id: "t1".to_owned(),
                passed: true,
                output: "ok".to_owned(),
            }],
        )
        .expect("checks");
    source.mark_hint(&attempt.id).expect("hint");
    source
        .save_scores_for_submission(
            &attempt.id,
            "reflect",
            &MissionScores {
                thinking: 4.0,
                judgment: 5.0,
                practical: 3.0,
                critical_passed: true,
                passed: true,
            },
        )
        .expect("scores and completion");

    let json = encode_backup(&create_envelope(&source).expect("envelope")).expect("json");

    let clean_root = temp_root("full-round-trip-clean");
    let mut clean = Storage::open(clean_root.join("clean.sqlite3")).expect("clean opens");
    let summary = restore_backup(&mut clean, &json).expect("restore");
    assert_eq!(summary.restored_packs, 1);
    assert!(summary.selected_path);

    // Every learner-work table survived.
    assert_eq!(clean.list_installed_packs().expect("packs"), vec![pack()]);
    assert_eq!(clean.catalog_version().expect("catalog"), Some(7));
    let restored_selection = clean
        .path_selection(&profile_id)
        .expect("selection")
        .expect("selection exists");
    assert_eq!(restored_selection.specialization_id, "sde.backend");

    let attempts = clean.attempts_for_profile(&profile_id).expect("attempts");
    assert_eq!(attempts.len(), 1);
    let restored = &attempts[0];
    assert_eq!(restored.hints_used, 1);
    assert!(restored.assisted);
    assert!(restored.completed);
    assert!(restored.completed_at.is_some());

    let progress = clean.progress(&restored.id).expect("progress");
    assert_eq!(
        progress.drafts.get("investigate"),
        Some(&json!({"root_cause": "draft"}))
    );
    assert_eq!(
        progress.submissions["reflect"].payload,
        json!({"report": "done"})
    );
    assert_eq!(progress.checks.len(), 1);
    assert_eq!(progress.checks[0].test_id, "t1");
    let scores = progress.scores.expect("scores");
    assert_eq!(scores.thinking, 4.0);
    assert!(scores.passed);

    let _ = fs::remove_dir_all(&clean_root);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn migrates_learner_work_from_every_earlier_schema_version() {
    for upto in 1..=5 {
        let root = temp_root(&format!("migrate-v{upto}"));
        let path = root.join("assemble.sqlite3");
        let connection = Connection::open(&path).expect("seed db");
        apply_upto(&connection, upto);
        seed_learner_work(&connection);
        drop(connection);

        let storage = Storage::open(&path).unwrap_or_else(|error| {
            panic!("schema version {upto} should migrate cleanly: {error}")
        });
        let attempts = storage
            .attempts_for_profile("p1")
            .unwrap_or_else(|error| panic!("v{upto} attempts: {error}"));
        assert_eq!(attempts.len(), 1, "version {upto}");
        assert_eq!(attempts[0].mission_id, "m1");
        assert_eq!(attempts[0].mission_version, "1.0.0");

        let submissions = storage
            .submission_records(&attempts[0].id)
            .expect("submissions");
        assert_eq!(submissions.len(), 1, "version {upto}");
        assert_eq!(submissions[0].step, "investigate");
        assert_eq!(
            submissions[0].payload,
            json!({"citations": [], "root_cause": "slow-db"})
        );

        let records = storage.score_records(&attempts[0].id).expect("scores");
        assert_eq!(records.len(), 1, "version {upto}");
        assert_eq!(records[0].dimension, "thinking");
        assert_eq!(records[0].value, 4.0);

        let progress = storage.progress(&attempts[0].id).expect("progress");
        assert_eq!(progress.checks.len(), 1, "version {upto}");
        drop(storage);

        let verify = Connection::open(&path).expect("verify db");
        let latest: i64 = verify
            .query_row("SELECT MAX(version) FROM schema_migration", [], |row| {
                row.get(0)
            })
            .expect("latest version");
        assert_eq!(latest, 6, "version {upto}");
        let assisted_column: i64 = verify
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('attempt') WHERE name = 'assisted'",
                [],
                |row| row.get(0),
            )
            .expect("assisted column");
        assert_eq!(assisted_column, 1, "version {upto}");
        let documents_table: i64 = verify
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'document'",
                [],
                |row| row.get(0),
            )
            .expect("documents table");
        assert_eq!(documents_table, 1, "version {upto}");
        drop(verify);
        let _ = fs::remove_dir_all(&root);
    }
}

#[test]
fn path_selection_migrates_to_a_target_from_v3() {
    let root = temp_root("selection-migrate");
    let path = root.join("assemble.sqlite3");
    let connection = Connection::open(&path).expect("seed db");
    apply_upto(&connection, 3);
    connection
        .execute(
            "INSERT INTO profile (id, display_name, created_at) VALUES ('p1', 'Learner', 1000)",
            [],
        )
        .expect("profile");
    connection
        .execute(
            "INSERT INTO selection (profile_id, specialization_id, experience_band, primary_sector, secondary_sector, active, family_id, domain_id, root_pack)
             VALUES ('p1', 'sde.backend', 'entry', 'banking', NULL, 1, 'engineering', 'backend', 'sde.backend')",
            [],
        )
        .expect("selection");
    drop(connection);

    let storage = Storage::open(&path).expect("migrates");
    let targets = storage.list_targets().expect("targets");
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].specialization_id, "sde.backend");
    let migrated = storage
        .path_selection("p1")
        .expect("selection")
        .expect("selection exists");
    assert_eq!(migrated.specialization_id, "sde.backend");
    assert_eq!(migrated.primary_sector.as_deref(), Some("banking"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn interrupted_restore_rolls_back_to_previous_state() {
    let source_root = temp_root("restore-interrupt-source");
    let source = Storage::open(source_root.join("source.sqlite3")).expect("source");
    let source_profile = source
        .ensure_profile("Source Learner")
        .expect("source profile");
    let source_attempt = source
        .start_attempt(&source_profile, "src.mission", "1.0.0", "1.0.0")
        .expect("source attempt");
    source
        .record_submission(
            &source_attempt.id,
            "reflect",
            &json!({"report": "src"}),
            true,
        )
        .expect("source submission");
    let json = encode_backup(&create_envelope(&source).expect("envelope")).expect("json");

    let clean_root = temp_root("restore-interrupt-clean");
    let clean_path = clean_root.join("clean.sqlite3");
    let mut clean = Storage::open(&clean_path).expect("clean");
    let clean_profile = clean
        .ensure_profile("Before Learner")
        .expect("clean profile");
    let clean_attempt = clean
        .start_attempt(&clean_profile, "before.mission", "1.0.0", "1.0.0")
        .expect("clean attempt");
    clean
        .record_submission(
            &clean_attempt.id,
            "reflect",
            &json!({"report": "before"}),
            true,
        )
        .expect("clean submission");

    // Abort the restore mid-way through the attempt copy.
    let raw = Connection::open(&clean_path).expect("trigger connection");
    raw.execute_batch(
        "CREATE TRIGGER block_restore BEFORE INSERT ON attempt
         BEGIN SELECT RAISE(ABORT, 'interrupted restore'); END;",
    )
    .expect("blocking trigger");
    drop(raw);

    assert!(restore_backup(&mut clean, &json).is_err());

    let raw = Connection::open(&clean_path).expect("cleanup connection");
    raw.execute_batch("DROP TRIGGER block_restore")
        .expect("drop trigger");
    drop(raw);

    // The previous state is intact; nothing from the source leaked in.
    let attempts = clean
        .attempts_for_profile(&clean_profile)
        .expect("clean attempts");
    assert_eq!(attempts.len(), 1);
    assert_eq!(attempts[0].mission_id, "before.mission");
    assert!(clean.attempt(&source_attempt.id).is_err());
    assert!(
        clean
            .attempts_for_profile(&source_profile)
            .expect("no source")
            .is_empty()
    );
    let submissions = clean
        .submission_records(&clean_attempt.id)
        .expect("clean submissions");
    assert_eq!(submissions[0].payload, json!({"report": "before"}));

    let _ = fs::remove_dir_all(&clean_root);
    let _ = fs::remove_dir_all(&source_root);
}

#[test]
fn corrupt_pack_is_quarantined_and_valid_packs_still_load() {
    let packs_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assemble-packs");
    if !packs_root.is_dir() {
        return; // content repo not present in this checkout
    }
    let suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let db = std::env::temp_dir().join(format!("assemble-corrupt-{suffix}.db"));
    let app_data = std::env::temp_dir().join(format!("assemble-corrupt-data-{suffix}"));
    let _ = fs::remove_file(&db);
    let _ = fs::remove_dir_all(&app_data);

    let storage = Storage::open(&db).expect("storage");
    let ids = vec![
        "analytics.data-analyst".to_string(),
        "ai.ml-engineer".to_string(),
        "data-science.data-scientist".to_string(),
        "general".to_string(),
    ];
    install_bundled_packs(&storage, &app_data, &packs_root, &ids).expect("install");

    let active = app_data.join("packs").join("active");
    let corrupt = active.join("analytics.data-analyst-1.0.0");
    assert!(corrupt.is_dir());
    fs::write(corrupt.join("pack.yaml"), "this: [is not a valid pack\n").expect("corrupt");

    let quarantined = quarantine_corrupt_packs(&active);
    assert_eq!(
        quarantined,
        vec!["analytics.data-analyst-1.0.0".to_string()]
    );
    assert!(!corrupt.exists());

    // The remaining packs still load and the corrupted one is gone.
    let bundles = load_content_packs(&active).expect("valid packs still load");
    assert!(
        !bundles
            .iter()
            .any(|bundle| bundle.pack.id == "analytics.data-analyst"),
        "corrupt pack must not load"
    );
    assert!(
        bundles
            .iter()
            .any(|bundle| bundle.pack.id == "ai.ml-engineer"),
        "valid packs still load"
    );

    drop(storage);
    let _ = fs::remove_file(&db);
    let _ = fs::remove_dir_all(&app_data);
}

#[test]
fn incomplete_attempt_survives_a_crash_and_resumes() {
    let root = temp_root("crash-resume");
    let path = root.join("assemble.sqlite3");
    let (profile_id, attempt_id) = {
        let storage = Storage::open(&path).expect("storage");
        let profile_id = storage.ensure_profile("Learner").expect("profile");
        let attempt = storage
            .start_attempt(&profile_id, "crash.mission", "1.0.0", "2.0.0")
            .expect("attempt");
        storage
            .save_draft(&attempt.id, "investigate", &json!({"root_cause": "draft"}))
            .expect("draft");
        storage
            .record_submission(&attempt.id, "build", &json!({"code": "x = 1"}), false)
            .expect("submission");
        (profile_id, attempt.id)
    }; // dropping the storage simulates a crash with no clean shutdown

    let reopened = Storage::open(&path).expect("reopens after crash");
    let resumed = reopened
        .resume_attempt_for(&profile_id, "crash.mission", "1.0.0", "2.0.0", None)
        .expect("resume query")
        .expect("attempt is resumable");
    assert_eq!(resumed.id, attempt_id);
    assert!(!resumed.completed);

    let progress = reopened.progress(&attempt_id).expect("progress");
    assert_eq!(
        progress.drafts.get("investigate"),
        Some(&json!({"root_cause": "draft"}))
    );
    assert_eq!(
        progress.submissions["build"].payload,
        json!({"code": "x = 1"})
    );
    let _ = fs::remove_dir_all(&root);
}
