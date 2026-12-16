use assemble_core::packs::load::load_starter_pack;
use assemble_core::packs::view::{evidence_request_file, mission_view, reveal_for_step};
use assemble_core::scoring::{CheckResult, MissionScores};
use assemble_core::storage::Storage;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn starter_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../starter-pack")
}

#[test]
fn starter_pack_loads_all_required_files() {
    let bundle = load_starter_pack(starter_root()).expect("starter pack must load");
    assert_eq!(bundle.pack.id, "starter");
    assert_eq!(bundle.mission.id, "starter.tutorial");
    assert_eq!(bundle.mission.build.tests.len(), 3);
    assert!(bundle.file("src/service.py").is_some());
    assert!(bundle.file("solution/src/service.py").is_some());
    assert!(bundle.file("logs/gateway.log").is_some());
    assert!(evidence_request_file(&bundle, "gateway-log").is_some());
}

#[test]
fn webview_view_hides_answer_key_and_reference() {
    let bundle = load_starter_pack(starter_root()).expect("starter pack must load");
    let typed_view = mission_view(&bundle);
    assert_eq!(typed_view.mission_key, "starter.tutorial|1.0.0|");
    let view = serde_json::to_string(&typed_view).expect("view serializes");
    assert!(!view.contains("\"correct\":true"));
    assert!(!view.contains("\"points\":100"));
    assert!(!view.contains("The retry was processed as a new transfer"));
    assert!(!view.contains("solution/src/service.py"));

    let investigate =
        serde_json::to_string(&reveal_for_step(&bundle, "investigate")).expect("reveal serializes");
    assert!(investigate.contains("\"correct\":true"));
    let defend =
        serde_json::to_string(&reveal_for_step(&bundle, "defend")).expect("reveal serializes");
    assert!(defend.contains("The retry was processed as a new transfer"));
}

#[test]
fn attempt_survives_reopen() {
    let path = std::env::temp_dir().join(format!(
        "assemble-phase4-{}-{}.db",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let _ = std::fs::remove_file(&path);

    let attempt_id = {
        let storage = Storage::open(&path).expect("storage opens");
        let profile_id = storage
            .ensure_profile("Test Learner")
            .expect("profile created");
        let attempt = storage
            .start_attempt(&profile_id, "starter.tutorial", "1.0.0", "1.0.0")
            .expect("attempt created");
        storage
            .record_submission(
                &attempt.id,
                "investigate",
                &serde_json::json!({"citations": ["logs/api.log:3"], "root_cause": "retry-as-new"}),
                true,
            )
            .expect("submission recorded");
        storage
            .record_checks(
                &attempt.id,
                &[CheckResult {
                    test_id: "retry-single-write".to_string(),
                    passed: true,
                    output: "passed".to_string(),
                }],
            )
            .expect("checks recorded");
        storage
            .save_scores(
                &attempt.id,
                &MissionScores {
                    thinking: 75.0,
                    judgment: 80.0,
                    practical: 100.0,
                    critical_passed: true,
                    passed: true,
                },
            )
            .expect("scores saved");
        attempt.id
    };

    let storage = Storage::open(&path).expect("storage reopens");
    let progress = storage.progress(&attempt_id).expect("progress loads");
    assert_eq!(progress.attempt.mission_id, "starter.tutorial");
    assert!(
        progress
            .submissions
            .get("investigate")
            .and_then(|record| record.payload.as_object())
            .is_some()
    );
    assert_eq!(progress.checks.len(), 1);
    assert_eq!(progress.scores.expect("scores load").thinking, 75.0);

    let resumed = storage
        .resume_attempt("profile-0")
        .expect("resume query succeeds");
    assert!(resumed.is_none());
    let _ = std::fs::remove_file(&path);
}

#[test]
fn repeat_scored_submission_is_hinted() {
    let path = std::env::temp_dir().join(format!(
        "assemble-phase4-repeat-{}-{}.db",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let _ = std::fs::remove_file(&path);
    let storage = Storage::open(&path).expect("storage opens");
    let profile_id = storage
        .ensure_profile("Test Learner")
        .expect("profile created");
    let attempt = storage
        .start_attempt(&profile_id, "starter.tutorial", "1.0.0", "1.0.0")
        .expect("attempt created");
    let payload = Value::String("first".to_string());
    assert!(
        storage
            .record_submission(&attempt.id, "investigate", &payload, true)
            .expect("first submission")
    );
    assert!(
        !storage
            .record_submission(
                &attempt.id,
                "investigate",
                &Value::String("second".to_string()),
                true
            )
            .expect("repeat submission")
    );
    let updated = storage.attempt(&attempt.id).expect("attempt reloads");
    assert_eq!(updated.hints_used, 1);
    let _ = std::fs::remove_file(&path);
}
