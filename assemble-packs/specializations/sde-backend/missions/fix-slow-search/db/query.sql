SELECT reference, title FROM records WHERE reference LIKE '%inv-2049%';
CREATE INDEX idx_record_reference ON records(reference);
SELECT reference, title FROM records WHERE title LIKE 'Invoice%';
ANALYZE records;
SELECT count(*) FROM records;
