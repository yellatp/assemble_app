# Reference answer

Squared error is minimized by the **mean** (here `10`); absolute error is minimized by the
**median** (here `4`). The loss function, not the data, decides which "average" the model
learns. Squared error is sensitive to outliers because large errors are squared; absolute
error is robust because every residual counts equally. Gradient descent on mean squared
error converges to the mean.
