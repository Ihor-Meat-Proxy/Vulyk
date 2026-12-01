import { expect, test } from "@playwright/test";
import { TestIds } from "../../frontend/src/testing/testIds";
import { createProject } from "../fixtures/api";
import { ensureAdminSession, loginAsAdmin } from "../fixtures/auth";
import { uniqueKey } from "../fixtures/env";
import { DefectsPage } from "../pages/DefectsPage";

test.describe.configure({ mode: "serial" });

let projectKey = "";

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request);
  projectKey = uniqueKey("DF");
  await createProject(request, admin.token, {
    key: projectKey,
    name: `Defects ${projectKey}`,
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
  "defects page link existing and close",
  {
    tag: ["@VQA-383", "@VUE-249"],
    annotation: [
      { type: "vulyk", description: "VQA-383" },
      { type: "vulyk", description: "VUE-249" },
    ],
  },
  async ({ page }) => {
    await loginAsAdmin(page);
    await selectProject(page);

    const title = `Linked bug ${projectKey}`;
    const library = new DefectsPage(page);
    await library.open();
    await library.linkExisting(
      title,
      `BUG-${projectKey}`,
      `https://example.test/BUG-${projectKey}`,
    );

    const row = library.rowByTitle(title);
    await expect(row.getByTestId(TestIds.defectRowStatus)).toContainText(
      /open/i,
    );
    await row.getByTestId(TestIds.defectRowClose).click();
    await expect(row.getByTestId(TestIds.defectRowStatus)).toContainText(
      /closed/i,
      { timeout: 20_000 },
    );
  },
);
