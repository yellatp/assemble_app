use assemble_core::config::{self, AppConfig, FixedInstall};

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

#[test]
fn parses_app_config() {
    let config = config::parse(APP_CONFIG).expect("valid config");
    assert_eq!(
        config,
        AppConfig {
            name: "Assemble".to_owned(),
            bundle_identifier: "dev.assemble.desktop".to_owned(),
            max_sectors: 1,
            catalog_url: "https://example.invalid/assemble/catalog.json".to_owned(),
            catalog_public_key: "REPLACE_ME".to_owned(),
            fixed_install: FixedInstall {
                root_pack: "sde.backend".to_owned(),
                band: "Entry".to_owned(),
                sectors: vec!["banking".to_owned(), "healthcare".to_owned()],
            },
        }
    );
}

#[test]
fn parses_snake_case_delivery_config_aliases() {
    let config = config::parse(
        r#"
name: Assemble
bundleIdentifier: dev.assemble.desktop
maxSectors: 2
catalog_url: https://example.invalid/assemble/catalog.json
catalog_public_key: REPLACE_ME
fixed_install:
  root_pack: sde.backend
  band: Entry
  sectors:
    - banking
    - healthcare
"#,
    )
    .expect("snake case aliases parse");
    assert_eq!(config.fixed_install.root_pack, "sde.backend");
    assert_eq!(config.fixed_install.sectors, vec!["banking", "healthcare"]);
}

#[test]
fn rejects_app_config_with_missing_fields() {
    assert!(config::parse("name: Assemble\nmaxSectors: 1\n").is_err());
}
