import { expect, test } from "@playwright/test";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { TestIds } from "../../frontend/src/testing/testIds";
import { createProject } from "../fixtures/api";
import { ensureAdminSession, loginAsAdmin } from "../fixtures/auth";
import { uniqueKey } from "../fixtures/env";
import { RunsPage } from "../pages/RunsPage";

const fixtures = path.join(path.dirname(fileURLToPath(import.meta.url)), "../fixtures");

test.describe.configure({ mode: "serial" });

let projectKey = "";

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request);
  projectKey = uniqueKey("BD");
  await createProject(request, admin.token, {
    key: projectKey,
    name: `BDD ${projectKey}`,
  });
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
  "cucumber JSON upload format and gherkin importer",
  {
    tag: ["@VQA-384", "@VUE-250"],
    annotation: [
      { type: "vulyk", description: "VQA-384" },
      { type: "vulyk", description: "VUE-250" },
    ],
  },
  async ({ page }) => {
    await loginAsAdmin(page);
    await selectProject(page);

    const runs = new RunsPage(page);
    await runs.open();
    const runName = `Cucumber ${projectKey}`;
    await runs.createRun(runName);
    await page.goto("/runs");
    await expect(page.getByTestId(TestIds.runsPage)).toBeVisible();

    await page.getByTestId(TestIds.runsUploadRunSelect).selectOption({
      label: runName,
    });
    await page
      .getByTestId(TestIds.runsUploadFormatSelect)
      .selectOption("cucumber_json");
    await page
      .getByTestId(TestIds.runsUploadFileInput)
      .setInputFiles(path.join(fixtures, "sample-cucumber.json"));
    await expect(page.getByText(/Ingested \d+ results/i)).toBeVisible({
      timeout: 30_000,
    });

    await page.goto("/import");
    const importer = page.getByTestId(TestIds.importImporterSelect);
    await expect(importer).toBeVisible({ timeout: 20_000 });
    await expect(importer.locator('option[value="gherkin"]')).toHaveCount(1);
  },
);
