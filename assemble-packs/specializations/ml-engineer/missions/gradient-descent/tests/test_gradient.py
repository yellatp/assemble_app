def run():
    x = [1.0, 2.0]
    y = [3.0, 5.0]
    d_slope, d_intercept = service.mse_gradient(x, y, 0.0, 0.0)
    assert abs(d_slope - (-13.0)) < 1e-9, f"expected d_slope -13.0, got {d_slope}"
    assert abs(d_intercept - (-8.0)) < 1e-9, f"expected d_intercept -8.0, got {d_intercept}"
    return "analytic gradient matches the hand-computed values"
