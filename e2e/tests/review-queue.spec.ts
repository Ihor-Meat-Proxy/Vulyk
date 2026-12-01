import { expect, test } from "@playwright/test";
import { createProject } from "../fixtures/api";
import { ensureAdminSession, loginAsAdmin } from "../fixtures/auth";
import { API_URL, uniqueKey } from "../fixtures/env";
import { ReviewQueuePage } from "../pages/ReviewQueuePage";
import { TestIds } from "../../frontend/src/testing/testIds";

test.describe.configure({ mode: "serial" });

async function selectProjectByKey(
  page: import("@playwright/test").Page,
  key: string,
) {
  const select = page.locator(".project-select");
  await expect
    .poll(async () => select.locator("option").count())
    .toBeGreaterThan(0);
  const options = await select.locator("option").allTextContents();
  const idx = options.findIndex((o) => o.includes(key));
  if (idx >= 0) await select.selectOption({ index: idx });
}

test(
  "Review queue lists AI drafts and accepts one",
  {
    tag: ["@VQA-381", "@VUE-247"],
    annotation: [
      { type: "vulyk", description: "VQA-381" },
      { type: "vulyk", description: "VUE-247" },
    ],
  },
  async ({ page, request }) => {
    const admin = await ensureAdminSession(request);
    const key = uniqueKey("RQ");
    const project = await createProject(request, admin.token, {
      key,
      name: `Review Queue ${key}`,
    });

    const cfg = await request.post(
      `${API_URL}/api/v1/projects/${project.id}/llm/configs`,
      {
        headers: { Authorization: `Bearer ${admin.token}` },
        data: {
          provider: "mock",
          name: `Mock ${key}`,
          model: "mock-1",
          is_default: true,
        },
      },
    );
    expect(cfg.ok()).toBeTruthy();

    const generated = await request.post(
      `${API_URL}/api/v1/projects/${project.id}/llm/generate-cases`,
      {
        headers: { Authorization: `Bearer ${admin.token}` },
        data: {
          requirements_text: `Users can reset passwords via email for ${key}`,
          count: 2,
          persist: true,
        },
      },
    );
    expect(generated.ok(), await generated.text()).toBeTruthy();
    const body = (await generated.json()) as {
      persisted: Array<{ case: { id: string; title: string } }>;
    };
    expect(body.persisted.length).toBeGreaterThan(0);

    await loginAsAdmin(page);
    await selectProjectByKey(page, key);

    const review = new ReviewQueuePage(page);
    await review.open();

    await expect(review.list()).toBeVisible({ timeout: 20_000 });
    await expect(review.items().first()).toBeVisible();
    await expect(
      page.getByTestId(TestIds.reviewQueueItemBadge).first(),
    ).toContainText(/mock/i);

    await review.sourceFilter().selectOption("requirements");
    await expect(review.items().first()).toBeVisible();

    await review.items().first().getByRole("checkbox").check();
    await expect(review.acceptButton()).toBeVisible();
    await review.acceptButton().click();
    await expect(page.getByTestId(TestIds.reviewQueueNotice)).toContainText(
      /Accepted|Прийнято|accept/i,
      { timeout: 15_000 },
    );
  },
);
