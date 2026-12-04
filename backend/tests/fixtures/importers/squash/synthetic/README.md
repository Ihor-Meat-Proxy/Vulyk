# Synthetic Squash TM XLSX fixtures

Clean-room fixtures that **mirror Squash TM export / import-template workbook layout** for Vulyk importer tests.

- **Not** a user’s real Squash export (no production data).
- **Not** LGPL Bitbucket Squash sample/export files — do not download or vendor those here.

Regenerate with:

```bash
python3 backend/tests/fixtures/importers/squash/synthetic/generate_synthetic.py
```

| File | Purpose |
| --- | --- |
| `squash-export-synthetic.xlsx` | Happy-path export-style workbook (TEST_CASES, STEPS, PARAMETERS, DATASETS, LINK_REQ_TC) |
| `empty-test-cases.xlsx` | All sheets present; TEST_CASES header only (0 data rows) |
| `missing-test-cases-sheet.xlsx` | Only a STEPS sheet (no TEST_CASES) |
