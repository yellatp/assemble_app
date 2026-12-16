def run():
    service_module = service
    instance = service_module.PaymentPlanService()
    request = service_module.PaymentPlanRequest("plan-410", "claim-410", "120.00", True)
    results = instance.coordinate([request, request])
    assert len(results) == 2
    assert results[0].status == "scheduled"
    assert results[0] is results[1]
    assert len(instance._plans) == 1
    return "retry creates one payment plan"
