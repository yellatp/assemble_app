# Brief: Did the early stop fool us?

Business question: did the treatment actually lift conversion?

Audience: the product lead, who will decide whether to ship the change.

Constraints: evaluate on the full dataset, not the early peek; a small lift on this sample is
within random variation. Use the synthetic dataset only.

The team stopped the test early when treatment looked ahead (`evidence/peek_log.md`). Write
`experiment_summary()` returning `(control_rate, treated_rate, lift)` over the full data and say
whether the result is trustworthy.
