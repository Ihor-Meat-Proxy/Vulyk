import { expect, test } from "@playwright/test";
import { TestIds } from "../../frontend/src/testing/testIds";
import { createProject } from "../fixtures/api";
import { ensureAdminSession, loginAsAdmin } from "../fixtures/auth";
import { uniqueKey } from "../fixtures/env";
import { CasesPage } from "../pages/CasesPage";

test.describe.configure({ mode: "serial" });

let projectKey = "";

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request);
  projectKey = uniqueKey("CC");
  await createProject(request, admin.token, {
    key: projectKey,
    name: `Clone ${projectKey}`,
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
  "clone case from detail lands on new case",
  {
    tag: ["@VQA-374", "@VUE-240"],
    annotation: [
      { type: "vulyk", description: "VQA-374" },
      { type: "vulyk", description: "VUE-240" },
    ],
  },
  async ({ page }) => {
    await loginAsAdmin(page);
    await selectProject(page);

    const cases = new CasesPage(page);
    await cases.open();

    const title = `Clone source ${projectKey}`;
    await cases.createCase(title);
    await cases.openCaseByTitle(title);

    const sourceKey = (
      await page.getByTestId(TestIds.caseDetailKeyBadge).textContent()
    )?.trim();
    expect(sourceKey).toMatch(/^[A-Z][A-Z0-9]+-\d+$/);

    await page.getByTestId(TestIds.caseDetailCloneButton).click();

    await expect(page.getByTestId(TestIds.caseDetailTitleText)).toHaveText(
      `${title} (copy)`,
      { timeout: 20_000 },
    );
    const cloneKey = (
      await page.getByTestId(TestIds.caseDetailKeyBadge).textContent()
    )?.trim();
    expect(cloneKey).toMatch(/^[A-Z][A-Z0-9]+-\d+$/);
    expect(cloneKey).not.toBe(sourceKey);
    await expect(page).toHaveURL(new RegExp(`/cases/${cloneKey}(?:\\?.*)?$`));
  },
);
