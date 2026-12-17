use crate::error::{Error, Result};
use crate::packs::catalog::{Catalog, SignedCatalog};
use crate::packs::load::{MissionDocument, load_content_packs, read_pack_manifest};
use crate::packs::verify::{
    MAX_ARCHIVE_BYTES, MAX_CATALOG_BYTES, compare_versions, safe_unpack, verify_app_version,
    verify_pack_bytes, verify_signature,
};
use crate::storage::{InstalledPack, Storage};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeliveryResult {
    pub catalog_version: u64,
    pub installed_pack_ids: Vec<String>,
    pub mission_keys: Vec<String>,
    pub deferred_pack_ids: Vec<String>,
    pub activated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemovalResult {
    pub pack_id: String,
    pub dependent_pack_ids: Vec<String>,
    pub progress_retained: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection<'a> {
    pub pack_ids: &'a [String],
    pub sectors: &'a [String],
}

pub trait Transport {
    fn fetch(&self, url: &str, max_bytes: u64) -> Result<Vec<u8>>;
}

pub trait DiskSpaceProbe {
    fn available_space(&self, path: &Path) -> Result<u64>;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Fs2DiskSpace;

impl DiskSpaceProbe for Fs2DiskSpace {
    fn available_space(&self, path: &Path) -> Result<u64> {
        Ok(fs2::available_space(path)?)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct HttpTransport;

impl Transport for HttpTransport {
    fn fetch(&self, url: &str, max_bytes: u64) -> Result<Vec<u8>> {
        let mut response = ureq::get(url)
            .call()
            .map_err(|error| Error::Pack(format!("download failed for {url}: {error}")))?;
        let bytes = response
            .body_mut()
            .with_config()
            .limit(max_bytes)
            .read_to_vec()
            .map_err(|error| Error::Pack(format!("download failed for {url}: {error}")))?;
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > max_bytes {
            return Err(Error::Pack(format!(
                "download exceeded size limit for {url}"
            )));
        }
        Ok(bytes)
    }
}

#[derive(Debug, Clone)]
pub struct FileTransport {
    root: PathBuf,
}

impl FileTransport {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

impl Transport for FileTransport {
    fn fetch(&self, url: &str, max_bytes: u64) -> Result<Vec<u8>> {
        let name = url
            .rsplit('/')
            .next()
            .and_then(|part| part.split('?').next())
            .unwrap_or_default();
        if name.is_empty()
            || name == "."
            || name == ".."
            || name.contains('/')
            || name.contains('\\')
        {
            return Err(Error::Pack(format!("invalid local pack url: {url}")));
        }
        let bytes = fs::read(self.root.join(name))?;
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > max_bytes {
            return Err(Error::Pack(format!(
                "local pack exceeded size limit: {name}"
            )));
        }
        Ok(bytes)
    }
}

pub fn signature_url(catalog_url: &str) -> String {
    if let Some(prefix) = catalog_url.strip_suffix("catalog.json") {
        format!("{prefix}catalog.sig")
    } else {
        format!("{catalog_url}.sig")
    }
}

pub fn fetch_signed_catalog(
    transport: &dyn Transport,
    catalog_url: &str,
    public_key_hex: &str,
) -> Result<SignedCatalog> {
    let bytes = transport.fetch(catalog_url, MAX_CATALOG_BYTES)?;
    let signature_bytes = transport.fetch(&signature_url(catalog_url), MAX_CATALOG_BYTES)?;
    let signature = String::from_utf8(signature_bytes)
        .map_err(|_| Error::Pack("catalog signature is not valid UTF-8".to_string()))?;
    let signed = SignedCatalog::new(bytes, signature)?;
    verify_signature(&signed.bytes, &signed.signature, public_key_hex)?;
    Ok(signed)
}

pub fn install_path(
    storage: &Storage,
    app_data_dir: &Path,
    catalog_url: &str,
    public_key_hex: &str,
    transport: &dyn Transport,
    selection: Selection<'_>,
    app_version: &str,
) -> Result<DeliveryResult> {
    let signed = fetch_signed_catalog(transport, catalog_url, public_key_hex)?;
    install_signed(
        storage,
        app_data_dir,
        &signed,
        public_key_hex,
        transport,
        selection,
        app_version,
    )
}

pub fn update_pack(
    storage: &Storage,
    app_data_dir: &Path,
    catalog_url: &str,
    public_key_hex: &str,
    transport: &dyn Transport,
    pack_id: &str,
    app_version: &str,
) -> Result<DeliveryResult> {
    let signed = fetch_signed_catalog(transport, catalog_url, public_key_hex)?;
    let installed = storage
        .installed_pack(pack_id)?
        .ok_or_else(|| Error::Pack(format!("pack is not installed: {pack_id}")))?;
    let candidate = signed
        .catalog
        .find(pack_id)
        .ok_or_else(|| Error::Pack(format!("pack is not in catalog: {pack_id}")))?;
    if compare_versions(&candidate.version, &installed.version)?.is_le() {
        return Err(Error::Pack(format!(
            "catalog has no newer version of {pack_id}"
        )));
    }
    let pack_ids = vec![pack_id.to_string()];
    let sectors = Vec::new();
    install_signed(
        storage,
        app_data_dir,
        &signed,
        public_key_hex,
        transport,
        Selection {
            pack_ids: &pack_ids,
            sectors: &sectors,
        },
        app_version,
    )
}

pub fn import_bundle(
    storage: &Storage,
    app_data_dir: &Path,
    bundle_dir: &Path,
    public_key_hex: &str,
    selection: Selection<'_>,
    app_version: &str,
) -> Result<DeliveryResult> {
    let signed = SignedCatalog::from_dir(bundle_dir)?;
    let transport = FileTransport::new(bundle_dir);
    install_signed(
        storage,
        app_data_dir,
        &signed,
        public_key_hex,
        &transport,
        selection,
        app_version,
    )
}

/// Installs the role packs bundled with the application without touching the
/// network. Bundled packs are trusted application resources (shipped with the
/// installer), so no catalog signature is required.
pub fn install_bundled_packs(
    storage: &Storage,
    app_data_dir: &Path,
    bundled_dir: &Path,
    pack_ids: &[String],
) -> Result<Vec<String>> {
    if !bundled_dir.is_dir() {
        return Ok(Vec::new());
    }
    let requested: BTreeSet<&str> = pack_ids.iter().map(String::as_str).collect();
    let mut sources = BTreeMap::new();
    for file in discover_pack_files(bundled_dir)? {
        let pack = read_pack_manifest(&file)?;
        if !requested.contains(pack.id.as_str()) {
            continue;
        }
        let source = file
            .parent()
            .ok_or_else(|| Error::Pack("bundled pack has no parent directory".to_string()))?
            .to_path_buf();
        sources.insert(pack.id.clone(), (pack, source));
    }

    let active_dir = app_data_dir.join("packs").join("active");
    fs::create_dir_all(&active_dir)?;
    let mut desired: BTreeMap<String, InstalledPack> = storage
        .list_installed_packs()?
        .into_iter()
        .map(|pack| (pack.pack_id.clone(), pack))
        .collect();
    let installed_at = now();
    let mut installed = Vec::new();
    for (pack_id, (pack, source)) in &sources {
        if desired
            .get(pack_id)
            .is_some_and(|existing| existing.version == pack.version)
        {
            installed.push(pack_id.clone());
            continue;
        }
        let target = active_dir.join(pack_dir_name(pack_id, &pack.version));
        if target.exists() {
            fs::remove_dir_all(&target)?;
        }
        copy_bundled_pack(source, &target)?;
        desired.insert(
            pack_id.clone(),
            InstalledPack {
                pack_id: pack_id.clone(),
                pack_type: format!("{:?}", pack.r#type).to_lowercase(),
                version: pack.version.clone(),
                sha256: String::new(),
                state: "active".to_string(),
                installed_at,
            },
        );
        installed.push(pack_id.clone());
    }
    let records: Vec<InstalledPack> = desired.into_values().collect();
    storage.set_delivery_state(1, &records)?;
    Ok(installed)
}

fn discover_pack_files(root: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(current) = pending.pop() {
        for entry in fs::read_dir(&current)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                pending.push(entry.path());
            } else if kind.is_file() && entry.file_name().to_string_lossy() == "pack.yaml" {
                found.push(entry.path());
            }
        }
    }
    found.sort();
    Ok(found)
}

fn copy_bundled_pack(source: &Path, target: &Path) -> Result<()> {
    let mut pending = vec![source.to_path_buf()];
    while let Some(current) = pending.pop() {
        for entry in fs::read_dir(&current)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                continue;
            }
            let entry_path = entry.path();
            let relative = entry_path
                .strip_prefix(source)
                .map_err(|_| Error::Pack("bundled pack path escapes its root".to_string()))?;
            if relative
                .components()
                .any(|component| component.as_os_str() == "solution")
            {
                continue;
            }
            if kind.is_dir() {
                fs::create_dir_all(target.join(relative))?;
                pending.push(entry.path());
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            let destination = target.join(relative);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent)?;
            }
            if entry.file_name().to_string_lossy() == "mission.yaml" {
                let text = fs::read_to_string(entry.path())?;
                let mut mission: MissionDocument = noyalib::compat::serde_yaml::from_str(&text)?;
                mission.build.solution = None;
                let stripped = noyalib::compat::serde_yaml::to_string(&mission)?;
                fs::write(destination, stripped)?;
            } else {
                fs::copy(entry.path(), &destination)?;
            }
        }
    }
    Ok(())
}

pub fn install_signed(
    storage: &Storage,
    app_data_dir: &Path,
    signed: &SignedCatalog,
    public_key_hex: &str,
    transport: &dyn Transport,
    selection: Selection<'_>,
    app_version: &str,
) -> Result<DeliveryResult> {
    install_signed_with_disk(
        storage,
        app_data_dir,
        signed,
        public_key_hex,
        transport,
        &Fs2DiskSpace,
        selection,
        app_version,
    )
}

pub fn install_signed_with_disk(
    storage: &Storage,
    app_data_dir: &Path,
    signed: &SignedCatalog,
    public_key_hex: &str,
    transport: &dyn Transport,
    disk_space: &dyn DiskSpaceProbe,
    selection: Selection<'_>,
    app_version: &str,
) -> Result<DeliveryResult> {
    verify_signature(&signed.bytes, &signed.signature, public_key_hex)?;
    check_catalog_freshness(storage, signed.catalog.catalog_version)?;
    let order = resolve_selection(&signed.catalog, selection)?;
    for pack_id in &order {
        let pack = signed
            .catalog
            .find(pack_id)
            .ok_or_else(|| Error::Pack(format!("pack is not in catalog: {pack_id}")))?;
        verify_app_version(app_version, pack)?;
        if pack.size_bytes > MAX_ARCHIVE_BYTES {
            return Err(Error::Pack(format!(
                "pack {pack_id} exceeds the archive size limit"
            )));
        }
    }
    let required_bytes = order.iter().try_fold(0_u64, |total, pack_id| {
        let size = signed
            .catalog
            .find(pack_id)
            .ok_or_else(|| Error::Pack(format!("pack is not in catalog: {pack_id}")))?
            .size_bytes;
        total
            .checked_add(size)
            .ok_or_else(|| Error::Pack("install size is too large".to_string()))
    })?;
    fs::create_dir_all(app_data_dir)?;
    let packs_dir = app_data_dir.join("packs");
    fs::create_dir_all(&packs_dir)?;
    preflight_disk_space(disk_space, &packs_dir, required_bytes)?;

    let deferred = deferred_pack_ids(storage, &packs_dir.join("active"), &order, &signed.catalog)?;
    if !deferred.is_empty() {
        return Ok(DeliveryResult {
            catalog_version: signed.catalog.catalog_version,
            installed_pack_ids: order,
            mission_keys: Vec::new(),
            deferred_pack_ids: deferred,
            activated: false,
        });
    }

    let operation = unique_suffix();
    let active_dir = packs_dir.join("active");
    let staging_root = packs_dir.join("staging").join(&operation);
    let backup_root = packs_dir.join("backup").join(&operation);
    fs::create_dir_all(&staging_root)?;
    fs::create_dir_all(&backup_root)?;
    fs::create_dir_all(&active_dir)?;
    let mut staged = Vec::new();
    for pack_id in &order {
        let pack = signed
            .catalog
            .find(pack_id)
            .unwrap_or_else(|| unreachable!());
        let limit = pack.size_bytes.saturating_add(1);
        let bytes = transport.fetch(&pack.url, limit)?;
        verify_pack_bytes(&bytes, pack)?;
        let dir_name = pack_dir_name(pack_id, &pack.version);
        let stage_dir = staging_root.join(&dir_name);
        fs::create_dir_all(&stage_dir)?;
        safe_unpack(&bytes, &stage_dir)?;
        staged.push(StagedPack {
            pack_id: pack_id.clone(),
            version: pack.version.clone(),
            pack_type: pack.r#type.clone(),
            sha256: pack.sha256.clone(),
            stage_dir,
        });
    }

    let installed_at = now();
    let mut desired: BTreeMap<String, InstalledPack> = storage
        .list_installed_packs()?
        .into_iter()
        .map(|pack| (pack.pack_id.clone(), pack))
        .collect();
    for pack in &staged {
        desired.insert(
            pack.pack_id.clone(),
            InstalledPack {
                pack_id: pack.pack_id.clone(),
                pack_type: format!("{:?}", pack.pack_type).to_lowercase(),
                version: pack.version.clone(),
                sha256: pack.sha256.clone(),
                state: "active".to_string(),
                installed_at,
            },
        );
    }
    let desired_packs = desired.into_values().collect::<Vec<_>>();
    let mut swaps: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut installed_targets: Vec<PathBuf> = Vec::new();
    let mut mission_keys = Vec::new();
    let activation = (|| -> Result<()> {
        for pack in &staged {
            let name = pack
                .stage_dir
                .file_name()
                .ok_or_else(|| Error::Pack("invalid staging directory".to_string()))?;
            let target = active_dir.join(name);
            let prefix = format!("{}-", safe_component(&pack.pack_id));
            let mut previous = Vec::new();
            if active_dir.is_dir() {
                let entries = fs::read_dir(&active_dir)
                    .map_err(|error| Error::Pack(format!("cannot read active packs: {error}")))?;
                for entry in entries {
                    let entry = entry.map_err(|error| {
                        Error::Pack(format!("cannot read active pack: {error}"))
                    })?;
                    let path = entry.path();
                    let file_name = entry.file_name();
                    if path.is_dir() && file_name.to_string_lossy().starts_with(prefix.as_str()) {
                        previous.push(path);
                    }
                }
            }
            for old in previous {
                let backup_name = old
                    .file_name()
                    .ok_or_else(|| Error::Pack("invalid active pack directory".to_string()))?;
                let backup = backup_root.join(backup_name);
                fs::rename(&old, &backup).map_err(|error| {
                    Error::Pack(format!("cannot back up {}: {error}", old.display()))
                })?;
                swaps.push((old, backup));
            }
            fs::rename(&pack.stage_dir, &target).map_err(|error| {
                Error::Pack(format!("cannot activate {}: {error}", target.display()))
            })?;
            installed_targets.push(target);
        }
        if active_dir.is_dir() {
            mission_keys = load_content_packs(&active_dir)?
                .iter()
                .map(|bundle| bundle.key().to_string())
                .collect();
        }
        storage
            .set_delivery_state(signed.catalog.catalog_version, &desired_packs)
            .map_err(|error| Error::Pack(format!("cannot save delivery state: {error}")))?;
        Ok(())
    })();
    if activation.is_err() {
        for target in &installed_targets {
            if target.exists() {
                let _ = fs::remove_dir_all(target);
            }
        }
        for (target, backup) in swaps.iter().rev() {
            if backup.exists() {
                let _ = fs::rename(backup, target);
            }
        }
    }
    let _ = fs::remove_dir_all(&backup_root);
    let _ = fs::remove_dir_all(&staging_root);
    activation?;
    Ok(DeliveryResult {
        catalog_version: signed.catalog.catalog_version,
        installed_pack_ids: order,
        mission_keys,
        deferred_pack_ids: Vec::new(),
        activated: true,
    })
}

pub fn remove_pack(
    storage: &Storage,
    app_data_dir: &Path,
    pack_id: &str,
    confirmed: bool,
) -> Result<RemovalResult> {
    if !confirmed {
        return Err(Error::Pack(format!(
            "removal of {pack_id} must be confirmed"
        )));
    }
    let installed = storage
        .installed_pack(pack_id)?
        .ok_or_else(|| Error::Pack(format!("pack is not installed: {pack_id}")))?;
    let active_dir = app_data_dir.join("packs").join("active");
    let bundles = if active_dir.is_dir() {
        load_content_packs(&active_dir)?
    } else {
        Vec::new()
    };
    let dependents = bundles
        .iter()
        .filter(|bundle| {
            bundle.pack.id != pack_id && bundle.pack.dependencies.contains_key(pack_id)
        })
        .map(|bundle| bundle.pack.id.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    if !dependents.is_empty() {
        return Err(Error::Pack(format!(
            "cannot remove {pack_id}: required by {}",
            dependents.join(", ")
        )));
    }
    let target = active_dir.join(pack_dir_name(pack_id, &installed.version));
    let operation = unique_suffix();
    let trash_root = app_data_dir.join("packs").join("removed").join(operation);
    fs::create_dir_all(&trash_root)?;
    let trash = trash_root.join(target.file_name().unwrap_or_default());
    let mut moved = false;
    if target.exists() {
        fs::rename(&target, &trash)?;
        moved = true;
    }
    let remaining = storage
        .list_installed_packs()?
        .into_iter()
        .filter(|pack| pack.pack_id != pack_id)
        .collect::<Vec<_>>();
    let result = storage.set_installed_packs(&remaining);
    if result.is_err() && moved {
        let _ = fs::rename(&trash, &target);
    }
    result?;
    let _ = fs::remove_dir_all(&trash_root);
    Ok(RemovalResult {
        pack_id: pack_id.to_string(),
        dependent_pack_ids: Vec::new(),
        progress_retained: true,
    })
}

struct StagedPack {
    pack_id: String,
    version: String,
    pack_type: crate::packs::load::PackType,
    sha256: String,
    stage_dir: PathBuf,
}

fn check_catalog_freshness(storage: &Storage, catalog_version: u64) -> Result<()> {
    if let Some(stored) = storage.catalog_version()? {
        if stored > catalog_version {
            return Err(Error::Pack(format!(
                "catalog version {catalog_version} is older than installed catalog version {stored}"
            )));
        }
    }
    Ok(())
}

pub fn resolve_selection(catalog: &Catalog, selection: Selection<'_>) -> Result<Vec<String>> {
    let mut queue = VecDeque::new();
    for pack_id in selection.pack_ids {
        queue.push_back(pack_id.clone());
    }
    for sector in selection.sectors {
        queue.push_back(sector.clone());
    }
    let mut resolved = BTreeSet::new();
    while let Some(pack_id) = queue.pop_front() {
        if !resolved.insert(pack_id.clone()) {
            continue;
        }
        let pack = catalog
            .find(&pack_id)
            .ok_or_else(|| Error::Pack(format!("pack is not in catalog: {pack_id}")))?;
        for (dependency, requirement) in &pack.dependencies {
            let dependency_pack = catalog.find(dependency).ok_or_else(|| {
                Error::Pack(format!(
                    "dependency {dependency} for {pack_id} is not in catalog"
                ))
            })?;
            if !dependency_satisfied(requirement, &dependency_pack.version)? {
                return Err(Error::Pack(format!(
                    "dependency {dependency} does not satisfy {requirement} for {pack_id}"
                )));
            }
            queue.push_back(dependency.clone());
        }
    }
    Ok(resolved.into_iter().collect())
}

pub fn download_size(catalog: &Catalog, selection: Selection<'_>) -> Result<u64> {
    resolve_selection(catalog, selection)?
        .iter()
        .try_fold(0_u64, |total, pack_id| {
            let size = catalog
                .find(pack_id)
                .ok_or_else(|| Error::Pack(format!("pack is not in catalog: {pack_id}")))?
                .size_bytes;
            total
                .checked_add(size)
                .ok_or_else(|| Error::Pack("install size is too large".to_string()))
        })
}

fn dependency_satisfied(requirement: &str, version: &str) -> Result<bool> {
    if let Some(range) = requirement.strip_prefix('^') {
        let expected = parse_version_parts(range)?;
        let actual = parse_version_parts(version)?;
        return match expected.len() {
            1 => Ok(actual[0] == expected[0]),
            2 => Ok(actual[0] == expected[0] && actual[1] >= expected[1]),
            3 => Ok(actual[0] == expected[0]
                && (actual[1] > expected[1]
                    || (actual[1] == expected[1] && actual[2] >= expected[2]))),
            _ => Err(Error::Pack(format!(
                "invalid dependency range: {requirement}"
            ))),
        };
    }
    Ok(compare_versions(version, requirement)?.is_eq())
}

fn deferred_pack_ids(
    storage: &Storage,
    active_dir: &Path,
    order: &[String],
    catalog: &Catalog,
) -> Result<Vec<String>> {
    let installed = storage.list_installed_packs()?;
    let bundles = if active_dir.is_dir() {
        load_content_packs(active_dir).unwrap_or_default()
    } else {
        Vec::new()
    };
    let mut deferred = Vec::new();
    for pack_id in order {
        let Some(existing) = installed.iter().find(|pack| pack.pack_id == *pack_id) else {
            continue;
        };
        let candidate = catalog
            .find(pack_id)
            .ok_or_else(|| Error::Pack(format!("pack is not in catalog: {pack_id}")))?;
        if existing.version == candidate.version {
            continue;
        }
        let mut mission_versions = bundles
            .iter()
            .filter(|bundle| bundle.pack.id == *pack_id && bundle.pack.version == existing.version)
            .map(|bundle| bundle.mission.version.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if mission_versions.is_empty() {
            mission_versions.push(existing.version.clone());
        }
        for version in mission_versions {
            if storage.has_open_attempt_for_mission_version(&version)? {
                deferred.push(pack_id.clone());
                break;
            }
        }
    }
    Ok(deferred)
}

fn preflight_disk_space(
    disk_space: &dyn DiskSpaceProbe,
    path: &Path,
    required_bytes: u64,
) -> Result<()> {
    let needed = required_bytes.saturating_mul(2);
    let available = disk_space.available_space(path)?;
    if available < needed {
        return Err(Error::Pack(format!(
            "insufficient disk space: need {needed} bytes, have {available} bytes"
        )));
    }
    Ok(())
}

fn pack_dir_name(pack_id: &str, version: &str) -> String {
    let name = format!("{}-{}", safe_component(pack_id), safe_component(version));
    if name.is_empty() || name == "." || name == ".." {
        "_".to_string()
    } else {
        name
    }
}

fn safe_component(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.') {
                character
            } else {
                '_'
            }
        })
        .collect()
}

fn parse_version_parts(version: &str) -> Result<Vec<u64>> {
    let parts = version
        .split('.')
        .map(|part| {
            part.parse::<u64>()
                .map_err(|_| Error::Pack(format!("invalid version: {version}")))
        })
        .collect::<Result<Vec<_>>>()?;
    if parts.is_empty() || parts.len() > 3 {
        return Err(Error::Pack(format!("invalid version: {version}")));
    }
    Ok(parts)
}

fn unique_suffix() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{nanos}-{}", std::process::id())
}

fn now() -> i64 {
    i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
    )
    .unwrap_or_default()
}
