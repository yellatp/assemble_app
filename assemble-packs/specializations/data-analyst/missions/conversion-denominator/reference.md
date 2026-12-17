# Reference answer

`AVG(converted)` drops the 24 NULL rows from both the numerator and the denominator, so the
reported rate (0.3333) is too high. Treating NULL as not converted gives 72 conversions over
240 sessions — a true rate of 0.30.
