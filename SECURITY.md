# Security policy

## Reporting a vulnerability

The private contact address is **to be decided**. Do not open a public issue for a vulnerability
until that address exists.

Once decided, the maintainer will publish the address here.

## Security model

- Logs stay on the device; the app sends no telemetry.
- Learner data stays in the operating system's app data folder.
- Learner code runs in an isolated worker with no Tauri commands, file-system or network access.
- Packs are data, verified against the signed catalog before activation, and never ship language
  runtimes.
- Mission material uses synthetic data only.
- The catalog public key ships with the app; private keys stay in CI secrets and are never
  committed.
- AI runs only through remote providers with a user-supplied key in the OS keychain; it never sees
  the answer key, reference answer, hints, or solution.

See [`assemble/docs/SECURITY_MODEL.md`](assemble/docs/SECURITY_MODEL.md) for the full model.
