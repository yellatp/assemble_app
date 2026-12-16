# end-to-end tests

`smoke.test.ts` is the cross-repository smoke suite: it runs the real `pack-cli validate` and
`pack-cli verify` commands against the sibling `assemble-packs/` content repository, exercising the
shared schemas and the same Python/SQL runtime the app uses. It runs as the `@assemble/e2e` npm
workspace through the root `npm test` command.

Installed-app GUI proof (onboarding, targets, mission play) is recorded through UI Automation in
`docs/ACCEPTANCE.md` with logs under `docs/fixes/logs/`.