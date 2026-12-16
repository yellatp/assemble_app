ALTER TABLE selection ADD COLUMN family_id TEXT;
ALTER TABLE selection ADD COLUMN domain_id TEXT;
ALTER TABLE selection ADD COLUMN root_pack TEXT;
CREATE TABLE IF NOT EXISTS diagnostic_answer (
  profile_id TEXT NOT NULL,
  specialization_id TEXT NOT NULL,
  question_id TEXT NOT NULL,
  competency TEXT NOT NULL,
  option_id TEXT NOT NULL,
  answered_at INTEGER NOT NULL,
  PRIMARY KEY (profile_id, specialization_id, question_id)
);
INSERT OR IGNORE INTO schema_migration (version, applied_at) VALUES (3, strftime('%s', 'now'));
