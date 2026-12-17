# Brief: Explain the jump in average order value

Business question: did our customers actually start spending more this month?

Audience: the pricing team, who will set next quarter's plans.

Constraints: compare like-for-like; a few huge orders and a shift toward enterprise customers can
move the overall average without any real change per customer. Use the synthetic dataset only.

The overall average order value rose this month. Compute per-month `(count, mean, median, range)`
with `month_stats(month)` and explain whether the increase is real or a distortion.
