use crate::config::{AppConfig, FixedInstall};
use crate::error::Result;
use crate::storage::{PathSelectionRecord, Storage};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticConfig {
    pub name: String,
    pub bundle_identifier: String,
    pub max_sectors: u8,
    pub fixed_install: FixedInstall,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticPack {
    pub pack_id: String,
    pub pack_type: String,
    pub version: String,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticsExport {
    pub format: &'static str,
    pub version: u32,
    pub app_version: String,
    pub runtime: String,
    pub config: DiagnosticConfig,
    pub catalog_version: Option<String>,
    pub selected_path: Option<PathSelectionRecord>,
    pub installed_packs: Vec<DiagnosticPack>,
    pub errors: Vec<String>,
}

pub fn export_json(
    config: &AppConfig,
    storage: &Storage,
    app_version: &str,
    runtime: &str,
    errors: &[String],
) -> Result<String> {
    let diagnostic = DiagnosticsExport {
        format: "assemble.diagnostics",
        version: 1,
        app_version: app_version.to_owned(),
        runtime: runtime.to_owned(),
        config: DiagnosticConfig {
            name: config.name.clone(),
            bundle_identifier: config.bundle_identifier.clone(),
            max_sectors: config.max_sectors,
            fixed_install: config.fixed_install.clone(),
        },
        catalog_version: storage
            .catalog_version()?
            .map(|version| version.to_string()),
        selected_path: {
            let profile_id = storage.ensure_profile("Local Learner")?;
            storage.path_selection(&profile_id)?
        },
        installed_packs: storage
            .list_installed_packs()?
            .into_iter()
            .map(|pack| DiagnosticPack {
                pack_id: pack.pack_id,
                pack_type: pack.pack_type,
                version: pack.version,
                state: pack.state,
            })
            .collect(),
        errors: errors.iter().map(|error| redact(error)).collect(),
    };
    serde_json::to_string_pretty(&diagnostic).map_err(crate::error::Error::from)
}

fn redact(value: &str) -> String {
    let mut output = value.to_owned();
    for marker in [
        "api_key",
        "apikey",
        "token",
        "secret",
        "password",
        "authorization",
    ] {
        let mut scan = 0;
        loop {
            let lowered = output.to_ascii_lowercase();
            let Some(index) = lowered[scan..].find(marker) else {
                break;
            };
            let start = scan + index;
            let after_marker = start + marker.len();
            let separator = lowered.as_bytes().get(after_marker).copied();
            if !matches!(separator, Some(b'=') | Some(b':')) {
                scan = after_marker;
                continue;
            }
            let mut value_start = after_marker + 1;
            while matches!(lowered.as_bytes().get(value_start), Some(b' ' | b'\t')) {
                value_start += 1;
            }
            if lowered
                .get(value_start..value_start + 7)
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("bearer "))
            {
                value_start += 7;
            }
            let value_end = lowered[value_start..]
                .find(|character: char| {
                    character.is_whitespace() || character == ',' || character == ';'
                })
                .map(|length| value_start + length)
                .unwrap_or(lowered.len());
            if value_end <= value_start {
                scan = value_start;
                continue;
            }
            output.replace_range(value_start..value_end, "[redacted]");
            scan = value_start + "[redacted]".len();
        }
    }
    if output.chars().count() > 500 {
        output = output.chars().take(500).collect::<String>() + "…";
    }
    output
}
