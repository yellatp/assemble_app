def run():
    pred = service.predict_line(2.0, 1.0, [1, 2, 3])
    assert pred == [3.0, 5.0, 7.0], f"expected [3.0, 5.0, 7.0], got {pred}"
    return "predicts along the line"
