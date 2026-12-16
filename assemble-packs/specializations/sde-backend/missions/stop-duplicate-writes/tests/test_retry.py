def run():
    service_module = service
    instance = service_module.WriteService()
    request = service_module.WriteRequest("pay-881", "25.00", "ACTOR-2049")
    results = instance.process([request, request])
    assert len(results) == 2
    committed_ids = {
        result.write_id for result in results if result.status == "committed"
    }
    assert len(committed_ids) == 1
    assert results[0].write_id == results[1].write_id
    assert len(instance._writes) == 1
    return "retry produces one committed write"
