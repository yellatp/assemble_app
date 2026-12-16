def run():
    x = [1, 2, 3, 4, 5]
    y = [3, 5, 7, 9, 11]
    slope, intercept = service.fit_line_gd(x, y)
    assert abs(slope - 2.0) < 0.01, f"expected slope ~2.0, got {slope}"
    assert abs(intercept - 1.0) < 0.01, f"expected intercept ~1.0, got {intercept}"
    return "gradient descent converges to the least-squares line"
