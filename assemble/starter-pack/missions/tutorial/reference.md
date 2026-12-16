# Reference answer

The retry was processed as a new transfer. The first request committed, the gateway returned a timeout after the commit, and the client retried the same key. The service did not store the key, so the second request created another transfer.

The correct design stores the client idempotency key with each committed transfer under a unique constraint. On retry, the service returns the original result. If the same key arrives with a different amount or account, the service rejects it with a conflict response. A unique constraint closes the race between two interleaved requests; a read-then-write check does not.

A time window is weaker because matching requests after the window still duplicate, and equal amounts can be legitimate separate payments. Using a client request ID can work only when the caller guarantees the same identity semantics as an idempotency key. Disabling retries hides the failure instead of fixing it.

The remaining risk is key hygiene: clients must generate stable keys for the lifetime of one logical payment. The service should log conflicts and alert on repeated key reuse.
