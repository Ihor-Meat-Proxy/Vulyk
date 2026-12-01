import { expect, test } from "@playwright/test";
import { TestIds } from "../../frontend/src/testing/testIds";
import { createCase, createProject, createRun } from "../fixtures/api";
import { ensureAdminSession, loginAsAdmin } from "../fixtures/auth";
import { uniqueKey } from "../fixtures/env";
import { CasesPage } from "../pages/CasesPage";
import { DatasetsPage } from "../pages/DatasetsPage";

test.describe.configure({ mode: "serial" });

let projectKey = "";
let projectId = "";
let caseTitle = "";
let caseId = "";
let adminToken = "";

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request);
  adminToken = admin.token;
  projectKey = uniqueKey("DS");
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Datasets ${projectKey}`,
  });
  projectId = project.id;
  caseTitle = `Dataset case ${projectKey}`;
  const created = await createCase(request, admin.token, projectId, {
    title: caseTitle,
    steps: [
      {
        action: "Open {{env}}",
        expected_result: "Page loads",
        data: "",
      },
    ],
  });
  caseId = created.case.id;
});

async function selectProject(page: import("@playwright/test").Page) {
  const select = page.getByTestId(TestIds.headerProjectSelect);
  await expect
    .poll(async () => select.locator("option").count())
    .toBeGreaterThan(0);
  const options = await select.locator("option").allTextContents();
  const idx = options.findIndex((o) => o.includes(projectKey));
  if (idx >= 0) await select.selectOption({ index: idx });
}

test(
  "datasets library create, bind to case, run expands rows",
  {
    tag: ["@VQA-377", "@VUE-243"],
    annotation: [
      { type: "vulyk", description: "VQA-377" },
      { type: "vulyk", description: "VUE-243" },
    ],
  },
  async ({ page, request }) => {
    await loginAsAdmin(page);
    await selectProject(page);

    const datasetName = `Login matrix ${projectKey}`;
    const library = new DatasetsPage(page);
    await library.open();
    await library.create(
      datasetName,
      ["env"],
      [
        { label: "Staging", values: { env: "staging.example" } },
        { label: "Production", values: { env: "prod.example" } },
      ],
    );
    expect(await library.usageCount(datasetName)).toBe(0);

    const cases = new CasesPage(page);
    await cases.open();
    await cases.search(caseTitle);
    await cases.openCaseByTitle(caseTitle);

    await expect(
      page.getByTestId(TestIds.caseDetailDatasetSection),
    ).toBeVisible();
    await page
      .getByTestId(TestIds.caseDetailDatasetSelect)
      .selectOption({ label: `${datasetName} (2)` });
    await page.getByTestId(TestIds.caseDetailDatasetBindButton).click();
    await expect(page.getByTestId(TestIds.caseDetailDatasetName)).toContainText(
      datasetName,
      { timeout: 20_000 },
    );

    await library.open();
    await expect
      .poll(async () => library.usageCount(datasetName), { timeout: 20_000 })
      .toBe(1);
    await library.deleteExpectBlocked(datasetName);

    const run = await createRun(request, adminToken, projectId, {
      name: `Dataset run ${projectKey}`,
      case_ids: [caseId],
      start: true,
    });
    await page.goto(`/runs/${run.run.id}`);
    await expect(page.getByTestId(TestIds.runDetailPanel)).toBeVisible({
      timeout: 30_000,
    });
    const datasetCells = page
      .locator(".run-table-desktop")
      .getByTestId(TestIds.runDetailDatasetRow);
    await expect(datasetCells).toHaveCount(2, { timeout: 30_000 });
    await expect(datasetCells.nth(0)).toContainText(/Staging|Production/);
    await expect(datasetCells.nth(1)).toContainText(/Staging|Production/);
  },
);
