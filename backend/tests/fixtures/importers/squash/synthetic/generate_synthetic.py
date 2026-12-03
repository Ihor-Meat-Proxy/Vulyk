#!/usr/bin/env python3
"""Generate clean-room Squash TM export-style XLSX fixtures (not LGPL / not real exports)."""

from __future__ import annotations

from pathlib import Path

from openpyxl import Workbook

OUT_DIR = Path(__file__).resolve().parent

TEST_CASES_HEADERS = [
    "PROJECT_ID",
    "PROJECT_NAME",
    "TC_PATH",
    "TC_NUM",
    "TC_ID",
    "TC_UUID",
    "TC_REFERENCE",
    "TC_NAME",
    "TC_MILESTONE",
    "TC_WEIGHT_AUTO",
    "TC_WEIGHT",
    "TC_NATURE",
    "TC_TYPE",
    "TC_STATUS",
    "TC_DESCRIPTION",
    "TC_PRE_REQUISITE",
    "TC_#_REQ",
    "TC_#_CALLED_BY",
    "TC_#_ATTACHMENT",
    "TC_CREATED_ON",
    "TC_CREATED_BY",
    "TC_LAST_MODIFIED_ON",
    "TC_LAST_MODIFIED_BY",
    "DRAFTED_BY_AI",
    "TC_KIND",
    "TC_SCRIPT",
    "TC_CUF_EXEC_TYPE",
    "TC_CUF_testlink_id",
    "TC_CUF_needs_auto",
    "ACTION",
]

STEPS_HEADERS = [
    "TC_OWNER_PATH",
    "TC_OWNER_ID",
    "TC_STEP_ID",
    "TC_STEP_NUM",
    "TC_STEP_IS_CALL_STEP",
    "TC_STEP_CALL_DATASET",
    "TC_STEP_ACTION",
    "TC_STEP_EXPECTED_RESULT",
    "TC_STEP_#_REQ",
    "TC_STEP_#_ATTACHMENT",
]

PARAMETERS_HEADERS = [
    "TC_OWNER_PATH",
    "TC_OWNER_ID",
    "TC_PARAM_ID",
    "TC_PARAM_NAME",
    "TC_PARAM_DESCRIPTION",
]

DATASETS_HEADERS = [
    "TC_OWNER_PATH",
    "TC_OWNER_ID",
    "TC_DATASET_ID",
    "TC_DATASET_NAME",
    "TC_PARAM_NAME",
    "TC_DATASET_PARAM_VALUE",
]

LINK_REQ_TC_HEADERS = [
    "REQ_PATH",
    "REQ_NUM",
    "REQ_ID",
    "REQ_VERSION_NUM",
    "TC_PATH",
    "TC_NUM",
    "TC_ID",
]

HTML_DESC = (
    "<p>Verify login with <strong>valid</strong> credentials &amp; "
    "redirect &gt; dashboard.</p>"
    "<ul><li>User exists</li><li>Session cookie set</li></ul>"
    '<p>See <a href="https://example.test/docs">docs</a> &nbsp; note.</p>'
)
HTML_PRE = (
    "<p>Open app as <em>tester</em>.</p><br/>"
    "<p>Password is &quot;secret&quot; &amp; ready.</p>"
)
HTML_ACTION = (
    "<p>Enter username &amp; password.</p>"
    "<ul><li>Click <strong>Sign in</strong></li></ul>"
)
HTML_EXPECTED = (
    "<p>Land on home &gt; overview.</p>"
    "<p>Banner shows &quot;Welcome&quot;&nbsp;text.</p>"
)


def _write_headers(ws, headers: list[str]) -> None:
    for col, name in enumerate(headers, start=1):
        ws.cell(1, col, name)


def _case_row(
    *,
    project_id: int,
    path: str,
    tc_num: int,
    tc_id: int,
    tc_uuid: str,
    reference: str,
    name: str,
    weight: str,
    status: str,
    tc_type: str,
    description: str,
    prerequisite: str,
    action: str,
) -> list[object]:
    return [
        project_id,
        "Demo Project",
        path,
        tc_num,
        tc_id,  # Excel number
        tc_uuid,
        reference,
        name,
        "",
        0,
        weight,
        "NAT_FUNCTIONAL",
        tc_type,
        status,
        description,
        prerequisite,
        0,
        0,
        0,
        "2024-01-15 10:00:00",
        "synthetic",
        "2024-06-01 12:00:00",
        "synthetic",
        0,
        "STANDARD",
        "",
        "Manual",  # TC_CUF_EXEC_TYPE
        f"TL-{tc_id}",  # TC_CUF_testlink_id
        "No",  # TC_CUF_needs_auto
        action,
    ]


