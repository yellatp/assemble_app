# Reference answer

The search uses a leading wildcard on the reference key. That predicate cannot use an index ordered by the normalized key, so the database scans every row. A read replica or a longer timeout only moves or hides the cost. A cache of every result grows without bound and serves stale data after writes.

The correct design stores a normalized key in an index and looks up an exact key. The service keeps the index current when records are added or changed. Exact lookups stop scanning the full table, at the cost of extra work on writes.

An index on the normalized key does not help suffix or substring searches. Those need a different access path, such as a full-text index, and should be a separate decision.

The remaining risk is normalization drift. The read and write paths must use the same trimming and case rules.
