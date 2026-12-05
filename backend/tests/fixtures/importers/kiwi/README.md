# Kiwi TCMS fixtures (synthetic)

Exports from a Kiwi TCMS **17.3** instance seeded with synthetic “Acme Shop” data.
Our data only — do **not** copy Kiwi (GPL-2) source into this repo.

| File | Shape |
|------|--------|
| `TestCase.filter.json` | Bare `TestCase.filter` array |
| `TestCase.filter.raw-jsonrpc-envelope.json` | JSON-RPC `{jsonrpc,result,id}` |
| `kiwi-export-assembled.json` | Enriched `{test_cases,test_plans}` (trimmed: no runs) |
| `tcms-apps.dumpdata.json` | Trimmed `manage.py dumpdata` (cases + join tables) |
| `cases.csv` / `cases.xlsx` | UI DataTables search export (no steps) |
