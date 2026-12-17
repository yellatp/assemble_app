use crate::error::{Error, Result};
use crate::packs::load::MissionDocument;
use crate::profile_targets::{
    DUPLICATE_TARGET, ProfileInput, ProfileView, TargetInput, TargetView,
};
use crate::scoring::{CheckResult, MissionScores};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const MIGRATIONS: [(&str, &str); 6] = [
    ("0001_init", include_str!("../../migrations/0001_init.sql")),
    (
        "0002_pack_delivery",
        include_str!("../../migrations/0002_pack_delivery.sql"),
    ),
    (
        "0003_path_selection",
        include_str!("../../migrations/0003_path_selection.sql"),
    ),
    (
        "0004_profile_targets",
        include_str!("../../migrations/0004_profile_targets.sql"),
    ),
    (
        "0005_attempt_n4",
        include_str!("../../migrations/0005_attempt_n4.sql"),
    ),
    (
        "0006_documents",
        include_str!("../../migrations/0006_documents.sql"),
    ),
];
const ATTEMPT_COLUMNS: [&str; 15] = [
    "id",
    "profile_id",
    "mission_id",
    "mission_version",
    "pack_version",
    "sector_id",
    "step",
    "hints_used",
    "started_at",
    "updated_at",
    "completed",
    "specialization_id",
    "experience_band",
    "completed_at",
    "assisted",
];
static ID_COUNTER: AtomicU64 = AtomicU64::new(0);

mod backup;

