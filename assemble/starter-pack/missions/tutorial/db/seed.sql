CREATE TABLE accounts (id TEXT PRIMARY KEY, display_name TEXT NOT NULL);
CREATE TABLE transfers (
  id TEXT PRIMARY KEY,
  idempotency_key TEXT,
  account_id TEXT NOT NULL,
  amount_cents INTEGER NOT NULL,
  created_at TEXT NOT NULL
);

INSERT INTO accounts (id, display_name) VALUES ('ACCT-2049', 'Synthetic Account 2049');

INSERT INTO transfers (id, idempotency_key, account_id, amount_cents, created_at)
VALUES ('txn-7719', NULL, 'ACCT-2049', 2500, '2026-11-26T09:14:03Z');
