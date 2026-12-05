import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { TestIds } from "../../frontend/src/testing/testIds";
import { apiJson, createCase, createProject } from "../fixtures/api";
import { ensureAdminSession, loginAsAdmin } from "../fixtures/auth";
import { uniqueKey } from "../fixtures/env";
import { CasesPage } from "../pages/CasesPage";

async function selectProject(page: Page, projectKey: string) {
  const select = page.getByTestId(TestIds.headerProjectSelect);
  await expect
    .poll(async () => select.locator("option").count())
    .toBeGreaterThan(0);
  const options = await select.locator("option").allTextContents();
  const idx = options.findIndex((o) => o.includes(projectKey));
  expect(idx).toBeGreaterThanOrEqual(0);
  await select.selectOption({ index: idx });
}

test(
  "folder tree APG keyboard expand collapse and parent child focus",
  {
    tag: ["@VQA-417", "@VUE-283"],
    annotation: [
      { type: "vulyk", description: "VQA-417" },
      { type: "vulyk", description: "VUE-283" },
    ],
  },
  async ({ page, request }) => {
    const admin = await ensureAdminSession(request);
    const key = uniqueKey("FTAPG");
    const project = await createProject(request, admin.token, {
      key,
      name: `Folder APG ${key}`,
    });
    const parent = await apiJson<{ id: string }>(
      request,
      "POST",
      `/api/v1/projects/${project.id}/suites`,
      { token: admin.token, data: { name: `Parent ${key}`, sort_order: 0 } },
    );
    const child = await apiJson<{ id: string }>(
      request,
      "POST",
      `/api/v1/projects/${project.id}/suites`,
      {
        token: admin.token,
        data: { name: `Child ${key}`, parent_id: parent.id, sort_order: 0 },
      },
    );
    await createCase(request, admin.token, project.id, {
      title: `Case in child ${key}`,
      suite_id: child.id,
    });

    await loginAsAdmin(page);
    await selectProject(page, key);
    const cases = new CasesPage(page);
    await cases.open();

    const treeRegion = cases.folderTree();
    await expect(treeRegion).toBeVisible({ timeout: 20_000 });
    const tree = treeRegion.getByRole("tree");
    await expect(tree).toBeVisible();

    const parentItem = tree.locator(
      `[data-testid="${TestIds.folderNode}"][data-entity-id="${parent.id}"]`,
    );
    const childItem = tree.locator(
      `[data-testid="${TestIds.folderNode}"][data-entity-id="${child.id}"]`,
    );

    await expect(parentItem).toHaveAttribute("role", "treeitem");
    await expect(parentItem).toHaveAttribute("aria-level", "1");
    await expect(parentItem).toHaveAttribute("aria-expanded", "false");

    await parentItem.focus();
    await expect(parentItem).toBeFocused();

    await page.keyboard.press("ArrowRight");
    await expect(parentItem).toHaveAttribute("aria-expanded", "true", {
      timeout: 10_000,
    });
    await expect(childItem).toBeVisible({ timeout: 15_000 });
    await expect(childItem).toHaveAttribute("aria-level", "2");

    await page.keyboard.press("ArrowRight");
    await expect(childItem).toBeFocused();

    await page.keyboard.press("ArrowLeft");
    await expect(parentItem).toBeFocused();

    await page.keyboard.press("ArrowLeft");
    await expect(parentItem).toHaveAttribute("aria-expanded", "false");
    await expect(childItem).toHaveCount(0);

    await page.keyboard.press("Home");
    await expect(tree.getByTestId(TestIds.folderAllCases)).toBeFocused();

    await page.keyboard.press("End");
    await expect(tree.getByTestId(TestIds.folderUnfiled)).toBeFocused();

    // Move to… remains available on a case after expanding via twistie.
    await parentItem.getByTestId(TestIds.folderNodeTwistie).click();
    await expect(childItem).toBeVisible({ timeout: 15_000 });
    await childItem.getByTestId(TestIds.folderNodeTwistie).click();
    const caseRow = treeRegion.getByTestId(TestIds.folderCaseItem).first();
    await expect(caseRow).toBeVisible({ timeout: 15_000 });
    // Move control is display:none on desktop (mobile-only); still in the tree.
    await expect(
      caseRow.getByTestId(`${TestIds.folderCaseItem}-move`),
    ).toBeAttached();

    const axe = await new AxeBuilder({ page })
      .include(`[data-testid="${TestIds.caseListPanel}"]`)
      .include(`[data-testid="${TestIds.folderTree}"]`)
      .withTags(["wcag2a", "wcag2aa"])
      .disableRules(["color-contrast"])
      .analyze();
    // Tree pattern roles/attrs; nested-interactive may still fire on Move to /
    // manage icon buttons inside treeitems and is out of scope for this check.
    const treeRelated = axe.violations.filter(
      (v) =>
        (v.impact === "critical" || v.impact === "serious") &&
        [
          "aria-required-children",
          "aria-required-parent",
          "aria-valid-attr-value",
          "aria-valid-attr",
          "aria-allowed-attr",
          "aria-roles",
        ].includes(v.id),
    );
    expect(
      treeRelated,
      `axe tree-related serious/critical: ${JSON.stringify(
        treeRelated.map((v) => ({
          id: v.id,
          impact: v.impact,
          nodes: v.nodes.length,
        })),
      )}`,
    ).toEqual([]);
  },
);
