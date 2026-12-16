use crate::error::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub name: String,
    #[serde(alias = "bundle_identifier")]
    pub bundle_identifier: String,
    #[serde(alias = "max_sectors")]
    pub max_sectors: u8,
    #[serde(alias = "catalog_url")]
    pub catalog_url: String,
    #[serde(alias = "catalog_public_key")]
    pub catalog_public_key: String,
    #[serde(alias = "fixed_install")]
    pub fixed_install: FixedInstall,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FixedInstall {
    #[serde(alias = "root_pack")]
    pub root_pack: String,
    pub band: String,
    pub sectors: Vec<String>,
}

pub fn parse(input: &str) -> Result<AppConfig> {
    let config = noyalib::from_str(input)?;
    Ok(config)
}

pub fn load(path: impl AsRef<Path>) -> Result<AppConfig> {
    let input = std::fs::read_to_string(path)?;
    parse(&input)
}
