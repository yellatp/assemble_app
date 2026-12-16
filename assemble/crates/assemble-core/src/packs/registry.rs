use crate::packs::load::{MissionBundle, MissionKey};
use crate::packs::view::{MissionSummary, mission_summary};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MissionOrigin {
    Bundled,
    Local,
    Installed,
}

#[derive(Debug, Default)]
pub struct MissionRegistry {
    bundled: BTreeMap<MissionKey, Arc<MissionBundle>>,
    local: BTreeMap<MissionKey, Arc<MissionBundle>>,
    installed: BTreeMap<MissionKey, Arc<MissionBundle>>,
}

impl MissionRegistry {
    pub fn insert_bundled(&mut self, bundle: MissionBundle) -> MissionKey {
        let key = bundle.key();
        self.bundled.insert(key.clone(), Arc::new(bundle));
        key
    }

    pub fn replace_local(&mut self, bundles: Vec<MissionBundle>) -> Vec<MissionKey> {
        let mut local = BTreeMap::new();
        let mut keys = Vec::new();
        for bundle in bundles {
            let key = bundle.key();
            keys.push(key.clone());
            local.insert(key, Arc::new(bundle));
        }
        self.local = local;
        keys
    }

    pub fn replace_installed(&mut self, bundles: Vec<MissionBundle>) -> Vec<MissionKey> {
        let mut installed = BTreeMap::new();
        let mut keys = Vec::new();
        for bundle in bundles {
            let key = bundle.key();
            keys.push(key.clone());
            installed.insert(key, Arc::new(bundle));
        }
        self.installed = installed;
        keys
    }

    pub fn get(&self, key: &MissionKey) -> Option<Arc<MissionBundle>> {
        self.local
            .get(key)
            .or_else(|| self.installed.get(key))
            .or_else(|| self.bundled.get(key))
            .cloned()
    }

    pub fn get_bundled(&self, key: &MissionKey) -> Option<Arc<MissionBundle>> {
        self.bundled.get(key).cloned()
    }

    pub fn entries(&self) -> Vec<(Arc<MissionBundle>, MissionOrigin)> {
        let mut entries: BTreeMap<MissionKey, (Arc<MissionBundle>, MissionOrigin)> = self
            .bundled
            .iter()
            .map(|(key, bundle)| (key.clone(), (Arc::clone(bundle), MissionOrigin::Bundled)))
            .collect();
        for (key, bundle) in &self.installed {
            entries.insert(key.clone(), (Arc::clone(bundle), MissionOrigin::Installed));
        }
        for (key, bundle) in &self.local {
            entries.insert(key.clone(), (Arc::clone(bundle), MissionOrigin::Local));
        }
        entries.into_values().collect()
    }

    pub fn summaries(&self) -> Vec<MissionSummary> {
        let mut entries: BTreeMap<MissionKey, (Arc<MissionBundle>, MissionOrigin)> = self
            .bundled
            .iter()
            .map(|(key, bundle)| (key.clone(), (Arc::clone(bundle), MissionOrigin::Bundled)))
            .collect();
        for (key, bundle) in &self.installed {
            entries.insert(key.clone(), (Arc::clone(bundle), MissionOrigin::Installed));
        }
        for (key, bundle) in &self.local {
            entries.insert(key.clone(), (Arc::clone(bundle), MissionOrigin::Local));
        }
        entries
            .into_iter()
            .map(|(key, (bundle, origin))| mission_summary(&bundle, &key, origin))
            .collect()
    }
}
