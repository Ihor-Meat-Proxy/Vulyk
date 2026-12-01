import { expect, test } from "@playwright/test";
import { TestIds } from "../../frontend/src/testing/testIds";
import { createProject } from "../fixtures/api";
import { ensureAdminSession, loginAsAdmin } from "../fixtures/auth";
import { uniqueKey } from "../fixtures/env";
import { MilestonesPage } from "../pages/MilestonesPage";

test.describe.configure({ mode: "serial" });

let projectKey = "";

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request);
  projectKey = uniqueKey("MS");
  await createProject(request, admin.token, {
    key: projectKey,
    name: `Milestones ${projectKey}`,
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
  "milestones CRUD and report panel",
  {
    tag: ["@VQA-382", "@VUE-248"],
    annotation: [
      { type: "vulyk", description: "VQA-382" },
      { type: "vulyk", description: "VUE-248" },
    ],
  },
  async ({ page }) => {
    await loginAsAdmin(page);
    await selectProject(page);

    const name = `0.8.0 ${projectKey}`;
    const library = new MilestonesPage(page);
    await library.open();
    await library.create(name, { kind: "milestone", status: "open" });
    await library.openReport(name);
    await expect(
      page.getByTestId(TestIds.milestonesReportPlans),
    ).toContainText(/0/);
    await expect(
      page.getByTestId(TestIds.milestonesReportRuns),
    ).toContainText(/0/);

    await library.rowByName(name).getByTestId(TestIds.milestoneRowEdit).click();
    const dialog = page.getByTestId(TestIds.milestonesDialogPanel);
    await expect(dialog).toBeVisible();
    await dialog
      .getByTestId(TestIds.milestonesDialogStatus)
      .selectOption("closed");
    await dialog
      .getByTestId(TestIds.milestonesDialogKind)
      .selectOption("release");
    await dialog.getByTestId(TestIds.milestonesDialogSubmit).click();
    await expect(dialog).toBeHidden({ timeout: 20_000 });
    await expect(
      library.rowByName(name).getByTestId(TestIds.milestoneRowStatus),
    ).toBeVisible();
  },
);
