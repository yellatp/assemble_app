# GitHub workflows

All workflows are local files only. No remote repository exists, so no GitHub-hosted run has been verified.

- `ci.yml` runs type checks, lint and tests on Windows, then builds Tauri installers on Windows x64, macOS arm64 and macOS x64. It uploads bundles as workflow artifacts and does not create releases.
- `security.yml` checks dependency audits and scans tracked source for secret-like patterns.
- `release.yml` is a manual `workflow_dispatch` release workflow added in Phase 9. It uses the `release-approval` environment, builds Windows x64 plus macOS arm64/x64 with pinned Node and Rust versions, creates a draft release with `tauri-apps/tauri-action@v1`, and uploads `latest.json`, bundles and updater `.sig` artifacts. It does not publish immediately.

`release.yml` expects `GITHUB_TOKEN`, `TAURI_SIGNING_PRIVATE_KEY` and optional `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` as CI secrets. The updater endpoint remains a placeholder until the owner supplies the real repository. Windows certificate signing and macOS notarization are documented in `docs/RELEASE.md` but are not wired into the workflow.

Local signed Windows bundles were verified with a development key outside both repositories; see `docs/fixes/logs/FIX-0049-VERIFY-2.log`. Remote CI, remote release creation, Windows code signing and macOS notarization remain not verified.
