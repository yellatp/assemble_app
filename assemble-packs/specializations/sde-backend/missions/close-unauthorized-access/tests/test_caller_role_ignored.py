def run():
    service_module = service
    instance = service_module.AccessService()
    request = service_module.AccessRequest("ACTOR-2049", "admin", "rec-100")
    result = instance.can_access(request)
    assert result.allowed is False
    return "caller role ignored"
