def run():
    service_module = service
    instance = service_module.SearchService([service_module.Record("inv-2049", "Original")])
    assert instance.search("inv-9999") == []
    return "missing key returns no result"
