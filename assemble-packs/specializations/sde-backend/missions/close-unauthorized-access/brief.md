# Brief: Close unauthorized {{entity.write}} access

You are the backend engineer on call. A synthetic {{entity.actor}} could read a {{entity.write}} owned by a different {{entity.actor}}. The service accepted a role supplied by the caller.

Your job:

1. Inspect the service and the initial request log.
2. Request the access log because one useful fact is missing.
3. Cite at least two evidence lines and name the root cause.
4. Choose a design that checks server-side grants and records each decision.
5. Edit `service.py` so all supplied tests pass.
6. Defend the design and write a short security report.

Constraints:

- Synthetic grants and records only.
- Callers may send any role string.
- A foreign record must be denied even when the caller claims an admin role.
- Every decision needs an audit entry with a reason.
