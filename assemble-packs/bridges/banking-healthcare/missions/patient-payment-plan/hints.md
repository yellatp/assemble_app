# Hints

## Hint 1

Compare the repeated `plan-410` entries in `logs/payments.log`. What key could make both domains recognize one logical plan?

## Hint 2

Look at `coordinate` in `service.py`. What does it trust as evidence of consent, and where is that evidence stored?

## Hint 3

A time window still allows a later retry to duplicate. Store the plan result under one key and check recorded consent before any commit or transfer.
