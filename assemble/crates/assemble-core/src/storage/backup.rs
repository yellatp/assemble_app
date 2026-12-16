use super::{InstalledPack, PathSelectionRecord, Storage, now};
use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

pub const BACKUP_FORMAT: &str = "assemble.backup";
pub const BACKUP_VERSION: u32 = 1;

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupDatabase {
    pub encoding: String,
    pub media_type: String,
    pub bytes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupEnvelope {
    pub format: String,
    pub version: u32,
    pub created_at: i64,
    pub selected_path: Option<PathSelectionRecord>,
    pub installed_packs: Vec<InstalledPack>,
    pub database: BackupDatabase,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreSummary {
    pub restored_packs: usize,
    pub selected_path: bool,
    pub profile_count: usize,
}

pub fn create_envelope(storage: &Storage) -> Result<BackupEnvelope> {
    let bytes = storage.backup_bytes()?;
    let profile_id = storage.ensure_profile("Local Learner")?;
    Ok(BackupEnvelope {
        format: BACKUP_FORMAT.to_owned(),
        version: BACKUP_VERSION,
        created_at: now(),
        selected_path: storage.path_selection(&profile_id)?,
        installed_packs: storage.list_installed_packs()?,
        database: BackupDatabase {
            encoding: "base64".to_owned(),
            media_type: "application/vnd.sqlite3".to_owned(),
            bytes: base64_encode(&bytes),
        },
    })
}

pub fn encode(envelope: &BackupEnvelope) -> Result<String> {
    serde_json::to_string_pretty(envelope).map_err(Error::from)
}

pub fn decode(input: &str) -> Result<BackupEnvelope> {
    let envelope: BackupEnvelope = serde_json::from_str(input)?;
    if envelope.format != BACKUP_FORMAT || envelope.version != BACKUP_VERSION {
        return Err(Error::Backup(
            "unsupported backup format or version".to_owned(),
        ));
    }
    if envelope.database.encoding != "base64" {
        return Err(Error::Backup("unsupported backup encoding".to_owned()));
    }
    let bytes = base64_decode(&envelope.database.bytes)?;
    if !bytes.starts_with(b"SQLite format 3\0") {
        return Err(Error::Backup("backup database is not SQLite".to_owned()));
    }
    Ok(envelope)
}

pub fn restore_envelope(
    storage: &mut Storage,
    envelope: &BackupEnvelope,
) -> Result<RestoreSummary> {
    let bytes = base64_decode(&envelope.database.bytes)?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let mut path = std::env::temp_dir();
    path.push(format!(
        "assemble-restore-{nanos}-{}.sqlite3",
        std::process::id()
    ));
    let _ = fs::remove_file(&path);
    fs::write(&path, bytes)?;
    let restored = storage.restore_from_file(&path);
    let _ = fs::remove_file(&path);
    restored?;
    Ok(RestoreSummary {
        restored_packs: envelope.installed_packs.len(),
        selected_path: envelope.selected_path.is_some(),
        profile_count: 1,
    })
}

pub fn restore_json(storage: &mut Storage, input: &str) -> Result<RestoreSummary> {
    let envelope = decode(input)?;
    restore_envelope(storage, &envelope)
}

fn base64_encode(data: &[u8]) -> String {
    let mut output = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let first = chunk[0];
        let second = chunk.get(1).copied().unwrap_or(0);
        let third = chunk.get(2).copied().unwrap_or(0);
        let value = ((first as u32) << 16) | ((second as u32) << 8) | third as u32;
        output.push(BASE64[((value >> 18) & 63) as usize] as char);
        output.push(BASE64[((value >> 12) & 63) as usize] as char);
        output.push(if chunk.len() > 1 {
            BASE64[((value >> 6) & 63) as usize] as char
        } else {
            '='
        });
        output.push(if chunk.len() > 2 {
            BASE64[(value & 63) as usize] as char
        } else {
            '='
        });
    }
    output
}

fn base64_decode(input: &str) -> Result<Vec<u8>> {
    if input.len() % 4 != 0 {
        return Err(Error::Backup("invalid base64 length".to_owned()));
    }
    let bytes = input.as_bytes();
    let padding = bytes.iter().rev().take_while(|byte| **byte == b'=').count();
    if padding > 2 {
        return Err(Error::Backup("invalid base64 padding".to_owned()));
    }
    let mut output = Vec::with_capacity(input.len() / 4 * 3);
    let mut buffer = 0u32;
    let mut bits = 0u32;
    for (index, byte) in bytes.iter().enumerate() {
        if *byte == b'=' {
            if index < bytes.len() - padding {
                return Err(Error::Backup("invalid base64 padding".to_owned()));
            }
            continue;
        }
        let value = BASE64
            .iter()
            .position(|candidate| candidate == byte)
            .ok_or_else(|| Error::Backup("invalid base64 character".to_owned()))?
            as u32;
        buffer = (buffer << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            output.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    if bits != (padding * 2) as u32 {
        return Err(Error::Backup("invalid base64 padding".to_owned()));
    }
    Ok(output)
}
