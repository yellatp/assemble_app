def run():
    service_module = service
    instance = service_module.TransferService()
    requests = [
        service_module.TransferRequest("pay-881", "25.00", "ACCT-2049"),
        service_module.TransferRequest("pay-881", "35.00", "ACCT-2049"),
    ]
    try:
        instance.process(requests)
    except ValueError:
        return "reused key with a different payload is rejected"
    raise AssertionError("reused key with a different payload was accepted")
