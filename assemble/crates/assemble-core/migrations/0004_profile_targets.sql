ALTER TABLE profile ADD COLUMN status TEXT NOT NULL DEFAULT 'student' CHECK (status IN ('student', 'graduate', 'career_switcher', 'professional'));
ALTER TABLE profile ADD COLUMN avatar_color TEXT NOT NULL DEFAULT 'orange' CHECK (avatar_color IN ('orange', 'teal', 'yellow', 'navy'));
ALTER TABLE profile ADD COLUMN weekly_hours INTEGER NOT NULL DEFAULT 4 CHECK (weekly_hours BETWEEN 1 AND 40);
ALTER TABLE profile ADD COLUMN updated_at TEXT;
UPDATE profile SET created_at = strftime('%Y-%m-%dT%H:%M:%SZ', created_at, 'unixepoch') WHERE typeof(created_at) = 'integer';
INSERT INTO profile (id, display_name, created_at, status, avatar_color, weekly_hours, updated_at)
SELECT lower(hex(randomblob(4)) || '-4' || substr(hex(randomblob(2)), 2) || '-a' || substr(hex(randomblob(2)), 2) || '-' || hex(randomblob(6))), 'Local Learner', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), 'student', 'orange', 4, NULL
WHERE NOT EXISTS (SELECT 1 FROM profile)
  AND (EXISTS (SELECT 1 FROM attempt) OR EXISTS (SELECT 1 FROM selection));
UPDATE attempt SET profile_id = (SELECT id FROM profile ORDER BY created_at, id LIMIT 1)
WHERE NOT EXISTS (SELECT 1 FROM profile p WHERE p.id = attempt.profile_id);
CREATE TABLE IF NOT EXISTS app_setting (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS target (
  id TEXT PRIMARY KEY,
  profile_id TEXT NOT NULL REFERENCES profile(id) ON DELETE CASCADE,
  specialization_id TEXT NOT NULL,
  experience_band TEXT NOT NULL CHECK (experience_band IN ('foundation', 'entry', 'practitioner', 'advanced')),
  primary_sector TEXT,
  secondary_sector TEXT,
  target_date TEXT,
  position INTEGER NOT NULL,
  created_at TEXT NOT NULL,
  archived_at TEXT,
  CHECK (primary_sector IS NOT NULL OR secondary_sector IS NULL),
  CHECK (primary_sector IS NULL OR secondary_sector IS NULL OR primary_sector <> secondary_sector)
);
DROP TABLE IF EXISTS migration_target_ids;
CREATE TEMP TABLE migration_target_ids (
  source_profile_id TEXT PRIMARY KEY,
  target_id TEXT NOT NULL
);
INSERT INTO migration_target_ids (source_profile_id, target_id)
SELECT s.profile_id, lower(hex(randomblob(4)) || '-4' || substr(hex(randomblob(2)), 2) || '-a' || substr(hex(randomblob(2)), 2) || '-' || hex(randomblob(6)))
FROM selection s
WHERE NOT EXISTS (SELECT 1 FROM target);
INSERT INTO target (id, profile_id, specialization_id, experience_band, primary_sector, secondary_sector, target_date, position, created_at, archived_at)
SELECT m.target_id,
       CASE WHEN EXISTS(SELECT 1 FROM profile p WHERE p.id = s.profile_id)
            THEN s.profile_id
            ELSE (SELECT id FROM profile ORDER BY created_at, id LIMIT 1) END,
       s.specialization_id,
       lower(s.experience_band),
       s.primary_sector,
       s.secondary_sector,
       NULL,
       (SELECT COUNT(*) FROM selection earlier WHERE earlier.rowid <= s.rowid) - 1,
       strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
       NULL
FROM selection s
JOIN migration_target_ids m ON m.source_profile_id = s.profile_id;
INSERT OR REPLACE INTO app_setting (key, value)
SELECT 'active_target_id', m.target_id
FROM selection s
JOIN migration_target_ids m ON m.source_profile_id = s.profile_id
WHERE s.active = 1
ORDER BY s.rowid
LIMIT 1;
INSERT OR REPLACE INTO app_setting (key, value)
SELECT 'path_family_id:' || effective_profile_id, family_id
FROM (
  SELECT s.family_id,
         CASE WHEN EXISTS(SELECT 1 FROM profile p WHERE p.id = s.profile_id)
              THEN s.profile_id
              ELSE (SELECT id FROM profile ORDER BY created_at, id LIMIT 1) END AS effective_profile_id
  FROM selection s
)
WHERE family_id IS NOT NULL;
INSERT OR REPLACE INTO app_setting (key, value)
SELECT 'path_domain_id:' || effective_profile_id, domain_id
FROM (
  SELECT s.domain_id,
         CASE WHEN EXISTS(SELECT 1 FROM profile p WHERE p.id = s.profile_id)
              THEN s.profile_id
              ELSE (SELECT id FROM profile ORDER BY created_at, id LIMIT 1) END AS effective_profile_id
  FROM selection s
)
WHERE domain_id IS NOT NULL;
INSERT OR REPLACE INTO app_setting (key, value)
SELECT 'path_root_pack:' || effective_profile_id, root_pack
FROM (
  SELECT s.root_pack,
         CASE WHEN EXISTS(SELECT 1 FROM profile p WHERE p.id = s.profile_id)
              THEN s.profile_id
              ELSE (SELECT id FROM profile ORDER BY created_at, id LIMIT 1) END AS effective_profile_id
  FROM selection s
)
WHERE root_pack IS NOT NULL;
DROP TABLE migration_target_ids;
CREATE INDEX IF NOT EXISTS index_target_profile ON target(profile_id, archived_at, position);
INSERT OR IGNORE INTO schema_migration (version, applied_at) VALUES (4, strftime('%s', 'now'));
