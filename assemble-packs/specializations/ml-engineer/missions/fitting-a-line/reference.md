# Reference answer

Least squares returns the line that minimizes the sum of squared vertical errors. For the
given data the slope is `2` and the intercept is `1` (`y = 2x + 1`). The slope is the price
increase per unit of size; the intercept is the predicted price at size zero. A single
extreme `y` outlier pulls the slope toward it because squared errors amplify large residuals.
