CREATE INDEX IF NOT EXISTS index_attempt_mission_version ON attempt(mission_version);
CREATE INDEX IF NOT EXISTS index_attempt_pack_version ON attempt(pack_version);
CREATE INDEX IF NOT EXISTS index_installed_pack_state ON installed_pack(state);
INSERT OR IGNORE INTO schema_migration (version, applied_at) VALUES (2, strftime('%s', 'now'));
