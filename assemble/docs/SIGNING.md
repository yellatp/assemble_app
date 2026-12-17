# Signing and builds

Assemble separates **community builds** (no signing credentials) from **official signed
releases** (owner key via CI secrets). The Tauri updater public key is committed; the private key
never is.

## Two build paths

| Path | Command | `createUpdaterArtifacts` | Requires key? | Produces |
| --- | --- | --- | --- | --- |
| Community / local | `npm run build` (or `npm run tauri:build --workspace @assemble/app`) | `false` | No | Windows/macOS installers, no `latest.json`/`.sig` |
| Official release | `npm run tauri:build:release --workspace @assemble/app` (CI uses `release.yml`) | `true` | Yes (`TAURI_SIGNING_PRIVATE_KEY`) | Installers + signed `latest.json` + `.sig` |

- `app/src-tauri/tauri.conf.json` is the base config (committed) and sets
  `bundle.createUpdaterArtifacts: false`, so a clone builds cleanly with no secrets.
- `app/src-tauri/tauri.release.conf.json` is a committed **partial** config that only flips
  `bundle.createUpdaterArtifacts: true`. It is merged with the base via Tauri's `--config`
  (deep merge), so every other setting (targets, icons, resources, pubkey, endpoint) is unchanged.
- Runtime updater signature verification is unaffected: the public key stays committed in
  `plugins.updater.pubkey`, and `createUpdaterArtifacts` only controls build-time artifact
  generation.

## Official release

`TAURI_SIGNING_PRIVATE_KEY` and (only when the key is encrypted) `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
are read from environment variables. In GitHub Actions they come exclusively from GitHub Actions
Secrets; `.github/workflows/release.yml` runs the `release-approval` environment and passes
`--config src-tauri/tauri.release.conf.json` to `tauri build`.

The committed updater endpoint is `https://github.com/yellatp/assemble_app/releases/latest/download/latest.json`,
and the runtime check is wired in the About screen (`Check for updates`) through `app/src/update-api.ts`
(which degrades gracefully when the endpoint is unreachable).

Local official-style build (with your own key, not the project key):

```sh
export TAURI_SIGNING_PRIVATE_KEY="..."        # your Ed25519 key
# export TAURI_SIGNING_PRIVATE_KEY_PASSWORD="..."  # only if the key is encrypted
cd assemble && npm run tauri:build:release --workspace @assemble/app
```

## Forks and independent distributions

A fork ships its own key and updater endpoint, independent of this project.

1. Generate a key pair (the `-w` path is where the private key is written; keep it out of Git):
   ```sh
   cd assemble/app && npx tauri signer generate -w ~/.assemble/fork-updater.key
   ```
   This prints the public key.
2. Put the public key in `app/src-tauri/tauri.conf.json` under `plugins.updater.pubkey`.
3. Point `plugins.updater.endpoints` at your release URL (for example
   `https://github.com/<your-owner>/<your-repo>/releases/latest/download/latest.json`).
4. Set `TAURI_SIGNING_PRIVATE_KEY` (and password) in your own CI secrets and run
   `tauri:build:release`.

Do not commit the private key or password. The release config file is key-agnostic, so the same
`tauri.release.conf.json` works for any fork's key.

## Security invariants

- No private key, password, or secret value is committed to the repository.
- No signing credential appears in frontend code, logs, or build artifacts.
- Builds never generate, replace, or silently fall back on a signing key; a release build without a
  key fails with an explicit "no private key" error instead of producing unsigned updater artifacts.
- `plugins.updater.pubkey` is the only runtime trust anchor and is never weakened.

## Secrets (names only)

- `TAURI_SIGNING_PRIVATE_KEY` — Ed25519 updater private key (official releases).
- `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` — only when that key is encrypted.
- `GITHUB_TOKEN` — provided automatically by GitHub Actions.
- Catalog signing uses a separate Ed25519 key (`ASSEMBLE_TEST_PRIVATE_KEY_PEM` for dev); see
  `docs/VERSIONING.md`.

See also `docs/VERSIONING.md` (versioning + update/rollback) and the local runbook `docs/RELEASE.md`
for Windows/macOS code-signing and notarization credentials.
