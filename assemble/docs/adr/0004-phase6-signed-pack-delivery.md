# ADR-0004: Phase 6 signed pack delivery

- Status: Accepted
- Date: 2026-11-26
- Phase: 6
- Owner: Project owner
- Related FIX or decision: Phase 6 approval

## Context

Phase 5 renders authored packs from the sibling repository, but it has no signed catalog, Downloads install path, activation state, update/removal lifecycle or offline bundle import. The spec requires GitHub Releases-style pack delivery, Ed25519 catalog signing, SHA-256 pack checks, dependency resolution, staging, safe unpack, atomic activation and offline play after a user-started download. Every failed check must leave the current installed packs unchanged.

The trusted Rust core already owns pack parsing and mission views. ADR-0001 says catalog and signing state remain in Rust and that `pack-cli` may call a thin process boundary; this ADR keeps signing and publishing operations in `pack-cli` for release tooling while the app performs verification and activation in Rust.

## Choice

- Add a signed catalog schema and `pack-cli sign`/`pack-cli publish` commands. The catalog contains `catalog_version`, pack id, type, version, min app version, dependencies, URL, SHA-256 and size. The signature is a detached Ed25519 signature over the canonical catalog bytes.
- Use a throwaway test signing key generated outside the repositories and supplied through an environment variable. The private key is never committed. The public key ships in app config for the test catalog.
- Use a local test release repository under `assemble-packs/.test-release/` for proof. No remote repository is created and no publish is run until the owner explicitly approves that target.
- Add Rust catalog verification and install modules. The app fetches a catalog with a bounded HTTP client, verifies the Ed25519 signature, rejects older catalog versions, resolves dependencies from the catalog, downloads each pack to a staging directory, verifies SHA-256 and size, checks minimum app version, and unpacks only safe relative paths within an archive size limit.
- Persist catalog state and installed pack state in SQLite with a new migration. Activation is atomic: staging is fully verified and unpacked first, then the active pack directory is swapped; any failure deletes staging and leaves the active set untouched.
- Implement update, removal and offline bundle import through the same verifier. Updates keep the old active version until attempts using it are closed. Removal requires confirmation and refuses to remove a pack that other installed packs depend on. Offline bundles contain the catalog, signature and packs and run through the same checks.
- Add a basic Downloads screen that starts the fixed MVP path install and displays progress, success and failure states. Path choice, sectors and diagnostic remain Phase 7; Phase 6 uses the fixed MVP selection from the spec in app-side delivery configuration.
- Add tests for every failure row: no network, interrupted download, bad signature, checksum mismatch, newer-app requirement, insufficient disk space, update with open attempts, removal with progress retained, removal blocked by dependents and offline import.
- Add `assemble-packs/.github/workflows/publish.yml` with a manual `workflow_dispatch` approval step. Remote workflow execution stays unverified until a remote repository exists.

Alternatives considered:

- Let the webview fetch and unzip packs: rejected because the webview is not a trust boundary and the spec requires Rust ownership.
- Use npm to deliver packs: rejected because the spec requires no developer tools for learners.
- Commit the test private key: rejected because private keys never enter the repository.
- Reuse the Phase 5 local-pack loader as the delivery path: rejected because it bypasses signatures, checksums, staging, dependency resolution and activation.
- Publish to a real GitHub repository for proof: rejected unless the owner provides the repository; a local test release repository satisfies the Phase 6 proof without an unapproved remote.

## Consequences

- The Downloads screen can install the fixed MVP path from a signed test catalog and the app can play it with networking disabled.
- A new SQLite migration and new Tauri commands change the Rust/frontend boundary, so Rust, TypeScript and UI tests must be updated together.
- The test catalog remains local until the owner approves a remote target; remote GitHub Actions runs remain not verified.
- Full proof requires unit/failure tests, `npm test`, `npm run typecheck`, `npm run lint`, `npm run build`, a clean install against the local test release repository, and an offline play check after network disable.

## Approval

Accepted by the project owner on 2026-11-26 with no changes. The proof publish target is the local `assemble-packs/.test-release/` directory, and the test signing key is generated ephemerally outside the repositories and passed through the environment.
