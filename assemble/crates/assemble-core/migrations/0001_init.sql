CREATE TABLE IF NOT EXISTS schema_migration (
  version INTEGER PRIMARY KEY,
  applied_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS profile (
  id TEXT PRIMARY KEY,
  display_name TEXT NOT NULL,
  created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS selection (
  profile_id TEXT PRIMARY KEY,
  specialization_id TEXT NOT NULL,
  experience_band TEXT NOT NULL,
  primary_sector TEXT,
  secondary_sector TEXT,
  active INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS catalog_state (
  catalog_version INTEGER PRIMARY KEY,
  fetched_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS installed_pack (
  pack_id TEXT PRIMARY KEY,
  type TEXT NOT NULL,
  version TEXT NOT NULL,
  sha256 TEXT NOT NULL,
  state TEXT NOT NULL,
  installed_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS attempt (
  id TEXT PRIMARY KEY,
  profile_id TEXT NOT NULL,
  mission_id TEXT NOT NULL,
  mission_version TEXT NOT NULL,
  pack_version TEXT NOT NULL,
  sector_id TEXT,
  step TEXT NOT NULL,
  hints_used INTEGER NOT NULL DEFAULT 0,
  started_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  completed INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS submission (
  attempt_id TEXT NOT NULL,
  step TEXT NOT NULL,
  payload_json TEXT NOT NULL,
  is_scored INTEGER NOT NULL,
  created_at INTEGER NOT NULL,
  PRIMARY KEY (attempt_id, step)
);

CREATE TABLE IF NOT EXISTS check_result (
  attempt_id TEXT NOT NULL,
  test_id TEXT NOT NULL,
  passed INTEGER NOT NULL,
  output TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  PRIMARY KEY (attempt_id, test_id)
);

CREATE TABLE IF NOT EXISTS score (
  attempt_id TEXT NOT NULL,
  dimension TEXT NOT NULL,
  value REAL NOT NULL,
  self_reviewed INTEGER NOT NULL,
  created_at INTEGER NOT NULL,
  PRIMARY KEY (attempt_id, dimension)
);

CREATE TABLE IF NOT EXISTS competency_state (
  profile_id TEXT NOT NULL,
  competency_id TEXT NOT NULL,
  level TEXT NOT NULL,
  updated_at INTEGER NOT NULL,
  PRIMARY KEY (profile_id, competency_id)
);

INSERT OR IGNORE INTO schema_migration (version, applied_at) VALUES (1, strftime('%s', 'now'));
