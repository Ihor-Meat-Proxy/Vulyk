import { expect, test } from "@playwright/test";
import { TestIds } from "../../frontend/src/testing/testIds";
import { createCase, createProject } from "../fixtures/api";
import { ensureAdminSession, loginAsAdmin } from "../fixtures/auth";
import { uniqueKey } from "../fixtures/env";
import { CasesPage } from "../pages/CasesPage";

test.describe.configure({ mode: "serial" });

async function selectProject(
  page: import("@playwright/test").Page,
  key: string,
) {
  const select = page.getByTestId(TestIds.headerProjectSelect);
  await expect
    .poll(async () => select.locator("option").count())
    .toBeGreaterThan(0);
  const options = await select.locator("option").allTextContents();
  const idx = options.findIndex((o) => o.includes(key));
  if (idx >= 0) await select.selectOption({ index: idx });
}

test(
  "bulk update shows preview, count toast, and undo restores values",
  {
    tag: ["@VQA-428", "@VUE-272", "@VQA-429", "@VUE-279"],
    annotation: [
      { type: "vulyk", description: "VQA-428" },
      { type: "vulyk", description: "VUE-272" },
      { type: "vulyk", description: "VQA-429" },
      { type: "vulyk", description: "VUE-279" },
    ],
  },
  async ({ page, request }) => {
    const admin = await ensureAdminSession(request);
    const projectKey = uniqueKey("BP");
    const project = await createProject(request, admin.token, {
      key: projectKey,
      name: `Bulk preview ${projectKey}`,
    });

    const c1 = await createCase(request, admin.token, project.id, {
      title: `Bulk A ${projectKey}`,
      status: "ready",
      steps: [],
    });
    const c2 = await createCase(request, admin.token, project.id, {
      title: `Bulk B ${projectKey}`,
      status: "ready",
      steps: [],
    });

    await loginAsAdmin(page);
    await selectProject(page, projectKey);

    const cases = new CasesPage(page);
    await cases.open();
    await cases.search(projectKey);

    await cases.selectCase(c1.case.key);
    await cases.selectCase(c2.case.key);
    await expect(page.getByTestId(TestIds.caseListBulkBar)).toBeVisible();

    await cases.bulkDeprecate();

    const dialog = cases.bulkConfirmDialog();
    await expect(dialog).toBeVisible();
    await expect(dialog).toContainText(/2/);
    await expect(dialog).toContainText(
      /deprecated|застар|dépréci|deprec|veraltet/i,
    );
    await expect(dialog).toContainText(
      /preview|перегляд|aperçu|vista previa|vorschau|→/i,
    );

    await cases.confirmBulk();

    const updatedToast = cases
      .appToast()
      .filter({ hasText: /updated 2|оновлено 2|2 cas|2 casos|2 fälle/i });
    await expect(updatedToast).toBeVisible({ timeout: 20_000 });

    const rowA = page.locator(
      `[data-testid="${TestIds.caseRow}"][data-entity-key="${c1.case.key}"]`,
    );
    const rowB = page.locator(
      `[data-testid="${TestIds.caseRow}"][data-entity-key="${c2.case.key}"]`,
    );
    await expect(rowA.locator(".status-pill.status-deprecated")).toBeVisible({
      timeout: 20_000,
    });
    await expect(rowB.locator(".status-pill.status-deprecated")).toBeVisible();

    await updatedToast.getByTestId(TestIds.appToastUndo).click();

    await expect(
      cases
        .appToast()
        .filter({ hasText: /restored 2|відновлено 2|2 cas|2 casos|2 fälle/i }),
    ).toBeVisible({ timeout: 20_000 });

    await expect(rowA.locator(".status-pill.status-ready")).toBeVisible({
      timeout: 20_000,
    });
    await expect(rowB.locator(".status-pill.status-ready")).toBeVisible();
  },
);
