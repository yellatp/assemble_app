use assemble_core::error::{Error, Result};
use assemble_core::packs::catalog::{Catalog, CatalogPack, SignedCatalog};
use assemble_core::packs::install::{
    DeliveryResult, DiskSpaceProbe, Fs2DiskSpace, Selection, Transport, import_bundle,
    install_signed, install_signed_with_disk, remove_pack,
};
use assemble_core::packs::load::PackType;
use assemble_core::packs::verify::{MAX_ARCHIVE_BYTES, encode_hex, safe_unpack};
use assemble_core::storage::Storage;
use ed25519_dalek::{Signer, SigningKey};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
struct ZipEntry {
    name: String,
    data: Vec<u8>,
    external_attributes: u32,
}

#[derive(Debug, Clone)]
struct PackSpec<'a> {
    id: &'a str,
    version: &'a str,
    pack_type: PackType,
    min_app_version: &'a str,
    dependencies: BTreeMap<String, String>,
    entries: Vec<ZipEntry>,
}

#[derive(Debug, Clone)]
struct Fixture {
    release_dir: PathBuf,
    signed: SignedCatalog,
    public_key: String,
    files: BTreeMap<String, Vec<u8>>,
}

#[derive(Debug, Clone)]
struct MapTransport {
    files: BTreeMap<String, Vec<u8>>,
    fail: BTreeSet<String>,
}

impl MapTransport {
    fn new(fixture: &Fixture) -> Self {
        Self {
            files: fixture.files.clone(),
            fail: BTreeSet::new(),
        }
    }

    fn empty() -> Self {
        Self {
            files: BTreeMap::new(),
            fail: BTreeSet::new(),
        }
    }
}

impl Transport for MapTransport {
    fn fetch(&self, url: &str, max_bytes: u64) -> Result<Vec<u8>> {
        let name = basename(url);
        if self.fail.contains(name) {
            return Err(Error::Pack(format!("interrupted download: {name}")));
        }
        let bytes = self
            .files
            .get(name)
            .ok_or_else(|| Error::Pack(format!("download failed for {url}")))?;
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > max_bytes {
            return Err(Error::Pack(format!("download exceeded limit: {name}")));
        }
        Ok(bytes.clone())
    }
}

struct FixedDiskSpace {
    available: u64,
}

impl DiskSpaceProbe for FixedDiskSpace {
    fn available_space(&self, _path: &Path) -> Result<u64> {
        Ok(self.available)
    }
}

