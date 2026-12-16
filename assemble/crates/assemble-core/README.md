# assemble-core

The shared Rust core crate.

Implemented through Phase 5:

- `error.rs`: shared error type for the core crate.
- `config.rs`: typed `AppConfig` parsing and loading with `noyalib`.
- `packs`: typed universal and optional pack fields, mission rendering, sanitized views and an in-memory mission registry.
- `scoring`: thinking, judgment and practical scoring with evidence-aware hints.
- `storage`: SQLite migrations, profiles, attempts with sector identity, submissions, check results and competency state.
- `tests/config.rs`, `tests/starter_pack.rs` and `tests/content_packs.rs`: config, starter-mission, composition, registry and storage integration tests.

Catalog, verification and pack installation remain planned for Phase 6.
