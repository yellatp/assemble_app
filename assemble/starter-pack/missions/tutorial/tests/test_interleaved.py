def run():
    service_module = service
    instance = service_module.TransferService()
    requests = [
        service_module.TransferRequest("pay-881", "25.00", "ACCT-2049"),
        service_module.TransferRequest("pay-881", "25.00", "ACCT-2049"),
        service_module.TransferRequest("pay-882", "40.00", "ACCT-2049"),
    ]
    instance.process(requests)
    pay_881_writes = [write for write in instance._writes if write[0] == "pay-881"]
    pay_882_writes = [write for write in instance._writes if write[0] == "pay-882"]
    assert len(pay_881_writes) == 1
    assert len(pay_882_writes) == 1
    assert len(instance._writes) == 2
    return "interleaved requests produce one write per key"
