def run():
    y = [2, 3, 4, 5, 36]
    b = service.fit_squared(y)
    expected = sum(y) / len(y)
    assert abs(b - expected) < 1e-6, f"expected {expected}, got {b}"
    return "squared error picks the mean"
