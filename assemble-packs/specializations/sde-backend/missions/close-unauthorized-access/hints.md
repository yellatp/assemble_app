# Hints

## Hint 1

Compare the role in the request log with the grants in `db/permissions.sql`. Which one is stored by the service?

## Hint 2

Look at `can_access` in `service.py`. What decision would it make for a caller who claims a role but has no grant for that record?

## Hint 3

A hidden endpoint does not authorize a request. Check the actor and record pair on the server, then write an audit event for both allow and deny.
