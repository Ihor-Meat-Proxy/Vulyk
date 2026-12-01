import { expect, test } from "@playwright/test";
import { TestIds } from "../../frontend/src/testing/testIds";
import { ensureAdminSession, loginAsAdmin } from "../fixtures/auth";
import { uniqueKey } from "../fixtures/env";
import { SettingsPage } from "../pages/SettingsPage";

test(
  "settings outbound webhook Slack format create",
  {
    tag: ["@VQA-385", "@VUE-251"],
    annotation: [
      { type: "vulyk", description: "VQA-385" },
      { type: "vulyk", description: "VUE-251" },
    ],
  },
  async ({ page, request }) => {
    await ensureAdminSession(request);
    await loginAsAdmin(page);
    const settings = new SettingsPage(page);
    await settings.open();

    const panel = settings.outboundWebhooksPanel();
    await expect(panel).toBeVisible({ timeout: 15_000 });
    await panel.scrollIntoViewIfNeeded();

    const projectSelect = page.getByTestId(
      TestIds.settingsOutboundWhProjectSelect,
    );
    await expect(projectSelect).toBeVisible();
    const options = projectSelect.locator("option");
    await expect(options.first()).toBeAttached({ timeout: 15_000 });
    const value = await options.first().getAttribute("value");
    if (value) {
      await projectSelect.selectOption(value);
    }

    const name = `slack-${uniqueKey("WH").toLowerCase()}`;
    await settings.createOutboundWebhook({
      name,
      url: "https://hooks.slack.com/services/T000/B000/XXXXXXXX",
      format: "slack",
    });

    await expect(
      page.getByTestId(TestIds.settingsOutboundWhList),
    ).toContainText(name, { timeout: 15_000 });
    await expect(
      page.getByTestId(TestIds.settingsOutboundWhList),
    ).toContainText("slack");
    // Chat formats should not surface a signing secret banner.
    await expect(
      page.getByTestId(TestIds.settingsOutboundWhSecret),
    ).toHaveCount(0);
  },
);
