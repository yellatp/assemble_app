# Reference answer

Serving passed raw income and credit_score while training used scaled values, so the model saw
inputs on a completely different scale. The fix is to scale inside `predict`:
`income / 100000` and `credit_score / 800`, then apply `0.6*income_scaled + 0.4*score_scaled >= 0.6`.
