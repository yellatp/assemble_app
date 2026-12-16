def run():
    y = [2, 3, 4, 5, 36]
    b = service.fit_absolute(y)
    assert b == 4, f"median of {y} is 4, got {b}"
    return "absolute error picks the median"
