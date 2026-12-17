def run():
    assert service.predict(80000, 700) == 1, "expected approved for income 80000, score 700"
    assert service.predict(30000, 500) == 0, "expected not approved for income 30000, score 500"
    assert service.predict(60000, 650) == 1, "expected approved for income 60000, score 650"
    return "preprocessing is correct"
