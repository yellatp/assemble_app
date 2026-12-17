def run():
    assert service.validate({"income": 50000, "credit_score": 600}) == []
    assert "income is out of range" in service.validate({"income": -100, "credit_score": 600})
    assert "income must be a number" in service.validate({"income": "abc", "credit_score": 600})
    assert "income must be a number" in service.validate({"income": True, "credit_score": 600})
    assert "credit_score is out of range" in service.validate({"income": 50000, "credit_score": 9999})
    assert "credit_score is missing" in service.validate({"income": 50000})
    return "validation is correct"
