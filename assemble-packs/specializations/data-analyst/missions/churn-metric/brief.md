# Brief: Choose a churn metric and chart

Business question: how many customers are we losing, and is churn getting worse?

Audience: the retention team, who will act on the trend.

Constraints: the metric must be a rate (cancellations over total subscriptions), and the chart
must not exaggerate small changes. Use the synthetic dataset only.

The existing dashboard chart (`evidence/chart_spec.md`) plots churn on a y-axis from 20% to 25%,
which makes a small change look large. Choose the right metric and chart, then write
`churn_summary()` returning `(total_subscriptions, cancelled, churn_rate)`.
