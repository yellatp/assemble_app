def run():
    x = [1, 2, 3, 4, 5]
    y = [3, 5, 7, 9, 11]
    slope, intercept = service.fit_line(x, y)
    assert abs(slope - 2.0) < 1e-6, f"expected slope 2, got {slope}"
    assert abs(intercept - 1.0) < 1e-6, f"expected intercept 1, got {intercept}"
    return "least squares fits the line"
