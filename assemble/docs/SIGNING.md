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

The updater signing key is **developer-owned**: it lives in GitHub Actions Secrets, never in the
repository, and is never pushed to the remote. `TAURI_SIGNING_PRIVATE_KEY` and (only when the key is
encrypted) `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` are read from environment variables. In GitHub
Actions they come exclusively from GitHub Actions Secrets; `.github/workflows/release.yml` runs the
`release-approval` environment and passes `--config src-tauri/tauri.release.conf.json` to
`tauri build`.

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

A fork ships its own key and updater endpoint, independent of this project. One command sets the
whole thing up:

```sh
cd assemble && npm run setup:signing --workspace @assemble/app -- --endpoint=https://github.com/<your-owner>/<your-repo>/releases/latest/download/latest.json
```

`setup:signing` generates an Ed25519 key pair on the local machine
(`~/.assemble/dev/tauri-updater.key` by default) and writes a gitignored
`app/src-tauri/tauri.signing.local.json` holding the fork's public key and endpoint. The
`tauri:build:release` script then merges that override and signs with the local key automatically,
so no environment variables are needed. The committed `tauri.conf.json` (official public key) is
left untouched.

Manual equivalent (not usually needed): run `npx tauri signer generate -w <path>` and place the
public key and endpoint in a `tauri.signing.local.json` override.

Do not commit the private key or the `tauri.signing.local.json` file (both are gitignored). The
`tauri.release.conf.json` file is key-agnostic, so it works for any fork's key.

## Security invariants

- No private key, password, or secret value is committed to the repository.
- No signing credential appears in frontend code, logs, or build artifacts.
- `setup:signing` is the only key-generation entry point, and it is explicit and idempotent — it never
  runs as a silent side effect of `npm ci`, `build`, or `cargo`. A release build without a key fails
  with an explicit "no private key" error instead of producing unsigned updater artifacts.
- `plugins.updater.pubkey` is the only runtime trust anchor and is never weakened.

## Secrets (names only)

- `TAURI_SIGNING_PRIVATE_KEY` — Ed25519 updater private key (official releases).
- `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` — only when that key is encrypted.
- `GITHUB_TOKEN` — provided automatically by GitHub Actions.
- Catalog signing uses a separate Ed25519 key (`ASSEMBLE_TEST_PRIVATE_KEY_PEM` for dev); see
  `docs/VERSIONING.md`.

See also `docs/VERSIONING.md` (versioning + update/rollback). Windows/macOS code-signing and notarization credentials are named in `.github/workflows/release.yml` (owner-supplied secrets).
