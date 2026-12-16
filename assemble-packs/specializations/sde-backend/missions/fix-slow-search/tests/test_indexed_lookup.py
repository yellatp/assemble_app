def run():
    service_module = service
    records = [
        service_module.Record("inv-2045", "Synthetic invoice 2045"),
        service_module.Record("inv-2046", "Synthetic invoice 2046"),
        service_module.Record("inv-2047", "Synthetic invoice 2047"),
        service_module.Record("inv-2048", "Synthetic invoice 2048"),
        service_module.Record("inv-2049", "Synthetic invoice 2049"),
    ]
    instance = service_module.SearchService(records)
    results = instance.search("inv-2049")
    assert len(results) == 1
    assert results[0].reference == "inv-2049"
    assert instance._last_scan_count == 0
    return "indexed lookup avoids a full scan"
