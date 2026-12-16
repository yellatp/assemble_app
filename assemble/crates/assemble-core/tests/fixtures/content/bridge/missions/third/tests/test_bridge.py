def run():
    assert service.process("shared-1") == service.process("shared-1")
    return "one result for one key"
