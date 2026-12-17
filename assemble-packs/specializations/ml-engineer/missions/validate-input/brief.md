# Brief: Validate incoming data

Business question: how do we stop malformed inputs from reaching the model?

Audience: the serving platform team, who guard the prediction path.

Constraints: reject — do not silently fix — inputs that violate the schema or ranges in
`evidence/input_spec.md`. Use the synthetic dataset only.

Write `validate(data)` that returns a list of error strings for a dict with `income` and
`credit_score`, empty when the input is valid.
