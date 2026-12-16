use assemble_core::packs::load::{MissionDocument, load_starter_pack};
use assemble_core::packs::view::{evidence_request_view, hints_text};
use assemble_core::profile_targets::TargetInput;
use assemble_core::scoring::MissionScores;
use assemble_core::storage::{
    Attempt, BackupDatabase, BackupEnvelope, Storage, create_envelope, encode_backup,
    restore_backup,
};
use rusqlite::Connection;
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

struct TempRoot(PathBuf);

impl TempRoot {
    fn new(name: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("assemble-n4-{name}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&path).expect("temp root");
        Self(path)
    }

    fn database(&self) -> PathBuf {
        self.0.join("assemble.sqlite3")
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn open_storage(name: &str) -> (TempRoot, Storage) {
    let root = TempRoot::new(name);
    let storage = Storage::open(root.database()).expect("storage opens");
    (root, storage)
}

fn starter_mission() -> MissionDocument {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../starter-pack");
    load_starter_pack(root).expect("starter pack loads").mission
}

fn start(
    storage: &Storage,
    profile_id: &str,
    mission_id: &str,
    mission_version: &str,
    sector_id: Option<&str>,
) -> Attempt {
    let mut mission = starter_mission();
    mission.id = mission_id.to_string();
    mission.version = mission_version.to_string();
    storage
        .start_attempt_for_mission(profile_id, &mission, "7.8.9", sector_id)
        .expect("attempt starts")
}

fn scores(passed: bool) -> MissionScores {
    MissionScores {
        thinking: if passed { 60.0 } else { 59.0 },
        judgment: 60.0,
        practical: 60.0,
        critical_passed: true,
        passed,
    }
}

fn assert_iso_timestamp(timestamp: &str) {
    assert_eq!(timestamp.len(), 20);
    assert_eq!(&timestamp[4..5], "-");
    assert_eq!(&timestamp[10..11], "T");
    assert!(timestamp.ends_with('Z'));
}

fn create_legacy_database(path: &Path) {
    let connection = Connection::open(path).expect("legacy database opens");
    for migration in [
        include_str!("../migrations/0001_init.sql"),
        include_str!("../migrations/0002_pack_delivery.sql"),
        include_str!("../migrations/0003_path_selection.sql"),
        include_str!("../migrations/0004_profile_targets.sql"),
    ] {
        connection
            .execute_batch(migration)
            .expect("legacy migration applies");
    }
    connection
        .execute(
            "INSERT INTO profile (id, display_name, created_at, status, avatar_color, weekly_hours, updated_at)
             VALUES ('legacy-profile', 'Legacy Learner', '2026-01-01T00:00:00Z', 'student', 'orange', 4, NULL)",
            [],
        )
        .expect("legacy profile");
    for (id, hints_used) in [("legacy-assisted", 2), ("legacy-unassisted", 0)] {
        connection
            .execute(
                "INSERT INTO attempt (id, profile_id, mission_id, mission_version, pack_version, sector_id, step, hints_used, started_at, updated_at, completed)
                 VALUES (?1, 'legacy-profile', 'legacy.mission', '1.0.0', '2.0.0', NULL, 'brief', ?2, 10, 20, 0)",
                rusqlite::params![id, hints_used],
            )
            .expect("legacy attempt");
    }
}

fn base64_encode(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::new();
    for chunk in data.chunks(3) {
        let value = (u32::from(chunk[0]) << 16)
            | (u32::from(chunk.get(1).copied().unwrap_or(0)) << 8)
            | u32::from(chunk.get(2).copied().unwrap_or(0));
        output.push(ALPHABET[((value >> 18) & 63) as usize] as char);
        output.push(ALPHABET[((value >> 12) & 63) as usize] as char);
        output.push(if chunk.len() > 1 {
            ALPHABET[((value >> 6) & 63) as usize] as char
        } else {
            '='
        });
        output.push(if chunk.len() > 2 {
            ALPHABET[(value & 63) as usize] as char
        } else {
            '='
        });
    }
    output
}

#[test]
fn migration_backfills_assistance_and_is_idempotent() {
    let root = TempRoot::new("migration");
    let path = root.database();
    create_legacy_database(&path);

    {
        let storage = Storage::open(&path).expect("N4 migration opens");
        let assisted = storage
            .attempt("legacy-assisted")
            .expect("assisted attempt");
        assert_eq!(assisted.hints_used, 2);
        assert!(assisted.assisted);
        assert_eq!(assisted.specialization_id, None);
        assert_eq!(assisted.experience_band, None);
        assert_eq!(assisted.completed_at, None);
        assert_eq!(assisted.mission_version, "1.0.0");
        assert_eq!(assisted.pack_version, "2.0.0");
        assert!(
            !storage
                .attempt("legacy-unassisted")
                .expect("unassisted attempt")
                .assisted
        );
    }

    let storage = Storage::open(&path).expect("migration reopen is idempotent");
    assert!(
        storage
            .attempt("legacy-assisted")
            .expect("attempt")
            .assisted
    );
    let connection = Connection::open(&path).expect("schema check");
    let migration_count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM schema_migration WHERE version = 5",
            [],
            |row| row.get(0),
        )
        .expect("migration version");
    assert_eq!(migration_count, 1);
}

#[test]
fn repeated_start_resumes_and_sector_attempts_remain_distinct() {
    let (root, storage) = open_storage("resume");
    let profile_id = storage.ensure_profile("N4 Learner").expect("profile");
    let first = start(
        &storage,
        &profile_id,
        "shared.mission",
        "1.0.0",
        Some("alpha"),
    );
    assert_eq!(first.specialization_id.as_deref(), Some("sde.backend"));
    assert_eq!(first.experience_band.as_deref(), Some("entry"));
    assert_eq!(first.pack_version, "7.8.9");
    assert!(!first.assisted);
    assert_eq!(first.completed_at, None);

    let repeated = start(
        &storage,
        &profile_id,
        "shared.mission",
        "1.0.0",
        Some("alpha"),
    );
    assert_eq!(repeated.id, first.id);
    let other_sector = start(
        &storage,
        &profile_id,
        "shared.mission",
        "1.0.0",
        Some("beta"),
    );
    assert_ne!(other_sector.id, first.id);
    assert_eq!(
        storage
            .attempts_for_profile(&profile_id)
            .expect("attempts")
            .len(),
        2
    );
    drop(storage);

    let reopened = Storage::open(root.database()).expect("storage reopens");
    let resumed = reopened
        .resume_attempt_for(
            &profile_id,
            "shared.mission",
            "1.0.0",
            "7.8.9",
            Some("alpha"),
        )
        .expect("resume query")
        .expect("open attempt");
    assert_eq!(resumed.id, first.id);
    assert_eq!(resumed.pack_version, "7.8.9");
    assert_eq!(resumed.specialization_id.as_deref(), Some("sde.backend"));
}

#[test]
fn prior_reveals_assist_new_attempts_across_sector_and_version_only() {
    let (_root, storage) = open_storage("prior-reveals");
    let profile_id = storage.ensure_profile("N4 Learner").expect("profile");
    let first = start(
        &storage,
        &profile_id,
        "shared.mission",
        "1.0.0",
        Some("alpha"),
    );
    storage
        .record_submission(
            &first.id,
            "investigate",
            &json!({"citations": [], "root_cause": "slow-db"}),
            true,
        )
        .expect("first reveal");
    assert!(!storage.attempt(&first.id).expect("first attempt").assisted);

    let resumed = start(
        &storage,
        &profile_id,
        "shared.mission",
        "1.0.0",
        Some("alpha"),
    );
    assert_eq!(resumed.id, first.id);
    assert!(!resumed.assisted);

    let other_sector = start(
        &storage,
        &profile_id,
        "shared.mission",
        "1.0.0",
        Some("beta"),
    );
    assert_ne!(other_sector.id, first.id);
    assert!(other_sector.assisted);
    let other_version = start(
        &storage,
        &profile_id,
        "shared.mission",
        "2.0.0",
        Some("alpha"),
    );
    assert_ne!(other_version.id, first.id);
    assert!(other_version.assisted);
    assert!(
        !storage
            .attempt(&first.id)
            .expect("first remains unchanged")
            .assisted
    );

    storage
        .add_target_for_profile(
            "other-profile",
            &TargetInput {
                specialization_id: "other.role".to_string(),
                experience_band: "entry".to_string(),
                primary_sector: None,
                secondary_sector: None,
                target_date: None,
            },
        )
        .expect("other profile");
    let other_profile = start(
        &storage,
        "other-profile",
        "shared.mission",
        "1.0.0",
        Some("alpha"),
    );
    assert!(!other_profile.assisted);
    let other_mission = start(
        &storage,
        &profile_id,
        "other.mission",
        "1.0.0",
        Some("alpha"),
    );
    assert!(!other_mission.assisted);
}

#[test]
fn drafts_build_verify_and_evidence_do_not_count_as_prior_reveals() {
    let (_root, storage) = open_storage("non-reveals");
    let profile_id = storage.ensure_profile("N4 Learner").expect("profile");
    let first = start(&storage, &profile_id, "clean.mission", "1.0.0", None);
    storage
        .save_draft(&first.id, "investigate", &json!({"root_cause": "draft"}))
        .expect("draft");
    for step in ["build", "verify"] {
        storage
            .record_submission(&first.id, step, &json!({"work": step}), false)
            .expect("unscored work");
    }
    storage
        .record_evidence_request(&first.id, "gateway-log")
        .expect("evidence");
    storage.set_completed(&first.id).expect("close first");

    let second = start(&storage, &profile_id, "clean.mission", "1.0.0", None);
    assert_ne!(second.id, first.id);
    assert!(!second.assisted);
    assert_eq!(second.hints_used, 0);
}

#[test]
fn hints_and_reveal_repeats_update_assistance_but_reflect_repeats_do_not() {
    let (_root, storage) = open_storage("assistance-matrix");
    let profile_id = storage.ensure_profile("N4 Learner").expect("profile");
    let hinted = start(&storage, &profile_id, "hinted.mission", "1.0.0", None);
    storage.mark_hint(&hinted.id).expect("hint delivered");
    storage
        .mark_hint(&hinted.id)
        .expect("another hint delivered");
    let hinted = storage.attempt(&hinted.id).expect("hinted attempt");
    assert_eq!(hinted.hints_used, 2);
    assert!(hinted.assisted);

    for step in ["investigate", "decide", "defend"] {
        let attempt = start(
            &storage,
            &profile_id,
            &format!("repeat.{step}"),
            "1.0.0",
            None,
        );
        storage
            .record_submission(&attempt.id, step, &json!({"submission": 1}), true)
            .expect("first scored submission");
        assert!(!storage.attempt(&attempt.id).expect("first state").assisted);
        assert!(
            !storage
                .record_submission(&attempt.id, step, &json!({"submission": 2}), true)
                .expect("repeat submission")
        );
        let updated = storage.attempt(&attempt.id).expect("repeat state");
        assert_eq!(updated.hints_used, 1);
        assert!(updated.assisted);
    }

    let reflected = start(&storage, &profile_id, "repeat.reflect", "1.0.0", None);
    storage
        .record_submission(&reflected.id, "reflect", &json!({"report": "first"}), true)
        .expect("first reflect");
    assert!(
        !storage
            .record_submission(&reflected.id, "reflect", &json!({"report": "repeat"}), true)
            .expect("repeat reflect")
    );
    let reflected = storage.attempt(&reflected.id).expect("reflect state");
    assert_eq!(reflected.hints_used, 0);
    assert!(!reflected.assisted);
}

#[test]
fn evidence_uses_canonical_path_and_survives_progress_reopen() {
    let (root, storage) = open_storage("evidence");
    let profile_id = storage.ensure_profile("N4 Learner").expect("profile");
    let attempt = start(&storage, &profile_id, "starter.tutorial", "1.0.0", None);
    storage
        .record_evidence_request(&attempt.id, "gateway-log")
        .expect("evidence request");
    let attempt_id = attempt.id;
    drop(storage);

    let bundle =
        load_starter_pack(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../starter-pack"))
            .expect("starter bundle");
    let evidence = evidence_request_view(&bundle, "gateway-log").expect("evidence view");
    assert_eq!(evidence.path, "logs/gateway.log");
    assert_eq!(
        evidence.content,
        bundle.file("logs/gateway.log").expect("log")
    );
    let serialized = serde_json::to_value(&evidence).expect("evidence JSON");
    assert_eq!(
        serialized,
        json!({"path": "logs/gateway.log", "content": evidence.content})
    );

    let reopened = Storage::open(root.database()).expect("storage reopens");
    let progress = reopened.progress(&attempt_id).expect("progress");
    let record = progress
        .submissions
        .get("evidence:gateway-log")
        .expect("evidence submission survives");
    assert_eq!(record.payload, json!(true));
    assert!(!record.is_scored);
    let progress_json = serde_json::to_string(&progress).expect("progress JSON");
    assert!(!progress_json.contains("accepted_citations"));
    assert!(!progress_json.contains("reference_answer"));
}

#[test]
fn missing_or_empty_static_hints_have_no_delivery() {
    let mut bundle =
        load_starter_pack(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../starter-pack"))
            .expect("starter bundle");
    let hints_path = bundle.mission.hints.clone();
    bundle.files.retain(|file| file.path != hints_path);
    assert!(hints_text(&bundle).is_none());

    bundle.files.push(assemble_core::packs::load::BundleFile {
        path: hints_path,
        content: "  \n\t".to_string(),
    });
    assert!(hints_text(&bundle).is_none());
}

#[test]
fn reflect_completes_pass_and_not_yet_with_iso_timestamps() {
    let (_root, storage) = open_storage("reflect-completion");
    let profile_id = storage.ensure_profile("N4 Learner").expect("profile");
    for (mission_id, passed) in [("passed.mission", true), ("not-yet.mission", false)] {
        let attempt = start(&storage, &profile_id, mission_id, "1.0.0", None);
        storage
            .record_submission(&attempt.id, "reflect", &json!({"report": "done"}), true)
            .expect("reflect submission");
        storage
            .save_scores_for_submission(&attempt.id, "reflect", &scores(passed))
            .expect("reflect scores and completion");
        let completed = storage.attempt(&attempt.id).expect("completed attempt");
        assert!(completed.completed);
        assert_eq!(completed.step, "reflect");
        assert_iso_timestamp(completed.completed_at.as_deref().expect("timestamp"));
        assert_eq!(
            storage
                .scores(&attempt.id)
                .expect("scores")
                .expect("saved")
                .passed,
            passed
        );
    }
}

#[test]
fn defend_recompute_after_reflect_payload_never_completes() {
    let (_root, storage) = open_storage("defend-recompute");
    let profile_id = storage.ensure_profile("N4 Learner").expect("profile");
    let attempt = start(&storage, &profile_id, "recompute.mission", "1.0.0", None);
    storage
        .record_submission(&attempt.id, "reflect", &json!({"report": "legacy"}), true)
        .expect("existing reflect");
    storage
        .record_submission(&attempt.id, "defend", &json!({"answers": []}), true)
        .expect("defend submission");
    storage
        .save_scores_for_submission(&attempt.id, "defend", &scores(true))
        .expect("defend recompute");
    let recomputed = storage.attempt(&attempt.id).expect("attempt");
    assert!(!recomputed.completed);
    assert_eq!(recomputed.completed_at, None);
    assert!(storage.scores(&attempt.id).expect("scores").is_some());
}

#[test]
fn reflect_score_save_and_completion_are_atomic_and_ordered() {
    let (root, storage) = open_storage("atomic-completion");
    let profile_id = storage.ensure_profile("N4 Learner").expect("profile");
    let attempt = start(&storage, &profile_id, "atomic.mission", "1.0.0", None);
    storage
        .record_submission(&attempt.id, "reflect", &json!({"report": "atomic"}), true)
        .expect("reflect submission");
    let raw = Connection::open(root.database()).expect("trigger connection");
    raw.execute_batch(
        "CREATE TRIGGER block_n4_completion BEFORE UPDATE OF completed_at ON attempt
         BEGIN SELECT RAISE(ABORT, 'forced completion failure'); END;",
    )
    .expect("blocking trigger");
    drop(raw);

    assert!(
        storage
            .save_scores_for_submission(&attempt.id, "reflect", &scores(true))
            .is_err()
    );
    assert!(
        storage
            .scores(&attempt.id)
            .expect("scores rollback")
            .is_none()
    );
    let rolled_back = storage.attempt(&attempt.id).expect("attempt rollback");
    assert!(!rolled_back.completed);
    assert_eq!(rolled_back.completed_at, None);

    let raw = Connection::open(root.database()).expect("trigger connection");
    raw.execute_batch(
        "DROP TRIGGER block_n4_completion;
         CREATE TRIGGER require_n4_scores BEFORE UPDATE OF completed_at ON attempt
         WHEN (SELECT COUNT(*) FROM score WHERE attempt_id = NEW.id) <> 5
         BEGIN SELECT RAISE(ABORT, 'scores were not written first'); END;",
    )
    .expect("ordering trigger");
    drop(raw);
    storage
        .save_scores_for_submission(&attempt.id, "reflect", &scores(false))
        .expect("ordered completion");
    assert!(storage.attempt(&attempt.id).expect("completed").completed);
}

#[test]
fn completion_timestamp_is_not_overwritten_by_reflect_or_recompute() {
    let (root, storage) = open_storage("timestamp-preservation");
    let profile_id = storage.ensure_profile("N4 Learner").expect("profile");
    let attempt = start(&storage, &profile_id, "timestamp.mission", "1.0.0", None);
    storage
        .record_submission(
            &attempt.id,
            "reflect",
            &json!({"report": "timestamp"}),
            true,
        )
        .expect("reflect submission");
    storage
        .save_scores_for_submission(&attempt.id, "reflect", &scores(true))
        .expect("initial completion");
    let raw = Connection::open(root.database()).expect("timestamp connection");
    raw.execute(
        "UPDATE attempt SET completed_at = '2000-01-02T03:04:05Z' WHERE id = ?1",
        [&attempt.id],
    )
    .expect("sentinel timestamp");
    drop(raw);

    storage
        .save_scores_for_submission(&attempt.id, "reflect", &scores(false))
        .expect("repeat reflect");
    storage
        .save_scores_for_submission(&attempt.id, "defend", &scores(true))
        .expect("defend recompute");
    assert_eq!(
        storage
            .attempt(&attempt.id)
            .expect("attempt")
            .completed_at
            .as_deref(),
        Some("2000-01-02T03:04:05Z")
    );
}

#[test]
fn pre_n4_backup_restores_with_safe_assistance_defaults() {
    let root = TempRoot::new("legacy-backup");
    let legacy_path = root.0.join("legacy.sqlite3");
    create_legacy_database(&legacy_path);
    let bytes = fs::read(&legacy_path).expect("legacy bytes");
    let envelope = BackupEnvelope {
        format: "assemble.backup".to_string(),
        version: 1,
        created_at: 0,
        selected_path: None,
        installed_packs: Vec::new(),
        database: BackupDatabase {
            encoding: "base64".to_string(),
            media_type: "application/vnd.sqlite3".to_string(),
            bytes: base64_encode(&bytes),
        },
    };
    let json = encode_backup(&envelope).expect("legacy backup JSON");
    let (_clean_root, mut clean) = open_storage("legacy-backup-clean");
    restore_backup(&mut clean, &json).expect("legacy backup restores");

    let assisted = clean.attempt("legacy-assisted").expect("restored attempt");
    assert_eq!(assisted.hints_used, 2);
    assert!(assisted.assisted);
    assert_eq!(assisted.specialization_id, None);
    assert_eq!(assisted.experience_band, None);
    assert_eq!(assisted.completed_at, None);
    assert!(
        !clean
            .attempt("legacy-unassisted")
            .expect("unassisted restore")
            .assisted
    );
}

#[test]
fn n4_backup_round_trip_preserves_attempt_metadata_and_completion() {
    let (_source_root, source) = open_storage("n4-backup-source");
    let profile_id = source.ensure_profile("N4 Learner").expect("profile");
    let attempt = start(
        &source,
        &profile_id,
        "backup.mission",
        "3.0.0",
        Some("alpha"),
    );
    source.mark_hint(&attempt.id).expect("hint");
    source
        .record_submission(&attempt.id, "reflect", &json!({"report": "backup"}), true)
        .expect("reflect submission");
    source
        .save_scores_for_submission(&attempt.id, "reflect", &scores(false))
        .expect("completion");
    let expected = source.attempt(&attempt.id).expect("expected attempt");
    let json = encode_backup(&create_envelope(&source).expect("backup envelope")).expect("JSON");

    let (_clean_root, mut clean) = open_storage("n4-backup-clean");
    restore_backup(&mut clean, &json).expect("N4 backup restores");
    let restored = clean.attempt(&attempt.id).expect("restored attempt");
    assert_eq!(restored, expected);
    assert!(restored.assisted);
    assert!(restored.completed);
    assert!(restored.completed_at.is_some());
}
