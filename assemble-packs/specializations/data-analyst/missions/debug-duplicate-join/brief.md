# Brief: Debug a doubled revenue total

Business question: how much revenue did we actually earn last month?

Audience: the finance lead, who will report this number to the board.

Constraints: the total must match the `orders` table exactly; a single order may have more than
one attribution row, and each order must be counted once. Use the synthetic dataset only.

The existing report query (`evidence/revenue_query.sql`) sums order revenue after joining to
attributions, and the total comes out roughly double. Find the bug, then write
`summarize_revenue()` that returns the true `(order_count, total_revenue)`.
