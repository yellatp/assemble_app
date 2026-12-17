def run():
    result = service.summarize()
    assert result is not None, f"expected a result, got {result}"
    # CHANGE-ME: at least two assertions including an edge case.
    return "CHANGE-ME"
