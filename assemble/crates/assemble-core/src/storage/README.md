# core storage modules

`mod.rs` opens the SQLite database with bundled `rusqlite`, applies migrations, and persists profiles, bundle selections, catalog state, installed packs, answers, submissions, check results, scores, competency state and hints. Backup and restore are planned for Phase 8.
