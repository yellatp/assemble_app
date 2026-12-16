# Brief: Fix slow {{entity.write}} search

You are the backend engineer on call. The team reports that looking up one {{entity.write}} by its reference takes longer as the table grows. The query plan shows a scan of every row.

Your job:

1. Inspect the service and the initial request log.
2. Request the query plan because one useful fact is missing.
3. Cite at least two evidence lines and name the root cause.
4. Choose a design with a clear query and write trade-off.
5. Edit `service.py` so all supplied tests pass.
6. Defend the design and write a short stakeholder report.

Constraints:

- Synthetic records only.
- Exact reference lookups must stay correct after new records are added.
- A leading wildcard search cannot use a key index.
- The fix must not cache every result forever.
