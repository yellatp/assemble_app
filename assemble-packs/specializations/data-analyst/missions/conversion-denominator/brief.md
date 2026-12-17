# Brief: Fix a conversion rate

Business question: what share of sessions actually converted last week?

Audience: the growth lead, who decides where to spend acquisition budget.

Constraints: a NULL `converted` value means tracking was lost and the session must be counted as
not converted; the denominator is all sessions. Use the synthetic dataset only.

The existing report uses `AVG(converted)` (see `evidence/conversion_query.sql`), which silently
drops the NULL rows. Find the bug and write `conversion_summary()` returning
`(total_sessions, conversions, conversion_rate)`.
