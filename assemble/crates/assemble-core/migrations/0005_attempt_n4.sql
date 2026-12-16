ALTER TABLE attempt ADD COLUMN specialization_id TEXT;
ALTER TABLE attempt ADD COLUMN experience_band TEXT;
ALTER TABLE attempt ADD COLUMN completed_at TEXT;
ALTER TABLE attempt ADD COLUMN assisted INTEGER NOT NULL DEFAULT 0;
UPDATE attempt SET assisted = 1 WHERE hints_used > 0;
INSERT OR IGNORE INTO schema_migration (version, applied_at) VALUES (5, strftime('%s', 'now'));
