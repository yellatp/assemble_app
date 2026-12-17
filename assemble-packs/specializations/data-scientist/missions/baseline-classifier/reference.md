# Reference answer

On the 30% test set the "always no default" baseline gets 90% accuracy, but recall and F1 are 0 —
it never predicts a default. Accuracy alone is misleading for this imbalanced class, which is why
recall/F1 matter.
