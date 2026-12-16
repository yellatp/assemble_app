def run():
    service_module = service
    instance = service_module.WriteService()
    requests = [
        service_module.WriteRequest("pay-881", "25.00", "ACTOR-2049"),
        service_module.WriteRequest("pay-881", "25.00", "ACTOR-2049"),
        service_module.WriteRequest("pay-882", "40.00", "ACTOR-2049"),
    ]
    instance.process(requests)
    pay_881_writes = [write for write in instance._writes if write[0] == "pay-881"]
    pay_882_writes = [write for write in instance._writes if write[0] == "pay-882"]
    assert len(pay_881_writes) == 1
    assert len(pay_882_writes) == 1
    assert len(instance._writes) == 2
    return "interleaved requests produce one write per key"
