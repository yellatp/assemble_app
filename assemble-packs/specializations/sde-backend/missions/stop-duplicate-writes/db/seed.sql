CREATE TABLE actors (id TEXT PRIMARY KEY, display_name TEXT NOT NULL);
CREATE TABLE writes (
  id TEXT PRIMARY KEY,
  idempotency_key TEXT,
  actor_id TEXT NOT NULL,
  amount_cents INTEGER NOT NULL,
  created_at TEXT NOT NULL
);

INSERT INTO actors (id, display_name) VALUES ('ACTOR-2049', 'Synthetic Actor 2049');

INSERT INTO writes (id, idempotency_key, actor_id, amount_cents, created_at)
VALUES ('txn-7719', NULL, 'ACTOR-2049', 2500, '2026-11-26T09:14:03Z');
