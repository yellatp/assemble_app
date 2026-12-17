# Hints

## Hint 1
Split the rows into a 70% training set and a 30% holdout set.

## Hint 2
Threshold a feature at its training-set mean; predict `converted = 1` above the threshold.

## Hint 3
A feature that copies the target gives holdout accuracy 1.0 — that is leakage.
