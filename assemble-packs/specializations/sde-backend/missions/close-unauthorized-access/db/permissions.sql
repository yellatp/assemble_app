CREATE TABLE access_grants (actor_id TEXT, record_id TEXT, role_name TEXT);
INSERT INTO access_grants VALUES ('ACTOR-2049', 'rec-200', 'viewer');
INSERT INTO access_grants VALUES ('ACTOR-2100', 'rec-100', 'viewer');
INSERT INTO access_grants VALUES ('ACTOR-2049', 'rec-100', 'none');
CREATE TABLE audit_events (actor_id TEXT, record_id TEXT, decision TEXT, reason TEXT);
