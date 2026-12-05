import { expect, test, type Page } from "@playwright/test";
import { TestIds } from "../../frontend/src/testing/testIds";
import { apiJson, createProject } from "../fixtures/api";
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
  "folder tree action names include folder; treeitem level and selected",
  {
    tag: ["@VQA-422", "@VUE-288"],
    annotation: [
      { type: "vulyk", description: "VQA-422" },
      { type: "vulyk", description: "VUE-288" },
    ],
  },
  async ({ page, request }) => {
    const admin = await ensureAdminSession(request);
    const key = uniqueKey("FTNAM");
    const folderName = "Venue & Permits";
    const project = await createProject(request, admin.token, {
      key,
      name: `Folder names ${key}`,
    });
    const parent = await apiJson<{ id: string }>(
      request,
      "POST",
      `/api/v1/projects/${project.id}/suites`,
      { token: admin.token, data: { name: folderName, sort_order: 0 } },
    );
    const child = await apiJson<{ id: string }>(
      request,
      "POST",
      `/api/v1/projects/${project.id}/suites`,
      {
        token: admin.token,
        data: {
          name: `Nested ${key}`,
          parent_id: parent.id,
          sort_order: 0,
        },
      },
    );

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
    await expect(parentItem).toHaveAttribute("role", "treeitem");
    await expect(parentItem).toHaveAttribute("aria-level", "1");
    await expect(parentItem).toHaveAttribute("aria-expanded", "false");
    await expect(parentItem).toHaveAttribute("aria-selected", "false");

    await expect(
      parentItem.getByRole("button", {
        name: `Add subfolder ${folderName}`,
      }),
    ).toBeVisible();
    await expect(
      parentItem.getByRole("button", {
        name: `Rename folder ${folderName}`,
      }),
    ).toBeVisible();
    await expect(
      parentItem.getByRole("button", {
        name: `Delete folder ${folderName}`,
      }),
    ).toBeVisible();

    await parentItem.click();
    await expect(parentItem).toHaveAttribute("aria-selected", "true");

    await parentItem.getByTestId(TestIds.folderNodeTwistie).click();
    const childItem = tree.locator(
      `[data-testid="${TestIds.folderNode}"][data-entity-id="${child.id}"]`,
    );
    await expect(childItem).toBeVisible({ timeout: 15_000 });
    await expect(childItem).toHaveAttribute("aria-level", "2");
    await expect(childItem).toHaveAttribute("aria-expanded", "false");
    await expect(childItem).toHaveAttribute("aria-selected", "false");
    await expect(
      childItem.getByRole("button", {
        name: `Rename folder Nested ${key}`,
      }),
    ).toBeVisible();
  },
);
