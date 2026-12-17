# ml-engineer

Machine Learning Engineer path (role `ai.ml-engineer`). Seven entry-level missions build the
from-scratch ML foundations — loss functions, fitting, gradients, evaluation and deployment.

1. `fitting-a-constant` — the loss function (not the data) decides which "average" a model learns.
2. `fitting-a-line` — least-squares linear regression in closed form.
3. `gradient-descent` — fit a line by iteratively stepping downhill on mean squared error.
4. `preprocessing-skew` — training scaled the features but serving did not.
5. `rare-class-recall` — accuracy hides poor recall on the rare class; choose the threshold.
6. `validate-input` — reject schema and range violations before scoring.
7. `drift-rollback` — read the drift evidence and decide investigate / retrain / roll back.

Missions use pure Python (no `numpy` in the sandbox) so they run in Assemble's Pyodide runner.
The three fitting missions carry real evidence: data samples, loss tables and a training log.
