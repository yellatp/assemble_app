//! Boundary tests: script injection through briefs/evidence and key leakage
//! through exports. These guard the surfaces a malicious pack or a captured
//! export could otherwise abuse.

use assemble_core::config::{AppConfig, FixedInstall};
use assemble_core::diagnostics;
use assemble_core::passport::{self, PassportAttempt, PassportView};
use assemble_core::scoring::CheckResult;
use assemble_core::storage::{
    Attempt, ScoreRecord, Storage, SubmissionRecord, create_envelope, encode_backup,
};
use serde_json::json;

fn temp_db() -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "assemble-security-{}-{}.db",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let _ = std::fs::remove_file(&path);
    path
}

fn attempt() -> Attempt {
    Attempt {
        id: "a".to_string(),
        profile_id: "p".to_string(),
        mission_id: "<script>alert(1)</script>".to_string(),
        mission_version: "1.0.0".to_string(),
        pack_version: "1.0.0".to_string(),
        sector_id: None,
        step: "reflect".to_string(),
        hints_used: 0,
        started_at: 0,
        updated_at: 0,
        completed: true,
        specialization_id: Some("analytics.data-analyst".to_string()),
        experience_band: Some("entry".to_string()),
        completed_at: None,
        assisted: false,
    }
}

#[test]
fn passport_html_escapes_malicious_mission_and_payload() {
    let view = PassportView {
        profile: "<img src=x onerror=alert(1)>".to_string(),
        selected_path: None,
        installed_packs: Vec::new(),
        attempts: vec![PassportAttempt {
            attempt: attempt(),
            submissions: vec![SubmissionRecord {
                step: "build".to_string(),
                payload: json!({"code": "<script>alert('xss')</script>"}),
                is_scored: false,
                created_at: 0,
            }],
            scores: vec![ScoreRecord {
                dimension: "thinking".to_string(),
                value: 100.0,
                self_reviewed: false,
            }],
            summary: None,
            checks: vec![CheckResult {
                test_id: "<b>bold</b>".to_string(),
                passed: true,
                output: "ok".to_string(),
            }],
        }],
        total_hints_used: 0,
        self_reviewed_checkpoints: 0,
    };
    let html = passport::render_html(&view).expect("render");
    assert!(!html.contains("<script>"), "script tag must be escaped");
    assert!(!html.contains("<img "), "img tag must be escaped");
    assert!(
        html.contains("&lt;script&gt;"),
        "script should be HTML-escaped"
    );
    assert!(
        html.contains("&lt;b&gt;bold&lt;/b&gt;"),
        "test id should be escaped"
    );
}

#[test]
fn diagnostics_never_include_catalog_secrets_or_keys() {
    let db = temp_db();
    let storage = Storage::open(&db).expect("storage");
    let config = AppConfig {
        name: "Assemble".to_string(),
        bundle_identifier: "dev.assemble.desktop".to_string(),
        max_sectors: 2,
        catalog_url: "https://secret.example.test/catalog.json".to_string(),
        catalog_public_key: "deadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeef"
            .to_string(),
        fixed_install: FixedInstall {
            root_pack: "analytics.data-analyst".to_string(),
            band: "entry".to_string(),
            sectors: vec!["general".to_string()],
        },
    };
    let json = diagnostics::export_json(&config, &storage, "0.1.0", "test", &[]).expect("export");
    assert!(
        !json.contains(&config.catalog_public_key),
        "public key must not leak"
    );
    assert!(
        !json.contains("secret.example.test"),
        "catalog url must not leak"
    );
    assert!(!json.contains("api_key"), "no key material in diagnostics");

    let envelope = create_envelope(&storage).expect("envelope");
    let backup = encode_backup(&envelope).expect("backup");
    assert!(
        !backup.contains("api_key"),
        "backup must not contain a key field"
    );
    assert!(
        !backup.contains(&config.catalog_public_key),
        "backup must not leak the public key"
    );
    drop(storage);
    let _ = std::fs::remove_file(&db);
}
