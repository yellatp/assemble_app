# Reference answer

Accuracy fell from 0.95 to 0.82 (a 0.13 drop) while the drift score rose to 0.65. The data has
drifted, so the right first move is to investigate what changed before rolling back or retraining
— retraining on drifted data without understanding it can bake the same problem back in.
