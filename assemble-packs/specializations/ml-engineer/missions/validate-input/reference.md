# Reference answer

`validate` rejects missing keys, non-numeric `income`, booleans, and out-of-range values
(`income` outside 0-1000000, `credit_score` outside 300-850). Valid input such as
`{"income": 50000, "credit_score": 600}` returns an empty list.
