# Reference answer

The claim and the transfer were written independently. The gateway retried the same plan after an ambiguous response, so the healthcare commit and banking schedule ran again. The caller also sent a consent flag that the privacy service never recorded.

The correct design uses one plan key across both domains. The service stores the result under that key and returns it on retry. Before any write, it checks the consent ledger owned by the healthcare domain. A caller-supplied flag cannot replace that check.

A claim-only handoff leaves the two domains out of step. A time window narrows the bug but still permits a later duplicate. Disabling retries hides the ambiguous response instead of making the operation safe.

The remaining risk is partial failure after one domain commits. A production design needs an outbox or compensating action; this mission proves the shared key and consent check first.
