# Hints

## Hint 1

Compare `db/query.sql` with the query plan. Which part of the predicate prevents the index from being used?

## Hint 2

Look at `search` in `service.py`. What value tracks how many records were scanned, and what should it be for an indexed lookup?

## Hint 3

An index must be updated when a record is added or changed. A result cache never expires, and a replica still runs the same scan.
