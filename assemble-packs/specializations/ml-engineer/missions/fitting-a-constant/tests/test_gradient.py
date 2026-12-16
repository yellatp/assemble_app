def run():
    y = [2, 3, 4, 5, 36]
    b = service.fit_gradient(y, 0.1, 5000)
    expected = sum(y) / len(y)
    assert abs(b - expected) < 1e-6, f"gradient descent should reach {expected}, got {b}"
    return "gradient descent reaches the mean"
