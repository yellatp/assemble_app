# Reference answer

At a 0.9 threshold the model has precision 1.0 but recall only 0.25 — it catches just 5 of 20
frauds, so 96% accuracy hides that it misses most fraud. At a 0.5 threshold it catches all 20
frauds (recall 1.0) with no false alarms on this data. For a rare class, choose the threshold
from precision/recall, not accuracy.
