def run():
    service_module = service
    instance = service_module.SearchService([service_module.Record("inv-2049", "Original")])
    instance.put(service_module.Record("inv-2050", "Added"))
    results = instance.search("inv-2050")
    assert len(results) == 1
    assert results[0].title == "Added"
    assert instance._last_scan_count == 0
    return "updated index finds the new record"
