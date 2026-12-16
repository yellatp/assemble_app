use assemble_core::config::{self, AppConfig};
use assemble_core::diagnostics;
use assemble_core::passport;
use assemble_core::scoring::{CheckResult, MissionScores};
use assemble_core::storage::{
    BackupEnvelope, InstalledPack, PathSelectionRecord, Storage, create_envelope, encode_backup,
    restore_backup,
};
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const APP_CONFIG: &str = r#"
name: Assemble
bundleIdentifier: dev.assemble.desktop
maxSectors: 1
catalogUrl: https://example.invalid/assemble/catalog.json
catalogPublicKey: REPLACE_ME
fixedInstall:
  rootPack: sde.backend
  band: Entry
  sectors: [banking, healthcare]
"#;

fn temp_root(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "assemble-phase8-{name}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&path).expect("temp root");
    path
}

fn selection(profile_id: &str) -> PathSelectionRecord {
    PathSelectionRecord {
        profile_id: profile_id.to_owned(),
        family_id: "engineering".to_owned(),
        domain_id: "backend".to_owned(),
        specialization_id: "sde.backend".to_owned(),
        experience_band: "Entry".to_owned(),
        primary_sector: Some("banking".to_owned()),
        secondary_sector: Some("healthcare".to_owned()),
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

fn seed(storage: &Storage) -> String {
    let profile_id = storage.ensure_profile("Local Learner").expect("profile");
    storage
        .set_path_selection(&selection(&profile_id))
        .expect("selection");
    storage
        .set_installed_packs(&[pack()])
        .expect("installed packs");
    storage.set_catalog_version(7).expect("catalog version");
    let attempt = storage
        .start_attempt(&profile_id, "m1", "1.0.0", "0.1.0")
        .expect("attempt");
    storage
        .record_submission(
            &attempt.id,
            "reflect",
            &json!({"report": "I checked the cause"}),
            false,
        )
        .expect("submission");
    storage
        .record_checks(
            &attempt.id,
            &[CheckResult {
                test_id: "t1".to_owned(),
                passed: true,
                output: "ok".to_owned(),
            }],
        )
        .expect("checks");
    storage
        .save_scores(
            &attempt.id,
            &MissionScores {
                thinking: 4.0,
                judgment: 5.0,
                practical: 3.0,
                critical_passed: true,
                passed: true,
            },
        )
        .expect("scores");
    storage.mark_hint(&attempt.id).expect("hint");
    storage.set_completed(&attempt.id).expect("complete");
    profile_id
}

#[test]
fn passport_renders_scores_and_printable_html() {
    let root = temp_root("passport");
    let storage = Storage::open(root.join("assemble.sqlite3")).expect("storage opens");
    seed(&storage);
    let view = passport::build(&storage).expect("passport builds");
    assert_eq!(view.attempts.len(), 1);
    assert_eq!(view.total_hints_used, 1);
    assert_eq!(view.self_reviewed_checkpoints, 1);
    assert_eq!(view.installed_packs.len(), 1);
    assert!(view.selected_path.is_some());
    let html = passport::render_html(&view).expect("html renders");
    assert!(html.contains("<h1>Assemble evidence passport</h1>"));
    assert!(html.contains("@media print"));
    assert!(html.contains("self-reviewed"));
    assert!(html.contains("I checked the cause"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn backup_restores_into_a_clean_profile() {
    let root = temp_root("backup-source");
    let source = Storage::open(root.join("source.sqlite3")).expect("source opens");
    let profile_id = seed(&source);
    let envelope = create_envelope(&source).expect("envelope");
    let json = encode_backup(&envelope).expect("json");
    let decoded: BackupEnvelope = serde_json::from_str(&json).expect("decode envelope");
    assert_eq!(decoded.version, 1);
    assert!(decoded.database.bytes.starts_with("U1FMaXRl"));

    let clean_root = temp_root("backup-clean");
    let mut clean = Storage::open(clean_root.join("clean.sqlite3")).expect("clean opens");
    let summary = restore_backup(&mut clean, &json).expect("restore");
    assert_eq!(summary.restored_packs, 1);
    assert!(summary.selected_path);
    assert_eq!(clean.list_installed_packs().expect("packs"), vec![pack()]);
    let selection = clean
        .path_selection(&profile_id)
        .expect("selection")
        .expect("selection exists");
    assert_eq!(selection.specialization_id, "sde.backend");
    let attempts = clean.attempts_for_profile(&profile_id).expect("attempts");
    assert_eq!(attempts.len(), 1);
    let submissions = clean
        .submission_records(&attempts[0].id)
        .expect("submissions");
    assert_eq!(
        submissions[0].payload,
        json!({"report": "I checked the cause"})
    );
    let _ = fs::remove_dir_all(&clean_root);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn diagnostics_export_is_redacted_and_non_secret() {
    let root = temp_root("diagnostics");
    let storage = Storage::open(root.join("assemble.sqlite3")).expect("storage opens");
    seed(&storage);
    let config: AppConfig = config::parse(APP_CONFIG).expect("config");
    let errors = vec![
        "request failed with token=very-secret-token".to_owned(),
        "Authorization: Bearer abc123 returned 401".to_owned(),
    ];
    let json = diagnostics::export_json(&config, &storage, "0.1.0", "test", &errors)
        .expect("diagnostics export");
    let value: Value = serde_json::from_str(&json).expect("diagnostics json");
    assert_eq!(value["appVersion"], "0.1.0");
    assert_eq!(value["catalogVersion"], "7");
    assert_eq!(value["installedPacks"][0]["packId"], "sde.backend.core");
    assert!(json.contains("[redacted]"));
    assert!(!json.contains("very-secret-token"));
    assert!(!json.contains("abc123"));
    assert!(!json.contains("catalogPublicKey"));
    let _ = fs::remove_dir_all(&root);
}
