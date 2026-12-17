use crate::error::{Error, Result};
use crate::packs::load::PackType;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The catalog version is a monotonic delivery counter: each publish increments it
/// and the app rejects a catalog older than the last one it accepted. It is not a
/// format/schema version (that is enforced by `serde(deny_unknown_fields)` + the
/// JSON schema), so any value >= 1 is valid here.
pub const MIN_CATALOG_VERSION: u64 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogPack {
    pub id: String,
    pub r#type: PackType,
    pub version: String,
    pub min_app_version: String,
    pub dependencies: BTreeMap<String, String>,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub neutral: bool,
    #[serde(default)]
    pub provides: Vec<String>,
    pub url: String,
    pub sha256: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub enum PathAvailability {
    Available,
    ComingLater,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogDomain {
    pub id: String,
    pub display_name: String,
    pub pack_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogSpecialization {
    pub id: String,
    pub display_name: String,
    pub pack_id: String,
    pub domain_ids: Vec<String>,
    pub bands: Vec<String>,
    pub required_capabilities: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogPathFamily {
    pub id: String,
    pub display_name: String,
    pub availability: PathAvailability,
    pub domains: Vec<CatalogDomain>,
    pub specializations: Vec<CatalogSpecialization>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub catalog_version: u64,
    pub packs: Vec<CatalogPack>,
    #[serde(default)]
    pub path_families: Vec<CatalogPathFamily>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedCatalog {
    pub bytes: Vec<u8>,
    pub signature: String,
    pub catalog: Catalog,
}

impl Catalog {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let catalog: Self = serde_json::from_slice(bytes)?;
        if catalog.catalog_version < MIN_CATALOG_VERSION {
            return Err(Error::Pack(format!(
                "catalog version must be at least {MIN_CATALOG_VERSION}, got {}",
                catalog.catalog_version
            )));
        }
        let mut ids = BTreeSet::new();
        for pack in &catalog.packs {
            if !ids.insert(pack.id.as_str()) {
                return Err(Error::Pack(format!("duplicate pack id: {}", pack.id)));
            }
        }
        let mut family_ids = BTreeSet::new();
        for family in &catalog.path_families {
            if !family_ids.insert(family.id.as_str()) {
                return Err(Error::Pack(format!(
                    "duplicate path family id: {}",
                    family.id
                )));
            }
            for specialization in &family.specializations {
                if specialization.bands.is_empty() {
                    return Err(Error::Pack(format!(
                        "specialization has no experience band: {}",
                        specialization.id
                    )));
                }
                if specialization
                    .domain_ids
                    .iter()
                    .any(|id| !family.domains.iter().any(|domain| domain.id == *id))
                {
                    return Err(Error::Pack(format!(
                        "specialization has an unknown domain: {}",
                        specialization.id
                    )));
                }
            }
        }
        Ok(catalog)
    }

    pub fn find(&self, pack_id: &str) -> Option<&CatalogPack> {
        self.packs.iter().find(|pack| pack.id == pack_id)
    }
}

impl SignedCatalog {
    pub fn new(bytes: Vec<u8>, signature: String) -> Result<Self> {
        let catalog = Catalog::parse(&bytes)?;
        let signature = signature.trim().to_string();
        Ok(Self {
            bytes,
            signature,
            catalog,
        })
    }

    pub fn from_dir(dir: impl AsRef<Path>) -> Result<Self> {
        let dir = dir.as_ref();
        let bytes = std::fs::read(dir.join("catalog.json"))?;
        let signature = std::fs::read_to_string(dir.join("catalog.sig"))?;
        Self::new(bytes, signature)
    }
}
