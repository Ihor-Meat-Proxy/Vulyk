import { expect, test } from "@playwright/test";
import { TestIds } from "../../frontend/src/testing/testIds";
import { createProject } from "../fixtures/api";
import { ensureAdminSession, loginAsAdmin } from "../fixtures/auth";
import { uniqueKey } from "../fixtures/env";
import { TagsPage } from "../pages/TagsPage";

test.describe.configure({ mode: "serial" });

let projectKey = "";

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request);
  projectKey = uniqueKey("TG");
  await createProject(request, admin.token, {
    key: projectKey,
    name: `Tags ${projectKey}`,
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
  "tag management create, rename, color, delete",
  {
    tag: ["@VQA-373", "@VUE-239"],
    annotation: [
      { type: "vulyk", description: "VQA-373" },
      { type: "vulyk", description: "VUE-239" },
    ],
  },
  async ({ page }) => {
    await loginAsAdmin(page);
    await selectProject(page);

    const tags = new TagsPage(page);
    await tags.open();

    const name = `smoke-${projectKey}`;
    const renamed = `renamed-${projectKey}`;
    await tags.create(name, "#c45c26");
    await expect(
      tags.rowByName(name).getByTestId(TestIds.tagRowColor),
    ).toContainText("#c45c26", { ignoreCase: true });

    await tags.edit(name, { name: renamed, color: "#2a6f97" });
    await expect(tags.rowByName(name)).toHaveCount(0);

    await tags.delete(renamed);
    await expect(page.getByTestId(TestIds.tagsEmpty)).toBeVisible();
  },
);
