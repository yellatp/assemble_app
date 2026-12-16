def run():
    service_module = service
    instance = service_module.TransferService()
    request = service_module.TransferRequest("pay-881", "25.00", "ACCT-2049")
    results = instance.process([request, request])
    assert len(results) == 2
    committed_ids = {
        result.transfer_id for result in results if result.status == "committed"
    }
    assert len(committed_ids) == 1
    assert results[0].transfer_id == results[1].transfer_id
    assert len(instance._writes) == 1
    return "retry produces one committed transfer"
