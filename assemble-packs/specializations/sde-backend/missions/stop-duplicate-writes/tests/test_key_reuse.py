def run():
    service_module = service
    instance = service_module.WriteService()
    requests = [
        service_module.WriteRequest("pay-881", "25.00", "ACTOR-2049"),
        service_module.WriteRequest("pay-881", "35.00", "ACTOR-2049"),
    ]
    try:
        instance.process(requests)
    except ValueError:
        return "reused key with a different payload is rejected"
    raise AssertionError("reused key with a different payload was accepted")
