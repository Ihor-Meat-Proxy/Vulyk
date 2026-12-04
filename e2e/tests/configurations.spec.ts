import { expect, test } from "@playwright/test";
import { TestIds } from "../../frontend/src/testing/testIds";
import { createCase, createProject } from "../fixtures/api";
import { ensureAdminSession, loginAsAdmin } from "../fixtures/auth";
import { uniqueKey } from "../fixtures/env";
import { ConfigurationsPage } from "../pages/ConfigurationsPage";
import { RunsPage } from "../pages/RunsPage";

test.describe.configure({ mode: "serial" });

let projectKey = "";
let projectId = "";
let caseTitle = "";
let adminToken = "";

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request);
  adminToken = admin.token;
  projectKey = uniqueKey("CFG");
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Configurations ${projectKey}`,
  });
  projectId = project.id;
  caseTitle = `Config case ${projectKey}`;
  await createCase(request, admin.token, projectId, {
    title: caseTitle,
    steps: [
      {
        action: "Open app on {{browser}}",
        expected_result: "App loads",
        data: "",
      },
    ],
  });
  void adminToken;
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
  "configurations library create group+config and start matrix run",
  {
    tag: ["@VQA-378", "@VUE-244"],
    annotation: [
      { type: "vulyk", description: "VQA-378" },
      { type: "vulyk", description: "VUE-244" },
    ],
  },
  async ({ page }) => {
    await loginAsAdmin(page);
    await selectProject(page);

    const groupName = `Browsers ${projectKey}`;
    const configName = `Chrome ${projectKey}`;
    const library = new ConfigurationsPage(page);
    await library.open();
    await library.createGroup(groupName);
    await library.selectGroup(groupName);
    await library.createConfiguration(configName, [
      { key: "browser", value: "chrome" },
    ]);

    await page.getByTestId(TestIds.navLinkRuns).click();
    await expect(page.getByTestId(TestIds.runsPage)).toBeVisible();
    const runName = `Config matrix ${projectKey}`;
    await page.getByTestId(TestIds.runsCreateNameInput).fill(runName);

    const runs = new RunsPage(page);
    await runs.openConfigMatrix();
    const picker = page.getByTestId(TestIds.runsConfigPicker);
    await picker
      .locator('label')
      .filter({ hasText: configName })
      .getByTestId(TestIds.runsConfigOption)
      .check();
    await expect(
      page.getByTestId(TestIds.runsConfigMatrixPreview),
    ).toContainText("1");

    await page.getByTestId(TestIds.runsCreateButton).click();
    await expect(page.getByTestId(TestIds.runDetailPanel)).toBeVisible({
      timeout: 30_000,
    });
    const configCells = page
      .locator(".run-table-desktop")
      .getByTestId(TestIds.runDetailConfiguration);
    await expect(configCells.first()).toContainText(configName, {
      timeout: 30_000,
    });
  },
);