def build_main_workbook() -> Workbook:
    wb = Workbook()

    ws_cases = wb.active
    ws_cases.title = "TEST_CASES"
    _write_headers(ws_cases, TEST_CASES_HEADERS)

    # Paths exercise nested folders + escaped slash in a segment.
    cases = [
        _case_row(
            project_id=1,
            path=r"/Demo Project/Folder A/Sub\/WithSlash/Login with slash path",
            tc_num=1,
            tc_id=1001,
            tc_uuid="11111111-1111-4111-8111-111111111111",
            reference="DEMO-1",
            name="Login with slash path",
            weight="VERY_HIGH",
            status="APPROVED",
            tc_type="type_smoke",
            description=HTML_DESC,
            prerequisite=HTML_PRE,
            action="C",
        ),
        _case_row(
            project_id=1,
            path="/Demo Project/Folder A/Empty case — no steps",
            tc_num=2,
            tc_id=1002,
            tc_uuid="22222222-2222-4222-8222-222222222222",
            reference="DEMO-2",
            name="Empty case — no steps",  # em dash (U+2014)
            weight="HIGH",
            status="WORK_IN_PROGRESS",
            tc_type="type_none",
            description="<p>Case with <em>zero</em> steps.</p>",
            prerequisite="",
            action="C",
        ),
        _case_row(
            project_id=1,
            path="/Demo Project/Folder B/Checkout flow",
            tc_num=3,
            tc_id=1003,
            tc_uuid="33333333-3333-4333-8333-333333333333",
            reference="DEMO-3",
            name="Checkout flow",
            weight="MEDIUM",
            status="APPROVED",
            tc_type="type_smoke",
            description=HTML_DESC,
            prerequisite=HTML_PRE,
            action="C",
        ),
        _case_row(
            project_id=1,
            path="/Demo Project/Folder B/Call step wrapper",
            tc_num=4,
            tc_id=1004,
            tc_uuid="44444444-4444-4444-8444-444444444444",
            reference="DEMO-4",
            name="Call step wrapper",
            weight="LOW",
            status="WORK_IN_PROGRESS",
            tc_type="type_none",
            description="<p>Includes a <strong>CALL</strong> step.</p>",
            prerequisite="<p>Depends on DEMO-1.</p>",
            action="C",
        ),
        _case_row(
            project_id=1,
            path="/Demo Project/Folder C/Obsolete smoke",
            tc_num=5,
            tc_id=1005,
            tc_uuid="55555555-5555-4555-8555-555555555555",
            reference="DEMO-5",
            name="Obsolete smoke",
            weight="MEDIUM",
            status="OBSOLETE",
            tc_type="type_smoke",
            description="<p>Retired scenario &amp; docs.</p>",
            prerequisite="",
            action="U",  # update action
        ),
        _case_row(
            project_id=1,
            path="/Demo Project/Folder C/Profile edit",
            tc_num=6,
            tc_id=1006,
            tc_uuid="66666666-6666-4666-8666-666666666666",
            reference="DEMO-6",
            name="Profile edit",
            weight="HIGH",
            status="APPROVED",
            tc_type="type_none",
            description=HTML_DESC,
            prerequisite=HTML_PRE,
            action="C",
        ),
    ]
    for row_idx, row in enumerate(cases, start=2):
        for col, value in enumerate(row, start=1):
            ws_cases.cell(row_idx, col, value)

    ws_steps = wb.create_sheet("STEPS")
    _write_headers(ws_steps, STEPS_HEADERS)

    # Steps intentionally out of order by TC_STEP_NUM within each owner to
    # exercise importer sorting. Case 1002 has zero steps.
    steps: list[list[object]] = [
        # Case 1001 — nums 3,1,2 out of order
        [
            r"/Demo Project/Folder A/Sub\/WithSlash/Login with slash path",
            1001,
            20013,
            3,
            0,
            "",
            HTML_ACTION,
            HTML_EXPECTED,
            0,
            0,
        ],
        [
            r"/Demo Project/Folder A/Sub\/WithSlash/Login with slash path",
            1001,
            20011,
            1,
            0,
            "",
            "<p>Open login page.</p>",
            "<p>Form visible.</p>",
            0,
            0,
        ],
        [
            r"/Demo Project/Folder A/Sub\/WithSlash/Login with slash path",
            1001,
            20012,
            2,
            0,
            "",
            HTML_ACTION,
            HTML_EXPECTED,
            0,
            0,
        ],
        # Case 1003 — nums 2,4,1,3
        [
            "/Demo Project/Folder B/Checkout flow",
            1003,
            20032,
            2,
            0,
            "",
            "<p>Add item to cart.</p>",
            "<p>Cart count &gt; 0.</p>",
            0,
            0,
        ],
        [
            "/Demo Project/Folder B/Checkout flow",
            1003,
            20034,
            4,
            0,
            "",
            "<p>Confirm order.</p>",
            "<p>See &quot;Thank you&quot;.</p>",
            0,
            0,
        ],
        [
            "/Demo Project/Folder B/Checkout flow",
            1003,
            20031,
            1,
            0,
            "",
            HTML_ACTION,
            HTML_EXPECTED,
            0,
            0,
        ],
        [
            "/Demo Project/Folder B/Checkout flow",
            1003,
            20033,
            3,
            0,
            "",
            "<p>Enter shipping &amp; pay.</p>",
            "<p>Totals look right.</p>",
            0,
            0,
        ],
        # Case 1004 — includes CALL step
        [
            "/Demo Project/Folder B/Call step wrapper",
            1004,
            20041,
            2,
            0,
            "",
            "<p>Assert dashboard.</p>",
            "<p>OK.</p>",
            0,
            0,
        ],
        [
            "/Demo Project/Folder B/Call step wrapper",
            1004,
            20040,
            1,
            1,  # CALL step
            "default",
            "CALL: /Demo Project/Folder A/Sub\\/WithSlash/Login with slash path",
            "",
            0,
            0,
        ],
        # Case 1005 — two steps, swapped
        [
            "/Demo Project/Folder C/Obsolete smoke",
            1005,
            20052,
            2,
            0,
            "",
            "<p>Teardown.</p>",
            "<p>Clean.</p>",
            0,
            0,
        ],
        [
            "/Demo Project/Folder C/Obsolete smoke",
            1005,
            20051,
            1,
            0,
            "",
            HTML_ACTION,
            HTML_EXPECTED,
            0,
            0,
        ],
        # Case 1006 — three steps out of order
        [
            "/Demo Project/Folder C/Profile edit",
            1006,
            20063,
            3,
            0,
            "",
            "<p>Save profile.</p>",
            "<p>Toast &quot;Saved&quot;.</p>",
            0,
            0,
        ],
        [
            "/Demo Project/Folder C/Profile edit",
            1006,
            20061,
            1,
            0,
            "",
            "<p>Open profile.</p>",
            "<p>Form loads.</p>",
            0,
            0,
        ],
        [
            "/Demo Project/Folder C/Profile edit",
            1006,
            20062,
            2,
            0,
            "",
            HTML_ACTION,
            HTML_EXPECTED,
            0,
            0,
        ],
    ]
    for row_idx, row in enumerate(steps, start=2):
        for col, value in enumerate(row, start=1):
            ws_steps.cell(row_idx, col, value)

    ws_params = wb.create_sheet("PARAMETERS")
    _write_headers(ws_params, PARAMETERS_HEADERS)
    ws_params.append(
        [
            "/Demo Project/Folder B/Checkout flow",
            1003,
            3001,
            "currency",
            "Checkout currency code",
        ]
    )

    ws_datasets = wb.create_sheet("DATASETS")
    _write_headers(ws_datasets, DATASETS_HEADERS)
    ws_datasets.append(
        [
            "/Demo Project/Folder B/Checkout flow",
            1003,
            4001,
            "EU",
            "currency",
            "EUR",
        ]
    )

    ws_links = wb.create_sheet("LINK_REQ_TC")
    _write_headers(ws_links, LINK_REQ_TC_HEADERS)
    ws_links.append(
        [
            "/Demo Project/Requirements/Login",
            1,
            5001,
            1,
            r"/Demo Project/Folder A/Sub\/WithSlash/Login with slash path",
            1,
            1001,
        ]
    )

    return wb


