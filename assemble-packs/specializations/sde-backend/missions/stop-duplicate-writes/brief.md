# Brief: Stop duplicate {{entity.write_plural}}

You are the backend engineer on call. The operations lead reports that one {{entity.actor}} saw two {{entity.write_plural}} for a single request after the client retried a timeout.

Your job:

1. Inspect the service and the initial request log.
2. Request the gateway log because one useful fact is missing.
3. Cite at least two evidence lines and name the root cause.
4. Choose a design that prevents a retry from creating a second committed {{entity.write}}.
5. Edit `service.py` so all supplied tests pass.
6. Defend the design and write a short stakeholder report.

Constraints:

- Synthetic records only.
- Client retries are expected and cannot be disabled.
- A reused key with a different amount must be rejected, not silently accepted.
- The fix must work under interleaved requests.
