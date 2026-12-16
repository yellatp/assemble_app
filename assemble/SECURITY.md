# Security policy

## Reporting a vulnerability

The private contact address is **to be decided**. Do not open a public issue for a vulnerability until that address exists.

Once decided, the maintainer will publish the address here and in `SECURITY.md` for content packs if needed.

## Security model

- Logs stay on the device. The app sends no telemetry.
- Learner data stays in the operating system's app data folder.
- Learner code runs in an isolated worker with no Tauri commands, file system or network access.
- Packs are data, are verified against the signed catalog before activation and never ship language runtimes.
- Mission material uses synthetic data only.
- The catalog public key ships with the app; private keys stay in CI secrets and are never committed.

See [`docs/SECURITY_MODEL.md`](docs/SECURITY_MODEL.md) for the full model. Some controls are planned for later phases and are marked as such.