#[test]
fn installs_signed_catalog_with_dependencies_and_sectors() {
    let root = temp_root("install");
    let fixture = make_fixture(
        &root,
        1,
        vec![
            simple_pack("base.pack", "1.0.0", PackType::Foundation, &[]),
            simple_pack(
                "root.pack",
                "1.0.0",
                PackType::Specialization,
                &[("base.pack", "^1.0")],
            ),
            simple_sector("banking", "1.0.0"),
        ],
    );
    let result = install_fixture(&fixture, &root, &["root.pack"], &["banking"])
        .expect("signed install succeeds");
    assert!(result.activated);
    assert_eq!(
        result.installed_pack_ids,
        vec!["banking", "base.pack", "root.pack"]
    );
    assert_eq!(result.catalog_version, 1);
    assert_eq!(
        storage(&root).catalog_version().expect("catalog version"),
        Some(1)
    );
    let installed = storage(&root)
        .list_installed_packs()
        .expect("installed packs");
    assert_eq!(installed.len(), 3);
    assert!(
        active_dir(&root)
            .join("root.pack-1.0.0/pack.yaml")
            .is_file()
    );
    assert!(
        active_dir(&root)
            .join("base.pack-1.0.0/pack.yaml")
            .is_file()
    );
    assert!(active_dir(&root).join("banking-1.0.0/pack.yaml").is_file());
    assert!(!active_dir(&root).join("staging").exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn missing_network_keeps_existing_packs_unchanged() {
    let root = temp_root("no-network");
    let first = make_fixture(
        &root,
        1,
        vec![simple_pack(
            "root.pack",
            "1.0.0",
            PackType::Specialization,
            &[],
        )],
    );
    install_fixture(&first, &root, &["root.pack"], &[]).expect("first install succeeds");
    let second = make_fixture(
        &root,
        1,
        vec![simple_pack(
            "root.pack",
            "2.0.0",
            PackType::Specialization,
            &[],
        )],
    );
    let storage = storage(&root);
    let ids = vec!["root.pack".to_string()];
    let sectors = Vec::new();
    let error = install_signed(
        &storage,
        &app_data(&root),
        &second.signed,
        &second.public_key,
        &MapTransport::empty(),
        Selection {
            pack_ids: &ids,
            sectors: &sectors,
        },
        "0.1.0",
    )
    .expect_err("no network fails");
    assert!(error.to_string().contains("download failed"));
    assert!(
        active_dir(&root)
            .join("root.pack-1.0.0/pack.yaml")
            .is_file()
    );
    assert!(!active_dir(&root).join("root.pack-2.0.0").exists());
    assert_eq!(storage.catalog_version().expect("catalog version"), Some(1));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn interrupted_download_keeps_existing_packs_unchanged() {
    let root = temp_root("interrupted");
    let first = make_fixture(
        &root,
        1,
        vec![simple_pack(
            "root.pack",
            "1.0.0",
            PackType::Specialization,
            &[],
        )],
    );
    install_fixture(&first, &root, &["root.pack"], &[]).expect("first install succeeds");
    let second = make_fixture(
        &root,
        1,
        vec![simple_pack(
            "root.pack",
            "2.0.0",
            PackType::Specialization,
            &[],
        )],
    );
    let mut transport = MapTransport::new(&second);
    transport.fail.insert("root.pack-2.0.0.zip".to_string());
    let storage = storage(&root);
    let ids = vec!["root.pack".to_string()];
    let sectors = Vec::new();
    let error = install_signed(
        &storage,
        &app_data(&root),
        &second.signed,
        &second.public_key,
        &transport,
        Selection {
            pack_ids: &ids,
            sectors: &sectors,
        },
        "0.1.0",
    )
    .expect_err("interrupted download fails");
    assert!(error.to_string().contains("interrupted download"));
    assert!(
        active_dir(&root)
            .join("root.pack-1.0.0/pack.yaml")
            .is_file()
    );
    assert!(!active_dir(&root).join("root.pack-2.0.0").exists());
    assert_eq!(storage.catalog_version().expect("catalog version"), Some(1));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn bad_signature_is_rejected_before_activation() {
    let root = temp_root("bad-signature");
    let mut fixture = make_fixture(
        &root,
        1,
        vec![simple_pack(
            "root.pack",
            "1.0.0",
            PackType::Specialization,
            &[],
        )],
    );
    let mut signature = fixture.signed.signature.clone().into_bytes();
    signature[0] = if signature[0] == b'0' { b'1' } else { b'0' };
    fixture.signed.signature = String::from_utf8(signature).expect("signature stays ascii");
    let error = install_fixture(&fixture, &root, &["root.pack"], &[]).expect_err("bad signature");
    assert!(error.to_string().contains("signature"));
    assert_no_active_packs(&root);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn unknown_public_key_is_rejected_before_activation() {
    let root = temp_root("unknown-key");
    let fixture = make_fixture(
        &root,
        1,
        vec![simple_pack(
            "root.pack",
            "1.0.0",
            PackType::Specialization,
            &[],
        )],
    );
    let other_key = SigningKey::from_bytes(&[11_u8; 32]);
    let storage = storage(&root);
    let ids = vec!["root.pack".to_string()];
    let sectors = Vec::new();
    let error = install_signed(
        &storage,
        &app_data(&root),
        &fixture.signed,
        &encode_hex(other_key.verifying_key().to_bytes()),
        &MapTransport::new(&fixture),
        Selection {
            pack_ids: &ids,
            sectors: &sectors,
        },
        "0.1.0",
    )
    .expect_err("unknown key fails");
    let message = error.to_string();
    assert!(message.contains("signature") || message.contains("public key"));
    assert_no_active_packs(&root);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn checksum_mismatch_is_rejected_before_activation() {
    let root = temp_root("checksum");
    let mut fixture = make_fixture(
        &root,
        1,
        vec![simple_pack(
            "root.pack",
            "1.0.0",
            PackType::Specialization,
            &[],
        )],
    );
    fixture.signed.catalog.packs[0].sha256 = "0".repeat(64);
    let error = install_fixture(&fixture, &root, &["root.pack"], &[]).expect_err("bad checksum");
    assert!(error.to_string().contains("checksum"));
    assert_no_active_packs(&root);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn size_mismatch_is_rejected_before_activation() {
    let root = temp_root("size");
    let mut fixture = make_fixture(
        &root,
        1,
        vec![simple_pack(
            "root.pack",
            "1.0.0",
            PackType::Specialization,
            &[],
        )],
    );
    fixture.signed.catalog.packs[0].size_bytes += 1;
    let error = install_fixture(&fixture, &root, &["root.pack"], &[]).expect_err("bad size");
    assert!(error.to_string().contains("size does not match"));
    assert_no_active_packs(&root);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn oversized_archive_is_rejected_before_activation() {
    let root = temp_root("oversized");
    let mut fixture = make_fixture(
        &root,
        1,
        vec![simple_pack(
            "root.pack",
            "1.0.0",
            PackType::Specialization,
            &[],
        )],
    );
    fixture.signed.catalog.packs[0].size_bytes = MAX_ARCHIVE_BYTES + 1;
    let error = install_fixture(&fixture, &root, &["root.pack"], &[]).expect_err("oversized");
    assert!(error.to_string().contains("archive size limit"));
    assert_no_active_packs(&root);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn dependency_check_failure_stops_all_packs() {
    let root = temp_root("dependency-check");
    let mut fixture = make_fixture(
        &root,
        1,
        vec![
            simple_pack("base.pack", "1.0.0", PackType::Foundation, &[]),
            simple_pack(
                "root.pack",
                "1.0.0",
                PackType::Specialization,
                &[("base.pack", "^1.0")],
            ),
        ],
    );
    fixture.signed.catalog.packs[0].sha256 = "0".repeat(64);
    let error =
        install_fixture(&fixture, &root, &["root.pack"], &[]).expect_err("dependency fails");
    assert!(error.to_string().contains("checksum"));
    assert_no_active_packs(&root);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn newer_app_requirement_is_rejected() {
    let root = temp_root("app-version");
    let mut spec = simple_pack("root.pack", "1.0.0", PackType::Specialization, &[]);
    spec.min_app_version = "9.9.9";
    let fixture = make_fixture(&root, 1, vec![spec]);
    let storage = storage(&root);
    let ids = vec!["root.pack".to_string()];
    let sectors = Vec::new();
    let error = install_signed(
        &storage,
        &app_data(&root),
        &fixture.signed,
        &fixture.public_key,
        &MapTransport::new(&fixture),
        Selection {
            pack_ids: &ids,
            sectors: &sectors,
        },
        "0.1.0",
    )
    .expect_err("app is too old");
    assert!(error.to_string().contains("app update required"));
    assert_no_active_packs(&root);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn insufficient_disk_space_is_rejected_before_activation() {
    let root = temp_root("disk-space");
    let fixture = make_fixture(
        &root,
        1,
        vec![simple_pack(
            "root.pack",
            "1.0.0",
            PackType::Specialization,
            &[],
        )],
    );
    let storage = storage(&root);
    let ids = vec!["root.pack".to_string()];
    let sectors = Vec::new();
    let error = install_signed_with_disk(
        &storage,
        &app_data(&root),
        &fixture.signed,
        &fixture.public_key,
        &MapTransport::new(&fixture),
        &FixedDiskSpace { available: 1 },
        Selection {
            pack_ids: &ids,
            sectors: &sectors,
        },
        "0.1.0",
    )
    .expect_err("disk is too small");
    assert!(error.to_string().contains("insufficient disk space"));
    assert_no_active_packs(&root);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn older_catalog_is_rejected() {
    let root = temp_root("catalog-older");
    let newer = make_fixture(
        &root,
        1,
        vec![simple_pack(
            "root.pack",
            "1.0.0",
            PackType::Specialization,
            &[],
        )],
    );
    install_fixture(&newer, &root, &["root.pack"], &[]).expect("newer catalog installs");
    storage(&root)
        .set_catalog_version(2)
        .expect("stored catalog version advances");
    let older = make_fixture(
        &root,
        1,
        vec![simple_pack(
            "root.pack",
            "1.0.0",
            PackType::Specialization,
            &[],
        )],
    );
    let error = install_fixture(&older, &root, &["root.pack"], &[]).expect_err("older catalog");
    assert!(error.to_string().contains("older than installed catalog"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn catalog_version_advances_and_rejects_older() {
    let root = temp_root("catalog-version-advance");
    let first = make_fixture(
        &root,
        1,
        vec![simple_pack(
            "root.pack",
            "1.0.0",
            PackType::Specialization,
            &[],
        )],
    );
    install_fixture(&first, &root, &["root.pack"], &[]).expect("version 1 installs");
    assert_eq!(storage(&root).catalog_version().expect("stored"), Some(1));

    let second = make_fixture(
        &root,
        2,
        vec![simple_pack(
            "root.pack",
            "1.0.0",
            PackType::Specialization,
            &[],
        )],
    );
    install_fixture(&second, &root, &["root.pack"], &[]).expect("version 2 installs");
    assert_eq!(storage(&root).catalog_version().expect("stored"), Some(2));

    let older = make_fixture(
        &root,
        1,
        vec![simple_pack(
            "root.pack",
            "1.0.0",
            PackType::Specialization,
            &[],
        )],
    );
    let error =
        install_fixture(&older, &root, &["root.pack"], &[]).expect_err("version 1 is older");
    assert!(error.to_string().contains("older than installed catalog"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn update_defers_while_an_attempt_uses_the_old_version() {
    let root = temp_root("update-open-attempt");
    let first = make_fixture(&root, 1, vec![sector_spec(), mission_spec("1.2.0", &[])]);
    install_fixture(&first, &root, &["fixture.spec"], &["fixture-alpha"])
        .expect("mission install succeeds");
    let bundles = assemble_core::packs::load::load_content_packs(active_dir(&root))
        .expect("active content loads");
    assert_eq!(bundles.len(), 2);
    let bundle = &bundles[0];
    let storage = storage(&root);
    let profile_id = storage.ensure_profile("Test Learner").expect("profile");
    let attempt = storage
        .start_attempt_with_sector(
            &profile_id,
            &bundle.mission.id,
            &bundle.mission.version,
            &bundle.pack.version,
            bundle.sector_id.as_deref(),
        )
        .expect("attempt starts");

    let second = make_fixture(&root, 1, vec![mission_spec("1.3.0", &[])]);
    let deferred = install_fixture(&second, &root, &["fixture.spec"], &[])
        .expect("deferred update succeeds without activation");
    assert!(!deferred.activated);
    assert_eq!(deferred.deferred_pack_ids, vec!["fixture.spec"]);
    assert!(
        active_dir(&root)
            .join("fixture.spec-1.2.0/pack.yaml")
            .is_file()
    );

    storage.set_completed(&attempt.id).expect("attempt closes");
    let activated = install_fixture(&second, &root, &["fixture.spec"], &[])
        .expect("update activates after close");
    assert!(activated.activated);
    assert!(
        active_dir(&root)
            .join("fixture.spec-1.3.0/pack.yaml")
            .is_file()
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn removal_retains_progress_and_refuses_installed_dependents() {
    let root = temp_root("removal");
    let fixture = make_fixture(
        &root,
        1,
        vec![
            sector_spec(),
            mission_spec("1.2.0", &[("fixture-alpha", "^2.0")]),
        ],
    );
    install_fixture(&fixture, &root, &["fixture.spec"], &["fixture-alpha"])
        .expect("dependent install succeeds");
    let db = storage(&root);
    let profile_id = db.ensure_profile("Test Learner").expect("profile");
    let attempt = db
        .start_attempt_with_sector(
            &profile_id,
            "fixture.shared",
            "1.0.0",
            "1.2.0",
            Some("fixture-alpha"),
        )
        .expect("attempt starts");
    db.record_submission(&attempt.id, "investigate", &json!({ "ok": true }), false)
        .expect("progress is saved");

    let blocked = remove_pack(&db, &app_data(&root), "fixture-alpha", true)
        .expect_err("dependent blocks removal");
    assert!(blocked.to_string().contains("required by fixture.spec"));

    let removed_dependent =
        remove_pack(&db, &app_data(&root), "fixture.spec", true).expect("dependent pack removes");
    assert!(removed_dependent.progress_retained);
    let db = storage(&root);
    remove_pack(&db, &app_data(&root), "fixture-alpha", true)
        .expect("base pack removes after dependent");
    assert!(
        db.list_installed_packs()
            .expect("empty installs")
            .is_empty()
    );
    let progress = db.progress(&attempt.id).expect("progress retained");
    assert!(progress.submissions.contains_key("investigate"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn offline_bundle_import_restores_packs_on_a_new_computer() {
    let root = temp_root("offline-import");
    let fixture = make_fixture(
        &root,
        1,
        vec![
            simple_pack("base.pack", "1.0.0", PackType::Foundation, &[]),
            simple_pack(
                "root.pack",
                "1.0.0",
                PackType::Specialization,
                &[("base.pack", "^1.0")],
            ),
            simple_sector("banking", "1.0.0"),
        ],
    );
    let new_machine = root.join("new-machine");
    fs::create_dir_all(&new_machine).expect("new machine dir");
    let ids = vec!["root.pack".to_string()];
    let sectors = vec!["banking".to_string()];
    let result = import_bundle(
        &storage(&new_machine),
        &app_data(&new_machine),
        &fixture.release_dir,
        &fixture.public_key,
        Selection {
            pack_ids: &ids,
            sectors: &sectors,
        },
        "0.1.0",
    )
    .expect("offline bundle imports");
    assert!(result.activated);
    assert_eq!(result.installed_pack_ids.len(), 3);
    assert!(
        active_dir(&new_machine)
            .join("root.pack-1.0.0/pack.yaml")
            .is_file()
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn safe_unpack_rejects_traversal_symlink_and_absolute_paths() {
    let root = temp_root("safe-unpack");
    let destination = root.join("destination");
    fs::create_dir_all(&destination).expect("destination");

    let traversal = zip_bytes(&[ZipEntry {
        name: "../escape.txt".to_string(),
        data: b"escaped".to_vec(),
        external_attributes: file_attributes(),
    }]);
    assert!(safe_unpack(&traversal, &destination).is_err());
    assert!(!root.join("escape.txt").exists());

    let absolute = zip_bytes(&[ZipEntry {
        name: "/absolute.txt".to_string(),
        data: b"escaped".to_vec(),
        external_attributes: file_attributes(),
    }]);
    assert!(safe_unpack(&absolute, &destination).is_err());

    let symlink = zip_bytes(&[ZipEntry {
        name: "link".to_string(),
        data: b"../outside".to_vec(),
        external_attributes: symlink_attributes(),
    }]);
    assert!(safe_unpack(&symlink, &destination).is_err());
    assert!(!destination.join("link").exists());
    let _ = fs::remove_dir_all(&root);
}

fn make_fixture(root: &Path, catalog_version: u64, specs: Vec<PackSpec<'_>>) -> Fixture {
    let release_dir = root.join("release");
    fs::create_dir_all(&release_dir).expect("release dir");
    let mut packs = Vec::new();
    let mut files = BTreeMap::new();
    for spec in &specs {
        let archive = zip_bytes(&spec.entries);
        let filename = format!("{}-{}.zip", spec.id, spec.version);
        let url = format!("https://example.test/packs/{filename}");
        let pack = CatalogPack {
            id: spec.id.to_string(),
            r#type: spec.pack_type.clone(),
            version: spec.version.to_string(),
            min_app_version: spec.min_app_version.to_string(),
            dependencies: spec.dependencies.clone(),
            display_name: None,
            neutral: false,
            provides: Vec::new(),
            url,
            sha256: encode_hex(Sha256::digest(&archive)),
            size_bytes: u64::try_from(archive.len()).expect("archive size"),
        };
        fs::write(release_dir.join(&filename), &archive).expect("archive write");
        files.insert(filename, archive);
        packs.push(pack);
    }
    packs.sort_by(|left, right| {
        left.id
            .cmp(&right.id)
            .then_with(|| left.version.cmp(&right.version))
    });
    let catalog = Catalog {
        catalog_version,
        packs,
        path_families: Vec::new(),
    };
    let bytes = serde_json::to_vec(&catalog).expect("canonical catalog bytes");
    let key = signing_key();
    let signature = encode_hex(key.sign(&bytes).to_bytes());
    let signed = SignedCatalog::new(bytes.clone(), signature.clone()).expect("signed catalog");
    fs::write(release_dir.join("catalog.json"), &bytes).expect("catalog write");
    fs::write(release_dir.join("catalog.sig"), &signature).expect("signature write");
    files.insert("catalog.json".to_string(), bytes);
    files.insert("catalog.sig".to_string(), signature.into_bytes());
    Fixture {
        release_dir,
        signed,
        public_key: encode_hex(key.verifying_key().to_bytes()),
        files,
    }
}

fn install_fixture(
    fixture: &Fixture,
    root: &Path,
    pack_ids: &[&str],
    sectors: &[&str],
) -> Result<DeliveryResult> {
    let ids = pack_ids
        .iter()
        .map(|value| (*value).to_string())
        .collect::<Vec<_>>();
    let sector_ids = sectors
        .iter()
        .map(|value| (*value).to_string())
        .collect::<Vec<_>>();
    install_signed_with_disk(
        &storage(root),
        &app_data(root),
        &fixture.signed,
        &fixture.public_key,
        &MapTransport::new(fixture),
        &Fs2DiskSpace,
        Selection {
            pack_ids: &ids,
            sectors: &sector_ids,
        },
        "0.1.0",
    )
}

fn simple_pack<'a>(
    id: &'a str,
    version: &'a str,
    pack_type: PackType,
    dependencies: &[(&'a str, &'a str)],
) -> PackSpec<'a> {
    let type_name = type_name(&pack_type);
    PackSpec {
        id,
        version,
        pack_type,
        min_app_version: "0.1.0",
        dependencies: dependency_map(dependencies),
        entries: vec![ZipEntry {
            name: "pack.yaml".to_string(),
            data: pack_yaml(id, &type_name, version, dependencies).into_bytes(),
            external_attributes: file_attributes(),
        }],
    }
}

fn simple_sector<'a>(id: &'a str, version: &'a str) -> PackSpec<'a> {
    let yaml = format!(
        "id: {id}\ntype: sector\nversion: {version}\nmin_app_version: 0.1.0\ndependencies: {{}}\nprovides: [shared]\n"
    );
    PackSpec {
        id,
        version,
        pack_type: PackType::Sector,
        min_app_version: "0.1.0",
        dependencies: BTreeMap::new(),
        entries: vec![ZipEntry {
            name: "pack.yaml".to_string(),
            data: yaml.into_bytes(),
            external_attributes: file_attributes(),
        }],
    }
}

fn sector_spec() -> PackSpec<'static> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/content/sector-alpha");
    PackSpec {
        id: "fixture-alpha",
        version: "2.0.0",
        pack_type: PackType::Sector,
        min_app_version: "0.1.0",
        dependencies: BTreeMap::new(),
        entries: entries_from_dir(&dir, None),
    }
}

fn mission_spec<'a>(version: &'a str, dependencies: &[(&'a str, &'a str)]) -> PackSpec<'a> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/content/specialization");
    let yaml = format!(
        "id: fixture.spec\ntype: specialization\nversion: {version}\nmin_app_version: 0.1.0\ndependencies: {}\ncompetencies:\n  - {{id: fixture-competency, core: true}}\ndiagnostic: diagnostic.yaml\n",
        yaml_dependencies(dependencies)
    );
    PackSpec {
        id: "fixture.spec",
        version,
        pack_type: PackType::Specialization,
        min_app_version: "0.1.0",
        dependencies: dependency_map(dependencies),
        entries: entries_from_dir(&dir, Some(yaml)),
    }
}

fn entries_from_dir(root: &Path, pack_yaml: Option<String>) -> Vec<ZipEntry> {
    let mut pending = vec![root.to_path_buf()];
    let mut entries = Vec::new();
    while let Some(current) = pending.pop() {
        for entry in fs::read_dir(&current).expect("directory reads") {
            let entry = entry.expect("directory entry");
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.is_file() {
                let relative = path
                    .strip_prefix(root)
                    .expect("relative path")
                    .to_string_lossy()
                    .replace('\\', "/");
                let data = if relative == "pack.yaml" && pack_yaml.is_some() {
                    pack_yaml.clone().expect("pack yaml").into_bytes()
                } else {
                    fs::read(&path).expect("file read")
                };
                entries.push(ZipEntry {
                    name: relative,
                    data,
                    external_attributes: file_attributes(),
                });
            }
        }
    }
    entries.sort_by(|left, right| left.name.cmp(&right.name));
    entries
}

fn pack_yaml(id: &str, pack_type: &str, version: &str, dependencies: &[(&str, &str)]) -> String {
    format!(
        "id: {id}\ntype: {pack_type}\nversion: {version}\nmin_app_version: 0.1.0\ndependencies: {}\n",
        yaml_dependencies(dependencies)
    )
}

fn yaml_dependencies(dependencies: &[(&str, &str)]) -> String {
    if dependencies.is_empty() {
        return "{}".to_string();
    }
    let entries = dependencies
        .iter()
        .map(|(key, value)| format!("  {key}: \"{value}\""))
        .collect::<Vec<_>>()
        .join("\n");
    format!("\n{entries}")
}

fn dependency_map(dependencies: &[(&str, &str)]) -> BTreeMap<String, String> {
    dependencies
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect()
}

fn type_name(pack_type: &PackType) -> String {
    format!("{pack_type:?}").to_lowercase()
}

fn signing_key() -> SigningKey {
    SigningKey::from_bytes(&[7_u8; 32])
}

fn basename(url: &str) -> &str {
    url.rsplit('/')
        .next()
        .and_then(|value| value.split('?').next())
        .unwrap_or_default()
}

fn temp_root(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "assemble-phase6-{name}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&path).expect("temp root");
    path
}

fn storage(root: &Path) -> Storage {
    Storage::open(root.join("db/assemble.sqlite3")).expect("storage opens")
}

fn app_data(root: &Path) -> PathBuf {
    root.join("app-data")
}

fn active_dir(root: &Path) -> PathBuf {
    app_data(root).join("packs/active")
}

fn assert_no_active_packs(root: &Path) {
    let active = active_dir(root);
    assert!(
        !active.is_dir()
            || fs::read_dir(&active)
                .expect("active dir reads")
                .next()
                .is_none(),
        "active packs should be empty"
    );
}

fn file_attributes() -> u32 {
    (0o100644 << 16) | 0o644
}

fn symlink_attributes() -> u32 {
    (0o120777 << 16) | 0o777
}

fn zip_bytes(entries: &[ZipEntry]) -> Vec<u8> {
    let mut output = Vec::new();
    let mut central = Vec::new();
    for entry in entries {
        let offset = u32::try_from(output.len()).expect("local header offset");
        let name = entry.name.as_bytes();
        let crc = crc32(&entry.data);
        let size = u32::try_from(entry.data.len()).expect("entry size");
        push_u32(&mut output, 0x0403_4b50);
        push_u16(&mut output, 20);
        push_u16(&mut output, 0);
        push_u16(&mut output, 0);
        push_u16(&mut output, 0);
        push_u16(&mut output, 0);
        push_u32(&mut output, crc);
        push_u32(&mut output, size);
        push_u32(&mut output, size);
        push_u16(&mut output, u16::try_from(name.len()).expect("name length"));
        push_u16(&mut output, 0);
        output.extend_from_slice(name);
        output.extend_from_slice(&entry.data);

        push_u32(&mut central, 0x0201_4b50);
        push_u16(&mut central, (3 << 8) | 20);
        push_u16(&mut central, 20);
        push_u16(&mut central, 0);
        push_u16(&mut central, 0);
        push_u16(&mut central, 0);
        push_u16(&mut central, 0);
        push_u32(&mut central, crc);
        push_u32(&mut central, size);
        push_u32(&mut central, size);
        push_u16(
            &mut central,
            u16::try_from(name.len()).expect("name length"),
        );
        push_u16(&mut central, 0);
        push_u16(&mut central, 0);
        push_u16(&mut central, 0);
        push_u16(&mut central, 0);
        push_u32(&mut central, entry.external_attributes);
        push_u32(&mut central, offset);
        central.extend_from_slice(name);
    }
    let central_offset = u32::try_from(output.len()).expect("central offset");
    let central_size = u32::try_from(central.len()).expect("central size");
    output.extend_from_slice(&central);
    push_u32(&mut output, 0x0605_4b50);
    push_u16(&mut output, 0);
    push_u16(&mut output, 0);
    push_u16(
        &mut output,
        u16::try_from(entries.len()).expect("entry count"),
    );
    push_u16(
        &mut output,
        u16::try_from(entries.len()).expect("entry count"),
    );
    push_u32(&mut output, central_size);
    push_u32(&mut output, central_offset);
    push_u16(&mut output, 0);
    output
}

fn push_u16(output: &mut Vec<u8>, value: u16) {
    output.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(output: &mut Vec<u8>, value: u32) {
    output.extend_from_slice(&value.to_le_bytes());
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffff_u32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}