pub use backup::{
    BackupDatabase, BackupEnvelope, RestoreSummary, create_envelope, decode as decode_backup,
    encode as encode_backup, restore_envelope, restore_json as restore_backup,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledPack {
    pub pack_id: String,
    #[serde(rename = "type")]
    pub pack_type: String,
    pub version: String,
    pub sha256: String,
    pub state: String,
    pub installed_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Attempt {
    pub id: String,
    pub profile_id: String,
    pub mission_id: String,
    pub mission_version: String,
    pub pack_version: String,
    pub sector_id: Option<String>,
    pub step: String,
    pub hints_used: i64,
    pub started_at: i64,
    pub updated_at: i64,
    pub completed: bool,
    pub specialization_id: Option<String>,
    pub experience_band: Option<String>,
    pub completed_at: Option<String>,
    pub assisted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathSelectionRecord {
    pub profile_id: String,
    pub family_id: String,
    pub domain_id: String,
    pub specialization_id: String,
    pub experience_band: String,
    pub primary_sector: Option<String>,
    pub secondary_sector: Option<String>,
    pub root_pack: String,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreRecord {
    pub dimension: String,
    pub value: f64,
    pub self_reviewed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SubmissionRecord {
    pub step: String,
    pub payload: Value,
    pub is_scored: bool,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AttemptProgress {
    pub attempt: Attempt,
    pub drafts: BTreeMap<String, Value>,
    pub submissions: BTreeMap<String, SubmissionRecord>,
    pub checks: Vec<CheckResult>,
    pub scores: Option<MissionScores>,
    pub reveals: BTreeMap<String, Value>,
}

pub struct Storage {
    pub(crate) connection: Connection,
}

impl Storage {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let connection = Connection::open(path)?;
        connection.execute_batch("PRAGMA foreign_keys = ON;")?;
        connection.execute_batch("PRAGMA journal_mode = WAL;")?;
        let transaction = connection.unchecked_transaction()?;
        let has_migration_table: bool = transaction
            .query_row(
                "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'schema_migration'",
                [],
                |_| Ok(true),
            )
            .optional()?
            .unwrap_or(false);
        for (version, migration) in MIGRATIONS {
            let version_number: i64 = version
                .split('_')
                .next()
                .and_then(|prefix| prefix.parse().ok())
                .unwrap_or(0);
            if has_migration_table {
                let applied: Option<i64> = transaction
                    .query_row(
                        "SELECT version FROM schema_migration WHERE version = ?1",
                        [version_number],
                        |row| row.get(0),
                    )
                    .optional()?;
                if applied.is_some() {
                    continue;
                }
            }
            let sql = match version_number {
                4 => prepare_added_columns_migration(&transaction, "profile", migration)?,
                5 => prepare_added_columns_migration(&transaction, "attempt", migration)?,
                _ => migration.to_string(),
            };
            transaction.execute_batch(&sql)?;
        }
        transaction.commit()?;
        Ok(Self { connection })
    }

    pub fn catalog_version(&self) -> Result<Option<u64>> {
        let version: Option<i64> = self
            .connection
            .query_row(
                "SELECT catalog_version FROM catalog_state ORDER BY catalog_version DESC LIMIT 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        version
            .map(|value| {
                u64::try_from(value)
                    .map_err(|_| Error::Pack("catalog version is out of range".to_string()))
            })
            .transpose()
    }

    pub fn set_catalog_version(&self, catalog_version: u64) -> Result<()> {
        let version = i64::try_from(catalog_version)
            .map_err(|_| Error::Pack("catalog version is out of range".to_string()))?;
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute("DELETE FROM catalog_state", [])?;
        transaction.execute(
            "INSERT INTO catalog_state (catalog_version, fetched_at) VALUES (?1, ?2)",
            params![version, now()],
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn set_delivery_state(&self, catalog_version: u64, packs: &[InstalledPack]) -> Result<()> {
        let version = i64::try_from(catalog_version)
            .map_err(|_| Error::Pack("catalog version is out of range".to_string()))?;
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute("DELETE FROM catalog_state", [])?;
        transaction.execute(
            "INSERT INTO catalog_state (catalog_version, fetched_at) VALUES (?1, ?2)",
            params![version, now()],
        )?;
        transaction.execute("UPDATE installed_pack SET state = 'removed'", [])?;
        for pack in packs {
            transaction.execute(
                "INSERT INTO installed_pack (pack_id, type, version, sha256, state, installed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(pack_id) DO UPDATE SET
                    type = excluded.type,
                    version = excluded.version,
                    sha256 = excluded.sha256,
                    state = excluded.state,
                    installed_at = excluded.installed_at",
                params![
                    pack.pack_id,
                    pack.pack_type,
                    pack.version,
                    pack.sha256,
                    pack.state,
                    pack.installed_at
                ],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn set_installed_packs(&self, packs: &[InstalledPack]) -> Result<()> {
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute("UPDATE installed_pack SET state = 'removed'", [])?;
        for pack in packs {
            transaction.execute(
                "INSERT INTO installed_pack (pack_id, type, version, sha256, state, installed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(pack_id) DO UPDATE SET
                    type = excluded.type,
                    version = excluded.version,
                    sha256 = excluded.sha256,
                    state = excluded.state,
                    installed_at = excluded.installed_at",
                params![
                    pack.pack_id,
                    pack.pack_type,
                    pack.version,
                    pack.sha256,
                    pack.state,
                    pack.installed_at
                ],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn installed_pack(&self, pack_id: &str) -> Result<Option<InstalledPack>> {
        self.connection
            .query_row(
                "SELECT pack_id, type, version, sha256, state, installed_at
                 FROM installed_pack WHERE pack_id = ?1 AND state = 'active'",
                params![pack_id],
                row_to_installed_pack,
            )
            .optional()
            .map_err(Error::from)
    }

    pub fn list_installed_packs(&self) -> Result<Vec<InstalledPack>> {
        let mut statement = self.connection.prepare(
            "SELECT pack_id, type, version, sha256, state, installed_at
             FROM installed_pack WHERE state = 'active' ORDER BY pack_id",
        )?;
        let rows = statement.query_map([], row_to_installed_pack)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(Error::from)
    }

    pub fn has_open_attempt_for_mission_version(&self, mission_version: &str) -> Result<bool> {
        self.has_open_attempt(
            "SELECT 1 FROM attempt WHERE mission_version = ?1 AND completed = 0 LIMIT 1",
            mission_version,
        )
    }

    pub fn has_open_attempt_for_pack_version(&self, pack_version: &str) -> Result<bool> {
        self.has_open_attempt(
            "SELECT 1 FROM attempt WHERE pack_version = ?1 AND completed = 0 LIMIT 1",
            pack_version,
        )
    }

    fn has_open_attempt(&self, sql: &str, version: &str) -> Result<bool> {
        let found: Option<i64> = self
            .connection
            .query_row(sql, params![version], |row| row.get(0))
            .optional()?;
        Ok(found.is_some())
    }

    pub fn ensure_profile(&self, display_name: &str) -> Result<String> {
        let existing: Option<String> = self
            .connection
            .query_row(
                "SELECT id FROM profile ORDER BY created_at LIMIT 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = existing {
            return Ok(id);
        }
        let id = uuid_v4();
        self.connection.execute(
            "INSERT INTO profile (id, display_name, created_at, status, avatar_color, weekly_hours, updated_at)
             VALUES (?1, ?2, ?3, 'student', 'orange', 4, NULL)",
            params![id, display_name, iso_now()],
        )?;
        Ok(id)
    }

    pub fn profile_name(&self, profile_id: &str) -> Result<Option<String>> {
        self.connection
            .query_row(
                "SELECT display_name FROM profile WHERE id = ?1",
                params![profile_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(Error::from)
    }

    pub fn get_profile(&self) -> Result<Option<ProfileView>> {
        self.connection
            .query_row(
                "SELECT id, display_name, status, avatar_color, weekly_hours, created_at, updated_at
                 FROM profile ORDER BY created_at, id LIMIT 1",
                [],
                row_to_profile,
            )
            .optional()
            .map_err(Error::from)
    }

    pub fn profile(&self) -> Result<Option<ProfileView>> {
        self.get_profile()
    }

    pub fn save_profile(&self, input: &ProfileInput) -> Result<ProfileView> {
        let profile_id = self.ensure_profile(&input.display_name)?;
        self.connection.execute(
            "UPDATE profile SET display_name = ?2, status = ?3, avatar_color = ?4,
                                weekly_hours = ?5, updated_at = ?6
             WHERE id = ?1",
            params![
                profile_id,
                input.display_name,
                input.status,
                input.avatar_color,
                input.weekly_hours,
                iso_now()
            ],
        )?;
        self.get_profile()?
            .ok_or_else(|| Error::NotFound("profile".to_string()))
    }

    pub fn get_app_setting(&self, key: &str) -> Result<Option<String>> {
        self.connection
            .query_row(
                "SELECT value FROM app_setting WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
            .map_err(Error::from)
    }

    pub fn app_setting(&self, key: &str) -> Result<Option<String>> {
        self.get_app_setting(key)
    }

    pub fn set_app_setting(&self, key: &str, value: &str) -> Result<()> {
        self.connection.execute(
            "INSERT INTO app_setting (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    /// Wipe all learner data (profile, targets, attempts, settings, installed packs,
    /// and the document index) while keeping the schema and migration version intact.
    pub fn wipe_learner_data(&self) -> Result<()> {
        self.connection
            .execute_batch("PRAGMA foreign_keys = OFF;")?;
        let tables = [
            "submission",
            "check_result",
            "score",
            "attempt",
            "diagnostic_answer",
            "selection",
            "installed_pack",
            "catalog_state",
            "competency_state",
            "target",
            "app_setting",
            "profile",
            "document_doc_tag",
            "document_element",
            "document_reference",
            "document_section",
            "document_tag",
            "document",
        ];
        for table in tables {
            self.connection
                .execute(&format!("DELETE FROM {table}"), [])?;
        }
        self.connection.execute_batch("PRAGMA foreign_keys = ON;")?;
        Ok(())
    }

    pub fn list_targets(&self) -> Result<Vec<TargetView>> {
        let profile_id: Option<String> = self
            .connection
            .query_row(
                "SELECT id FROM profile ORDER BY created_at, id LIMIT 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        let Some(profile_id) = profile_id else {
            return Ok(Vec::new());
        };
        self.targets_for_profile(&profile_id)
    }

    pub fn targets_for_profile(&self, profile_id: &str) -> Result<Vec<TargetView>> {
        let mut statement = self.connection.prepare(
            "SELECT t.id, t.profile_id, t.specialization_id, t.experience_band,
                    t.primary_sector, t.secondary_sector, t.target_date, t.position,
                    t.created_at, t.archived_at,
                    CASE WHEN t.archived_at IS NULL AND s.value = t.id THEN 1 ELSE 0 END
             FROM target t
             LEFT JOIN app_setting s ON s.key = 'active_target_id'
             WHERE t.profile_id = ?1
             ORDER BY t.archived_at IS NOT NULL, t.position, t.created_at, t.id",
        )?;
        let rows = statement.query_map(params![profile_id], row_to_target)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(Error::from)
    }

    pub fn target(&self, id: &str) -> Result<Option<TargetView>> {
        self.connection
            .query_row(
                "SELECT t.id, t.profile_id, t.specialization_id, t.experience_band,
                        t.primary_sector, t.secondary_sector, t.target_date, t.position,
                        t.created_at, t.archived_at,
                        CASE WHEN t.archived_at IS NULL AND s.value = t.id THEN 1 ELSE 0 END
                 FROM target t
                 LEFT JOIN app_setting s ON s.key = 'active_target_id'
                 WHERE t.id = ?1",
                params![id],
                row_to_target,
            )
            .optional()
            .map_err(Error::from)
    }

    pub fn add_target(&self, input: &TargetInput) -> Result<TargetView> {
        let profile_id = self.ensure_profile("Local Learner")?;
        self.add_target_for_profile(&profile_id, input)
    }

    pub fn add_target_for_profile(
        &self,
        profile_id: &str,
        input: &TargetInput,
    ) -> Result<TargetView> {
        self.ensure_no_duplicate_active(input, None)?;
        let active = self
            .get_app_setting("active_target_id")?
            .map(|id| {
                self.target(&id)
                    .map(|found| {
                        found.is_none_or(|target| {
                            target.archived_at.is_some() || target.profile_id != profile_id
                        })
                    })
                    .unwrap_or(true)
            })
            .unwrap_or(true);
        self.ensure_target_profile(profile_id)?;
        let position: i64 = self.connection.query_row(
            "SELECT COALESCE(MAX(position), -1) + 1 FROM target
             WHERE profile_id = ?1 AND archived_at IS NULL",
            params![profile_id],
            |row| row.get(0),
        )?;
        let id = uuid_v4();
        self.connection.execute(
            "INSERT INTO target (id, profile_id, specialization_id, experience_band,
                                 primary_sector, secondary_sector, target_date, position,
                                 created_at, archived_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, NULL)",
            params![
                id,
                profile_id,
                input.specialization_id,
                input.experience_band,
                input.primary_sector,
                input.secondary_sector,
                input.target_date,
                position,
                iso_now()
            ],
        )?;
        if active {
            self.set_app_setting("active_target_id", &id)?;
        }
        self.target(&id)?
            .ok_or_else(|| Error::NotFound(format!("target {id}")))
    }

    pub fn update_target(&self, id: &str, input: &TargetInput) -> Result<TargetView> {
        let existing = self
            .target(id)?
            .ok_or_else(|| Error::NotFound(format!("target {id}")))?;
        if existing.archived_at.is_some() {
            return Err(Error::User("Cannot update an archived target.".to_string()));
        }
        self.ensure_no_duplicate_active(input, Some(id))?;
        self.connection.execute(
            "UPDATE target SET specialization_id = ?2, experience_band = ?3,
                                primary_sector = ?4, secondary_sector = ?5, target_date = ?6
             WHERE id = ?1",
            params![
                id,
                input.specialization_id,
                input.experience_band,
                input.primary_sector,
                input.secondary_sector,
                input.target_date
            ],
        )?;
        self.target(id)?
            .ok_or_else(|| Error::NotFound(format!("target {id}")))
    }

    pub fn archive_target(&self, id: &str) -> Result<()> {
        let existing = self
            .target(id)?
            .ok_or_else(|| Error::NotFound(format!("target {id}")))?;
        if existing.archived_at.is_some() {
            return Ok(());
        }
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute(
            "UPDATE target SET archived_at = ?2 WHERE id = ?1",
            params![id, iso_now()],
        )?;
        transaction.execute(
            "DELETE FROM app_setting WHERE key = 'active_target_id' AND value = ?1",
            params![id],
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn reorder_targets(&self, ids: &[String]) -> Result<Vec<TargetView>> {
        let mut profile_id = None;
        for id in ids {
            let target = self
                .target(id)?
                .ok_or_else(|| Error::NotFound(format!("target {id}")))?;
            if let Some(expected) = &profile_id {
                if target.profile_id != *expected {
                    return Err(Error::User(
                        "Targets must belong to one profile.".to_string(),
                    ));
                }
            } else {
                profile_id = Some(target.profile_id.clone());
            }
        }
        let profile_id = profile_id.unwrap_or_else(|| "Local Learner".to_string());
        let targets = self.targets_for_profile(&profile_id)?;
        let mut ordered = Vec::new();
        let mut seen = BTreeSet::new();
        for id in ids {
            if seen.contains(id) {
                continue;
            }
            if targets.iter().any(|target| {
                target.id == *id && target.profile_id == profile_id && target.archived_at.is_none()
            }) {
                seen.insert(id.clone());
                ordered.push(id.clone());
            }
        }
        for target in &targets {
            if target.archived_at.is_none() && seen.insert(target.id.clone()) {
                ordered.push(target.id.clone());
            }
        }
        let transaction = self.connection.unchecked_transaction()?;
        for (position, id) in ordered.iter().enumerate() {
            transaction.execute(
                "UPDATE target SET position = ?2 WHERE id = ?1 AND archived_at IS NULL",
                params![id, position as i64],
            )?;
        }
        transaction.commit()?;
        self.targets_for_profile(&profile_id)
    }

    pub fn set_active_target(&self, id: &str) -> Result<()> {
        let target = self
            .target(id)?
            .ok_or_else(|| Error::NotFound(format!("target {id}")))?;
        if target.archived_at.is_some() {
            return Err(Error::User(
                "Cannot activate an archived target.".to_string(),
            ));
        }
        let input = TargetInput {
            specialization_id: target.specialization_id.clone(),
            experience_band: target.experience_band.clone(),
            primary_sector: target.primary_sector.clone(),
            secondary_sector: target.secondary_sector.clone(),
            target_date: target.target_date.clone(),
        };
        self.ensure_no_duplicate_active(&input, Some(id))?;
        self.set_app_setting("active_target_id", id)
    }

    fn ensure_target_profile(&self, profile_id: &str) -> Result<()> {
        self.connection.execute(
            "INSERT OR IGNORE INTO profile (id, display_name, created_at, status, avatar_color, weekly_hours, updated_at)
             VALUES (?1, 'Local Learner', ?2, 'student', 'orange', 4, NULL)",
            params![profile_id, iso_now()],
        )?;
        Ok(())
    }

    fn ensure_no_duplicate_active(
        &self,
        input: &TargetInput,
        exclude_id: Option<&str>,
    ) -> Result<()> {
        let found: Option<i64> = self
            .connection
            .query_row(
                "SELECT 1 FROM target t
                 WHERE t.id <> ?1 AND t.archived_at IS NULL
                   AND t.specialization_id = ?2 AND t.experience_band = ?3
                   AND t.primary_sector IS ?4 AND t.secondary_sector IS ?5
                 LIMIT 1",
                params![
                    exclude_id.unwrap_or_default(),
                    input.specialization_id,
                    input.experience_band,
                    input.primary_sector,
                    input.secondary_sector
                ],
                |row| row.get(0),
            )
            .optional()?;
        if found.is_some() {
            return Err(Error::User(DUPLICATE_TARGET.to_string()));
        }
        Ok(())
    }

    pub fn backup_bytes(&self) -> Result<Vec<u8>> {
        let mut target = std::env::temp_dir();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let sequence = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
        target.push(format!(
            "assemble-backup-{}-{nanos}-{sequence}.sqlite3",
            std::process::id()
        ));
        let _ = fs::remove_file(&target);
        let escaped = escape_sql_literal(&target.to_string_lossy());
        self.connection
            .execute_batch(&format!("VACUUM INTO '{escaped}'"))?;
        let bytes = fs::read(&target)?;
        let _ = fs::remove_file(&target);
        Ok(bytes)
    }

    pub fn restore_from_file(&mut self, source: &Path) -> Result<()> {
        let escaped = escape_sql_literal(&source.to_string_lossy());
        self.connection
            .execute_batch(&format!("ATTACH DATABASE '{escaped}' AS incoming"))?;
        let restored = (|| -> Result<()> {
            let attempt_projection = restore_attempt_projection(&self.connection)?;
            let transaction = self.connection.unchecked_transaction()?;
            for table in [
                "score",
                "check_result",
                "submission",
                "attempt",
                "diagnostic_answer",
                "target",
                "app_setting",
                "competency_state",
                "catalog_state",
                "installed_pack",
                "profile",
            ] {
                transaction.execute(&format!("DELETE FROM {table}"), [])?;
            }
            for (columns, table) in [
                (
                    "id, display_name, created_at, status, avatar_color, weekly_hours, updated_at",
                    "profile",
                ),
                ("key, value", "app_setting"),
                (
                    "id, profile_id, specialization_id, experience_band, primary_sector, secondary_sector, target_date, position, created_at, archived_at",
                    "target",
                ),
                ("catalog_version, fetched_at", "catalog_state"),
                (
                    "pack_id, type, version, sha256, state, installed_at",
                    "installed_pack",
                ),
                (
                    "id, profile_id, mission_id, mission_version, pack_version, sector_id, step, hints_used, started_at, updated_at, completed, specialization_id, experience_band, completed_at, assisted",
                    "attempt",
                ),
                (
                    "attempt_id, step, payload_json, is_scored, created_at",
                    "submission",
                ),
                (
                    "attempt_id, test_id, passed, output, created_at",
                    "check_result",
                ),
                (
                    "attempt_id, dimension, value, self_reviewed, created_at",
                    "score",
                ),
                (
                    "profile_id, competency_id, level, updated_at",
                    "competency_state",
                ),
                (
                    "profile_id, specialization_id, question_id, competency, option_id, answered_at",
                    "diagnostic_answer",
                ),
            ] {
                let source_columns = if table == "attempt" {
                    attempt_projection.as_str()
                } else {
                    columns
                };
                transaction.execute(
                    &format!(
                        "INSERT INTO {table} ({columns}) SELECT {source_columns} FROM incoming.{table}"
                    ),
                    [],
                )?;
            }
            transaction.commit()?;
            Ok(())
        })();
        let detached = self
            .connection
            .execute_batch("DETACH DATABASE incoming")
            .map_err(Error::from);
        restored?;
        detached?;
        Ok(())
    }

    pub fn set_path_selection(&self, selection: &PathSelectionRecord) -> Result<()> {
        self.ensure_target_profile(&selection.profile_id)?;
        let active_id = self.get_app_setting("active_target_id")?;
        let existing_id = active_id.as_deref().and_then(|id| {
            self.target(id)
                .ok()
                .flatten()
                .filter(|target| {
                    target.profile_id == selection.profile_id && target.archived_at.is_none()
                })
                .map(|target| target.id)
        });
        let target_id = if let Some(id) = existing_id {
            id
        } else {
            let position: i64 = self.connection.query_row(
                "SELECT COALESCE(MAX(position), -1) + 1 FROM target
                 WHERE profile_id = ?1 AND archived_at IS NULL",
                params![selection.profile_id],
                |row| row.get(0),
            )?;
            let id = uuid_v4();
            self.connection.execute(
                "INSERT INTO target (id, profile_id, specialization_id, experience_band,
                                     primary_sector, secondary_sector, target_date, position,
                                     created_at, archived_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL, ?7, ?8, NULL)",
                params![
                    id,
                    selection.profile_id,
                    selection.specialization_id,
                    selection.experience_band.to_lowercase(),
                    selection.primary_sector,
                    selection.secondary_sector,
                    position,
                    iso_now()
                ],
            )?;
            id
        };
        self.connection.execute(
            "UPDATE target SET specialization_id = ?2, experience_band = ?3,
                                primary_sector = ?4, secondary_sector = ?5, archived_at = NULL
             WHERE id = ?1",
            params![
                target_id,
                selection.specialization_id,
                selection.experience_band.to_lowercase(),
                selection.primary_sector,
                selection.secondary_sector
            ],
        )?;
        if selection.active {
            self.set_app_setting("active_target_id", &target_id)?;
        } else if active_id.as_deref() == Some(target_id.as_str()) {
            self.connection
                .execute("DELETE FROM app_setting WHERE key = 'active_target_id'", [])?;
        }
        self.set_app_setting(
            &path_metadata_key("path_family_id", &selection.profile_id),
            &selection.family_id,
        )?;
        self.set_app_setting(
            &path_metadata_key("path_domain_id", &selection.profile_id),
            &selection.domain_id,
        )?;
        self.set_app_setting(
            &path_metadata_key("path_root_pack", &selection.profile_id),
            &selection.root_pack,
        )?;
        Ok(())
    }

    pub fn path_selection(&self, profile_id: &str) -> Result<Option<PathSelectionRecord>> {
        let Some(active_id) = self.get_app_setting("active_target_id")? else {
            return Ok(None);
        };
        let target = self
            .target(&active_id)?
            .filter(|target| target.profile_id == profile_id && target.archived_at.is_none());
        let Some(target) = target else {
            return Ok(None);
        };
        let family_id = self
            .get_app_setting(&path_metadata_key("path_family_id", profile_id))?
            .unwrap_or_else(|| derive_family(&target.specialization_id));
        let domain_id = self
            .get_app_setting(&path_metadata_key("path_domain_id", profile_id))?
            .unwrap_or_else(|| family_id.clone());
        let root_pack = self
            .get_app_setting(&path_metadata_key("path_root_pack", profile_id))?
            .unwrap_or_else(|| target.specialization_id.clone());
        Ok(Some(PathSelectionRecord {
            profile_id: profile_id.to_string(),
            family_id,
            domain_id,
            specialization_id: target.specialization_id,
            experience_band: target.experience_band,
            primary_sector: target.primary_sector,
            secondary_sector: target.secondary_sector,
            root_pack,
            active: true,
        }))
    }

    pub fn save_diagnostic_answer(
        &self,
        profile_id: &str,
        specialization_id: &str,
        question_id: &str,
        competency: &str,
        option_id: &str,
    ) -> Result<()> {
        self.connection.execute(
            "INSERT INTO diagnostic_answer (profile_id, specialization_id, question_id, competency, option_id, answered_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(profile_id, specialization_id, question_id) DO UPDATE SET
                competency = excluded.competency,
                option_id = excluded.option_id,
                answered_at = excluded.answered_at",
            params![
                profile_id,
                specialization_id,
                question_id,
                competency,
                option_id,
                now()
            ],
        )?;
        Ok(())
    }

    pub fn diagnostic_answers(
        &self,
        profile_id: &str,
        specialization_id: &str,
    ) -> Result<BTreeMap<String, String>> {
        let mut statement = self.connection.prepare(
            "SELECT question_id, option_id FROM diagnostic_answer
             WHERE profile_id = ?1 AND specialization_id = ?2 ORDER BY question_id",
        )?;
        let rows = statement.query_map(params![profile_id, specialization_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        rows.collect::<std::result::Result<BTreeMap<_, _>, _>>()
            .map_err(Error::from)
    }

    pub fn attempts_for_profile(&self, profile_id: &str) -> Result<Vec<Attempt>> {
        let mut statement = self.connection.prepare(
            "SELECT id, profile_id, mission_id, mission_version, pack_version, sector_id, step,
                    hints_used, started_at, updated_at, completed,
                    specialization_id, experience_band, completed_at, assisted
             FROM attempt WHERE profile_id = ?1 ORDER BY started_at, id",
        )?;
        let rows = statement.query_map(params![profile_id], row_to_attempt)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(Error::from)
    }

    pub fn start_attempt(
        &self,
        profile_id: &str,
        mission_id: &str,
        mission_version: &str,
        pack_version: &str,
    ) -> Result<Attempt> {
        self.start_attempt_with_sector(profile_id, mission_id, mission_version, pack_version, None)
    }

    pub fn start_attempt_with_sector(
        &self,
        profile_id: &str,
        mission_id: &str,
        mission_version: &str,
        pack_version: &str,
        sector_id: Option<&str>,
    ) -> Result<Attempt> {
        self.start_attempt_inner(
            profile_id,
            mission_id,
            mission_version,
            pack_version,
            sector_id,
            None,
        )
    }

    pub fn start_attempt_for_mission(
        &self,
        profile_id: &str,
        mission: &MissionDocument,
        pack_version: &str,
        sector_id: Option<&str>,
    ) -> Result<Attempt> {
        let experience_band = format!("{:?}", mission.experience_band).to_lowercase();
        self.start_attempt_inner(
            profile_id,
            &mission.id,
            &mission.version,
            pack_version,
            sector_id,
            Some((&mission.specialization, &experience_band)),
        )
    }

    fn start_attempt_inner(
        &self,
        profile_id: &str,
        mission_id: &str,
        mission_version: &str,
        pack_version: &str,
        sector_id: Option<&str>,
        mission_metadata: Option<(&str, &str)>,
    ) -> Result<Attempt> {
        if let Some(attempt) = self.resume_attempt_for(
            profile_id,
            mission_id,
            mission_version,
            pack_version,
            sector_id,
        )? {
            return Ok(attempt);
        }
        let assisted = self.has_prior_answer_reveal(profile_id, mission_id)?;
        let id = make_id("attempt");
        let timestamp = now();
        let specialization_id = mission_metadata.map(|(specialization, _)| specialization);
        let experience_band = mission_metadata.map(|(_, band)| band);
        self.connection.execute(
            "INSERT INTO attempt (id, profile_id, mission_id, mission_version, pack_version, sector_id, step, hints_used, started_at, updated_at, completed, specialization_id, experience_band, completed_at, assisted)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'brief', 0, ?7, ?7, 0, ?8, ?9, NULL, ?10)",
            params![
                id,
                profile_id,
                mission_id,
                mission_version,
                pack_version,
                sector_id,
                timestamp,
                specialization_id,
                experience_band,
                assisted
            ],
        )?;
        self.attempt(&id)
    }

    fn has_prior_answer_reveal(&self, profile_id: &str, mission_id: &str) -> Result<bool> {
        let found: Option<i64> = self
            .connection
            .query_row(
                "SELECT 1
                 FROM attempt a
                 JOIN submission s ON s.attempt_id = a.id
                 WHERE a.profile_id = ?1 AND a.mission_id = ?2
                   AND s.is_scored = 1
                   AND s.step IN ('investigate', 'decide', 'defend')
                 LIMIT 1",
                params![profile_id, mission_id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(found.is_some())
    }

    pub fn attempt(&self, attempt_id: &str) -> Result<Attempt> {
        self.connection
            .query_row(
                "SELECT id, profile_id, mission_id, mission_version, pack_version, sector_id, step, hints_used, started_at, updated_at, completed, specialization_id, experience_band, completed_at, assisted
                 FROM attempt WHERE id = ?1",
                params![attempt_id],
                row_to_attempt,
            )
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("attempt {attempt_id}")))
    }

    pub fn resume_attempt(&self, profile_id: &str) -> Result<Option<Attempt>> {
        self.connection
            .query_row(
                "SELECT id, profile_id, mission_id, mission_version, pack_version, sector_id, step, hints_used, started_at, updated_at, completed, specialization_id, experience_band, completed_at, assisted
                 FROM attempt WHERE profile_id = ?1 AND completed = 0 ORDER BY started_at DESC LIMIT 1",
                params![profile_id],
                row_to_attempt,
            )
            .optional()
            .map_err(Error::from)
    }

    pub fn resume_attempt_for(
        &self,
        profile_id: &str,
        mission_id: &str,
        mission_version: &str,
        pack_version: &str,
        sector_id: Option<&str>,
    ) -> Result<Option<Attempt>> {
        self.connection
            .query_row(
                "SELECT id, profile_id, mission_id, mission_version, pack_version, sector_id, step, hints_used, started_at, updated_at, completed, specialization_id, experience_band, completed_at, assisted
                 FROM attempt
                 WHERE profile_id = ?1 AND mission_id = ?2 AND mission_version = ?3
                   AND pack_version = ?4 AND sector_id IS ?5 AND completed = 0
                 ORDER BY started_at DESC LIMIT 1",
                params![profile_id, mission_id, mission_version, pack_version, sector_id],
                row_to_attempt,
            )
            .optional()
            .map_err(Error::from)
    }

    pub fn set_step(&self, attempt_id: &str, step: &str) -> Result<()> {
        self.connection.execute(
            "UPDATE attempt SET step = ?2, updated_at = ?3 WHERE id = ?1",
            params![attempt_id, step, now()],
        )?;
        Ok(())
    }

    pub fn set_completed(&self, attempt_id: &str) -> Result<()> {
        self.connection.execute(
            "UPDATE attempt SET step = 'reflect', completed = 1, updated_at = ?2 WHERE id = ?1",
            params![attempt_id, now()],
        )?;
        Ok(())
    }

    pub fn mark_hint(&self, attempt_id: &str) -> Result<()> {
        self.connection.execute(
            "UPDATE attempt SET hints_used = hints_used + 1, assisted = 1, updated_at = ?2 WHERE id = ?1",
            params![attempt_id, now()],
        )?;
        Ok(())
    }

    pub fn mark_mentor_use(&self, attempt_id: &str) -> Result<()> {
        self.connection.execute(
            "UPDATE attempt SET assisted = 1, updated_at = ?2 WHERE id = ?1",
            params![attempt_id, now()],
        )?;
        Ok(())
    }

    pub fn save_draft(&self, attempt_id: &str, step: &str, payload: &Value) -> Result<()> {
        self.write_submission(attempt_id, &format!("draft:{step}"), payload, false, true)?;
        self.set_step(attempt_id, step)
    }

    pub fn record_submission(
        &self,
        attempt_id: &str,
        step: &str,
        payload: &Value,
        wants_scored: bool,
    ) -> Result<bool> {
        let scored_exists: Option<i64> = self
            .connection
            .query_row(
                "SELECT 1 FROM submission WHERE attempt_id = ?1 AND step = ?2 AND is_scored = 1",
                params![attempt_id, step],
                |row| row.get(0),
            )
            .optional()?;
        if wants_scored && scored_exists.is_some() {
            self.write_submission(
                attempt_id,
                &format!("repeat:{step}:{}", unique_suffix()),
                payload,
                false,
                false,
            )?;
            if matches!(step, "investigate" | "decide" | "defend") {
                self.mark_hint(attempt_id)?;
            }
            return Ok(false);
        }
        self.write_submission(attempt_id, step, payload, wants_scored, false)?;
        self.set_step(attempt_id, step)?;
        Ok(wants_scored)
    }

    pub fn record_evidence_request(&self, attempt_id: &str, evidence_id: &str) -> Result<()> {
        self.write_submission(
            attempt_id,
            &format!("evidence:{evidence_id}"),
            &Value::Bool(true),
            false,
            false,
        )
    }

    pub fn submission_payload(&self, attempt_id: &str, step: &str) -> Result<Option<Value>> {
        let json: Option<String> = self
            .connection
            .query_row(
                "SELECT payload_json FROM submission WHERE attempt_id = ?1 AND step = ?2 AND is_scored = 1",
                params![attempt_id, step],
                |row| row.get(0),
            )
            .optional()?;
        json.map(|value| serde_json::from_str(&value).map_err(Error::from))
            .transpose()
    }

    pub fn record_checks(&self, attempt_id: &str, checks: &[CheckResult]) -> Result<()> {
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute(
            "DELETE FROM check_result WHERE attempt_id = ?1",
            params![attempt_id],
        )?;
        for check in checks {
            transaction.execute(
                "INSERT INTO check_result (attempt_id, test_id, passed, output, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(attempt_id, test_id) DO UPDATE SET passed = excluded.passed, output = excluded.output, created_at = excluded.created_at",
                params![attempt_id, check.test_id, check.passed, check.output, now()],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn checks(&self, attempt_id: &str) -> Result<Vec<CheckResult>> {
        let mut statement = self.connection.prepare(
            "SELECT test_id, passed, output FROM check_result WHERE attempt_id = ?1 ORDER BY test_id",
        )?;
        let rows = statement.query_map(params![attempt_id], |row| {
            Ok(CheckResult {
                test_id: row.get(0)?,
                passed: row.get(1)?,
                output: row.get(2)?,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(Error::from)
    }

    pub fn save_scores(&self, attempt_id: &str, scores: &MissionScores) -> Result<()> {
        let transaction = self.connection.unchecked_transaction()?;
        write_scores(&transaction, attempt_id, scores)?;
        transaction.commit()?;
        Ok(())
    }

    pub fn save_scores_for_submission(
        &self,
        attempt_id: &str,
        step: &str,
        scores: &MissionScores,
    ) -> Result<()> {
        if step == "reflect" {
            if self.submission_payload(attempt_id, "reflect")?.is_none() {
                return Err(Error::User(
                    "missing scored submission for reflect".to_string(),
                ));
            }
            self.save_scores_and_complete(attempt_id, scores)
        } else {
            self.save_scores(attempt_id, scores)
        }
    }

    fn save_scores_and_complete(&self, attempt_id: &str, scores: &MissionScores) -> Result<()> {
        let transaction = self.connection.unchecked_transaction()?;
        write_scores(&transaction, attempt_id, scores)?;
        let timestamp = now();
        let updated = transaction.execute(
            "UPDATE attempt
             SET step = 'reflect', completed = 1,
                 completed_at = COALESCE(completed_at, ?2), updated_at = ?3
             WHERE id = ?1",
            params![attempt_id, iso_from_epoch(timestamp), timestamp],
        )?;
        if updated != 1 {
            return Err(Error::NotFound(format!("attempt {attempt_id}")));
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn scores(&self, attempt_id: &str) -> Result<Option<MissionScores>> {
        let mut statement = self
            .connection
            .prepare("SELECT dimension, value FROM score WHERE attempt_id = ?1")?;
        let rows = statement.query_map(params![attempt_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, f64>(1)?))
        })?;
        let mut values = BTreeMap::new();
        for row in rows {
            let (dimension, value) = row?;
            values.insert(dimension, value);
        }
        if values.is_empty() {
            return Ok(None);
        }
        Ok(Some(MissionScores {
            thinking: *values.get("thinking").unwrap_or(&0.0),
            judgment: *values.get("judgment").unwrap_or(&0.0),
            practical: *values.get("practical").unwrap_or(&0.0),
            critical_passed: values.get("critical").copied().unwrap_or(0.0) == 1.0,
            passed: values.get("pass").copied().unwrap_or(0.0) == 1.0,
        }))
    }

    pub fn score_records(&self, attempt_id: &str) -> Result<Vec<ScoreRecord>> {
        let mut statement = self.connection.prepare(
            "SELECT dimension, value, self_reviewed FROM score WHERE attempt_id = ?1 ORDER BY dimension",
        )?;
        let rows = statement.query_map(params![attempt_id], |row| {
            Ok(ScoreRecord {
                dimension: row.get(0)?,
                value: row.get(1)?,
                self_reviewed: row.get(2)?,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(Error::from)
    }

    pub fn submission_records(&self, attempt_id: &str) -> Result<Vec<SubmissionRecord>> {
        let mut statement = self.connection.prepare(
            "SELECT step, payload_json, is_scored, created_at FROM submission WHERE attempt_id = ?1 ORDER BY step, created_at",
        )?;
        let rows = statement.query_map(params![attempt_id], |row| {
            let payload_json: String = row.get(1)?;
            let payload: Value = serde_json::from_str(&payload_json).map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    1,
                    rusqlite::types::Type::Text,
                    Box::new(error),
                )
            })?;
            Ok(SubmissionRecord {
                step: row.get(0)?,
                payload,
                is_scored: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(Error::from)
    }

    pub fn progress(&self, attempt_id: &str) -> Result<AttemptProgress> {
        let attempt = self.attempt(attempt_id)?;
        let mut drafts = BTreeMap::new();
        let mut submissions = BTreeMap::new();
        let mut statement = self.connection.prepare(
            "SELECT step, payload_json, is_scored, created_at FROM submission WHERE attempt_id = ?1 ORDER BY created_at, step",
        )?;
        let rows = statement.query_map(params![attempt_id], |row| {
            Ok(SubmissionRecord {
                step: row.get(0)?,
                payload: serde_json::from_str(&row.get::<_, String>(1)?).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        1,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })?,
                is_scored: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?;
        for row in rows {
            let record = row?;
            if let Some(step) = record.step.strip_prefix("draft:") {
                drafts.insert(step.to_string(), record.payload.clone());
            }
            if !record.step.starts_with("draft:") && !record.step.starts_with("repeat:") {
                submissions.insert(record.step.clone(), record);
            }
        }
        Ok(AttemptProgress {
            attempt,
            drafts,
            submissions,
            checks: self.checks(attempt_id)?,
            scores: self.scores(attempt_id)?,
            reveals: BTreeMap::new(),
        })
    }

    fn write_submission(
        &self,
        attempt_id: &str,
        step: &str,
        payload: &Value,
        is_scored: bool,
        overwrite: bool,
    ) -> Result<()> {
        let payload_json = serde_json::to_string(payload)?;
        let clause = if overwrite {
            "ON CONFLICT(attempt_id, step) DO UPDATE SET payload_json = excluded.payload_json, is_scored = excluded.is_scored, created_at = excluded.created_at"
        } else {
            "ON CONFLICT(attempt_id, step) DO NOTHING"
        };
        let sql = format!(
            "INSERT INTO submission (attempt_id, step, payload_json, is_scored, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5) {clause}"
        );
        self.connection.execute(
            &sql,
            params![attempt_id, step, payload_json, is_scored, now()],
        )?;
        Ok(())
    }
}

fn restore_attempt_projection(connection: &Connection) -> Result<String> {
    let mut statement = connection.prepare("PRAGMA incoming.table_info(attempt)")?;
    let available = statement
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<std::result::Result<BTreeSet<_>, _>>()?;
    let mut projection = Vec::with_capacity(ATTEMPT_COLUMNS.len());
    for column in ATTEMPT_COLUMNS {
        if available.contains(column) {
            projection.push(column.to_string());
            continue;
        }
        let expression = match column {
            "specialization_id" | "experience_band" | "completed_at" => {
                format!("NULL AS {column}")
            }
            "assisted" => "CASE WHEN hints_used > 0 THEN 1 ELSE 0 END AS assisted".to_string(),
            _ => {
                return Err(Error::Backup(format!(
                    "backup attempt table is missing {column}"
                )));
            }
        };
        projection.push(expression);
    }
    Ok(projection.join(", "))
}

fn write_scores(connection: &Connection, attempt_id: &str, scores: &MissionScores) -> Result<()> {
    connection.execute(
        "DELETE FROM score WHERE attempt_id = ?1",
        params![attempt_id],
    )?;
    let rows = [
        ("thinking", scores.thinking, false),
        ("judgment", scores.judgment, true),
        ("practical", scores.practical, false),
        (
            "critical",
            if scores.critical_passed { 1.0 } else { 0.0 },
            false,
        ),
        ("pass", if scores.passed { 1.0 } else { 0.0 }, false),
    ];
    for (dimension, value, self_reviewed) in rows {
        connection.execute(
            "INSERT INTO score (attempt_id, dimension, value, self_reviewed, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![attempt_id, dimension, value, self_reviewed, now()],
        )?;
    }
    Ok(())
}

fn row_to_installed_pack(row: &rusqlite::Row<'_>) -> rusqlite::Result<InstalledPack> {
    Ok(InstalledPack {
        pack_id: row.get(0)?,
        pack_type: row.get(1)?,
        version: row.get(2)?,
        sha256: row.get(3)?,
        state: row.get(4)?,
        installed_at: row.get(5)?,
    })
}

fn row_to_attempt(row: &rusqlite::Row<'_>) -> rusqlite::Result<Attempt> {
    Ok(Attempt {
        id: row.get(0)?,
        profile_id: row.get(1)?,
        mission_id: row.get(2)?,
        mission_version: row.get(3)?,
        pack_version: row.get(4)?,
        sector_id: row.get(5)?,
        step: row.get(6)?,
        hints_used: row.get(7)?,
        started_at: row.get(8)?,
        updated_at: row.get(9)?,
        completed: row.get::<_, i64>(10)? == 1,
        specialization_id: row.get(11)?,
        experience_band: row.get(12)?,
        completed_at: row.get(13)?,
        assisted: row.get::<_, i64>(14)? == 1,
    })
}

fn row_to_profile(row: &rusqlite::Row<'_>) -> rusqlite::Result<ProfileView> {
    let created = row.get::<_, rusqlite::types::Value>(5)?;
    let created_at = match created {
        rusqlite::types::Value::Text(value) => value,
        rusqlite::types::Value::Integer(value) => iso_from_epoch(value),
        rusqlite::types::Value::Real(value) => iso_from_epoch(value as i64),
        _ => String::new(),
    };
    let updated = row.get::<_, Option<rusqlite::types::Value>>(6)?;
    let updated_at = updated.and_then(|value| match value {
        rusqlite::types::Value::Text(value) => Some(value),
        rusqlite::types::Value::Integer(value) => Some(iso_from_epoch(value)),
        _ => None,
    });
    Ok(ProfileView {
        id: row.get(0)?,
        display_name: row.get(1)?,
        status: row.get(2)?,
        avatar_color: row.get(3)?,
        weekly_hours: row.get(4)?,
        created_at,
        updated_at,
    })
}

fn row_to_target(row: &rusqlite::Row<'_>) -> rusqlite::Result<TargetView> {
    Ok(TargetView {
        id: row.get(0)?,
        profile_id: row.get(1)?,
        specialization_id: row.get(2)?,
        experience_band: row.get(3)?,
        primary_sector: row.get(4)?,
        secondary_sector: row.get(5)?,
        target_date: row.get(6)?,
        position: row.get(7)?,
        created_at: row.get(8)?,
        archived_at: row.get(9)?,
        active: row.get::<_, i64>(10)? == 1,
    })
}

fn prepare_added_columns_migration(
    connection: &Connection,
    table: &str,
    sql: &str,
) -> Result<String> {
    let mut statement = connection.prepare(&format!("PRAGMA table_info({table})"))?;
    let columns = statement
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<std::result::Result<BTreeSet<_>, _>>()?;
    let alter_prefix = format!("ALTER TABLE {table} ADD COLUMN ");
    let mut output = String::with_capacity(sql.len());
    for line in sql.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with(&alter_prefix)
            && let Some(column) = trimmed.split_whitespace().nth(5)
            && columns.contains(column)
        {
            continue;
        }
        output.push_str(line);
        output.push('\n');
    }
    Ok(output)
}

fn path_metadata_key(prefix: &str, profile_id: &str) -> String {
    format!("{prefix}:{profile_id}")
}

fn derive_family(specialization_id: &str) -> String {
    specialization_id
        .split_once('.')
        .map_or(specialization_id, |(family, _)| family)
        .to_string()
}

fn iso_now() -> String {
    iso_from_epoch(now())
}

fn iso_from_epoch(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let seconds_of_day = seconds.rem_euclid(86_400);
    let shifted = days + 719_468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    if month <= 2 {
        year += 1;
    }
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        seconds_of_day / 3_600,
        (seconds_of_day % 3_600) / 60,
        seconds_of_day % 60
    )
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

fn unique_suffix() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let counter = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{nanos}-{counter}")
}

fn escape_sql_literal(value: &str) -> String {
    value.replace('\'', "''")
}

fn make_id(prefix: &str) -> String {
    format!("{prefix}-{}", unique_suffix())
}

fn uuid_v4() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let counter = ID_COUNTER.fetch_add(1, Ordering::Relaxed) as u128;
    let pid = u128::from(std::process::id());
    let mix = |mut value: u64| {
        value ^= value >> 30;
        value = value.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        value ^= value >> 27;
        value = value.wrapping_mul(0x94d0_49bb_1331_11eb);
        value ^ (value >> 31)
    };
    let high = mix((nanos as u64) ^ ((counter as u64) << 32) ^ pid as u64);
    let low = mix(((nanos >> 64) as u64) ^ counter.rotate_left(17) as u64 ^ (pid << 7) as u64);
    let mut bytes = [0u8; 16];
    bytes[..8].copy_from_slice(&high.to_be_bytes());
    bytes[8..].copy_from_slice(&low.to_be_bytes());
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let mut output = String::with_capacity(36);
    for (index, byte) in bytes.iter().enumerate() {
        if matches!(index, 4 | 6 | 8 | 10) {
            output.push('-');
        }
        write!(&mut output, "{byte:02x}").expect("write uuid");
    }
    output
}
