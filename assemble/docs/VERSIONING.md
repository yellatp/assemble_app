# Versioning

Assemble versions three things independently: the **app**, each **pack**, and the
**catalog**. All three follow [Semantic Versioning](https://semver.org/) except the catalog,
which is a monotonic integer counter.

## App version

- Format: `MAJOR.MINOR.PATCH` (currently `0.1.0`).
- Canonical source: `app/src-tauri/Cargo.toml` (`[package] version`). It is the value exposed
  to the app at runtime through `env!("CARGO_PKG_VERSION")`.
- The same value must appear in:
  - `app/src-tauri/tauri.conf.json` → `version` (used by the Tauri bundler/updater), and
  - `app/package.json` → `version`.
- `tools/check-app-version.mjs` (wired into CI) fails the build if the three declarations
  disagree or are not valid SemVer.
- The app version gates content: a pack whose `min_app_version` is newer than the running app is
  refused with "app update required" (see `verify_app_version`).
- Bumping: `MAJOR` for breaking changes, `MINOR` for new features, `PATCH` for fixes. Because
  `min_app_version` is content-facing, raise `MAJOR` only when the app can no longer run older
  packs; prefer additive changes so existing packs keep working.

## Pack version

- Each pack declares `version` in its `pack.yaml`, validated as `^\d+\.\d+\.\d+$` by the JSON
  schema. There is no leading `v` and no prerelease suffix.
- A pack release is uniquely identified by `id` + `version`; the archive name and release tag are
  `<id>-<version>.zip`.
- `min_app_version` is the oldest app that may install the pack (`^\d+\.\d+\.\d+$`).
- `dependencies` map pack ids to semver ranges (for example `^1.0`), resolved against the catalog.
- Change a pack's `version` whenever its content changes. Reusing a version for different content
  breaks checksum stability, so keep versions immutable: never republish the same `id@version`
  with different bytes.

## Catalog version

- `catalog_version` is a **monotonic delivery counter**, not a SemVer. The first publish is `1`;
  every later publish increments it by one.
- The publisher sets it in `assemble-packs/paths.yaml` (`catalog_version: N`). `pack-cli publish`
  reads it and stamps the signed `catalog.json`; it defaults to `1` when absent.
- The app stores the highest `catalog_version` it has accepted and rejects a signed catalog whose
  version is lower ("catalog version … is older than installed catalog version …"). This is the
  rollback guard for the delivery channel.
- The catalog *format* is identified by the JSON schema (`catalog.schema.json`), not by
  `catalog_version`; a schema change is a new catalog format, which would be a breaking change for
  old apps.

## Update and rollback

- **Pack update** (`install_signed_with_disk`) stages the new pack, backs up the old one, swaps it
  in, re-loads content, and writes the delivery state in one activation. If anything fails, the old
  pack is restored and no partial activation is left behind.
- **Open attempts defer an update**: a pack in use by an incomplete attempt is not swapped until
  that attempt is closed (`update_defers_while_an_attempt_uses_the_old_version`).
- **Older catalog** is rejected before download (see above).
- **App update** uses the signed Tauri updater (`tauri-plugin-updater`).

## Release signing and secrets

Two Ed25519 keys protect the release pipeline; neither private key ever enters the repository.

| Artifact | Key | Secret name(s) | Notes |
| --- | --- | --- | --- |
| App updater (`latest.json` + `.sig`) | Tauri updater Ed25519 | `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (only if encrypted) | Public key committed in `tauri.conf.json` (`plugins.updater.pubkey`); `.github/workflows/release.yml` drafts a signed release |
| Pack catalog (`catalog.json` + `catalog.sig`) | Ed25519 | `ASSEMBLE_TEST_PRIVATE_KEY_PEM` (dev), production key in CI secrets | Public key shipped in `app.config.yaml` (`catalogPublicKey`); `.github/workflows/publish.yml` builds + signs |

Additional distribution secrets (names only, no values):

- **Windows code signing**: OV/EV certificate (`WINDOWS_CERTIFICATE` base64 PFX + `WINDOWS_CERTIFICATE_PASSWORD`), or Azure Key Vault / Azure Artifact Signing credentials.
- **macOS signing/notarization**: `APPLE_CERTIFICATE` (base64 `.p12`), `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `KEYCHAIN_PASSWORD`; notarization via App Store Connect API (`APPLE_API_ISSUER`, `APPLE_API_KEY`, `APPLE_API_KEY_PATH`) or Apple ID (`APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`).
- **GitHub**: `GITHUB_TOKEN` (automatic) and a `release-approval` environment with required reviewers.

The community-vs-official build separation and fork instructions are in `docs/SIGNING.md`; the detailed local runbook (including credential retrieval methods) is `docs/RELEASE.md`.
