CREATE TABLE payment_plans (plan_key TEXT PRIMARY KEY, claim_id TEXT, amount TEXT);
CREATE TABLE claim_commits (claim_id TEXT, status TEXT);
CREATE TABLE transfer_schedules (plan_key TEXT, status TEXT);
INSERT INTO claim_commits VALUES ('claim-410', 'committed');
INSERT INTO transfer_schedules VALUES ('plan-410', 'scheduled');
CREATE TABLE consent_records (claim_id TEXT, recorded BOOLEAN);
INSERT INTO consent_records VALUES ('claim-410', TRUE);