def build_empty_test_cases() -> Workbook:
    wb = Workbook()
    ws = wb.active
    ws.title = "TEST_CASES"
    _write_headers(ws, TEST_CASES_HEADERS)
    for title, headers in (
        ("STEPS", STEPS_HEADERS),
        ("PARAMETERS", PARAMETERS_HEADERS),
        ("DATASETS", DATASETS_HEADERS),
        ("LINK_REQ_TC", LINK_REQ_TC_HEADERS),
    ):
        sheet = wb.create_sheet(title)
        _write_headers(sheet, headers)
    return wb


def build_missing_test_cases_sheet() -> Workbook:
    wb = Workbook()
    ws = wb.active
    ws.title = "STEPS"
    _write_headers(ws, STEPS_HEADERS)
    return wb


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)

    main_path = OUT_DIR / "squash-export-synthetic.xlsx"
    build_main_workbook().save(main_path)

    empty_path = OUT_DIR / "empty-test-cases.xlsx"
    build_empty_test_cases().save(empty_path)

    missing_path = OUT_DIR / "missing-test-cases-sheet.xlsx"
    build_missing_test_cases_sheet().save(missing_path)

    print(f"wrote {main_path}")
    print(f"wrote {empty_path}")
    print(f"wrote {missing_path}")
    print("cases=6 steps=14 (case 1002 has 0; one CALL step; ACTION C×5 + U×1)")


if __name__ == "__main__":
    main()
