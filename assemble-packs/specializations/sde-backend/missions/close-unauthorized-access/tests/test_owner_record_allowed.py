def run():
    service_module = service
    instance = service_module.AccessService()
    request = service_module.AccessRequest("ACTOR-2049", "viewer", "rec-200")
    result = instance.can_access(request)
    assert result.allowed is True
    assert instance._audit[-1] == ("ACTOR-2049", "rec-200", "allow", "stored-grant")
    return "owner record allowed with stored grant audit"
