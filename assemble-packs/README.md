# Assemble content packs

This directory holds versioned content packs for the single Assemble desktop app. The app lives in the sibling `assemble/` directory of this same repository (single repo, remote `github.com/yellatp/assemble_app`).

The source of truth is [`../assemble/docs/SPEC.md`](../assemble/docs/SPEC.md). Pack rules are in [`AGENTS.md`](AGENTS.md).

Phase 5 content is present: `foundation.software`, `domain.sde`, `sde.backend` with its diagnostic, the `stop-duplicate-writes` mission template, the `general`, `banking` and `healthcare` sector packs with synthetic datasets, and `.github/workflows/validate.yml`.

Phase 6 added `.github/workflows/publish.yml` with manual approval and a local signed `.test-release/` catalog with ZIP archives for the fixed MVP path. The private test key stayed outside both repositories and was passed only through `ASSEMBLE_TEST_PRIVATE_KEY_PEM`.

Phase 7 added `paths.yaml`, pack display names, neutral marking and capability lists. The local `.test-release/` catalog was regenerated with an ephemeral key passed only through `ASSEMBLE_TEST_PRIVATE_KEY_PEM`; no remote publish was attempted.

Phase 9 added the `close-unauthorized-access` and `fix-slow-search` SDE Backend mission templates and the `patient-payment-plan` Banking plus Healthcare bridge mission. Bridge eligibility remains in pack data through `requires_sectors`. `pack-cli validate` and `pack-cli verify` both pass; critical tests fail on starter and pass on solution.

Later content added three offered role packs — `data-analyst` (5 missions), `data-scientist` (5 missions), `ml-engineer` (7 missions) — plus the `insurance` sector pack. See `specializations/*/README.md` and `docs/STATUS.md`.

Published catalog ZIPs omit `solution/` files and `build.solution`; authoring packs keep solutions so `pack-cli verify` can prove the reference path. No answer keys or reference answers are published in catalog assets.

The mission is one template rendered with sector vocabulary; there are no copied mission folders. All content is synthetic and no real patient, customer or financial records are used.

Pack content is licensed under CC BY-SA 4.0. See [`LICENSE`](LICENSE).

The workspace is pushed to `github.com/yellatp/assemble_app` (branch `main`). Signed catalog delivery and remote releases remain owner-provided (see `assemble/docs/SIGNING.md`).
