import { expect, type Page } from "@playwright/test";
import { TestIds } from "../../frontend/src/testing/testIds";

export class MilestonesPage {
  constructor(readonly page: Page) {}

  async open() {
    await this.page.getByTestId(TestIds.navLinkMilestones).click();
    await expect(this.page.getByTestId(TestIds.milestonesPage)).toBeVisible();
  }

  async create(name: string, opts?: { kind?: string; status?: string }) {
    await this.page.getByTestId(TestIds.milestonesCreateButton).click();
    const dialog = this.page.getByTestId(TestIds.milestonesDialogPanel);
    await expect(dialog).toBeVisible();
    await dialog.getByTestId(TestIds.milestonesDialogName).fill(name);
    if (opts?.kind) {
      await dialog
        .getByTestId(TestIds.milestonesDialogKind)
        .selectOption(opts.kind);
    }
    if (opts?.status) {
      await dialog
        .getByTestId(TestIds.milestonesDialogStatus)
        .selectOption(opts.status);
    }
    await dialog.getByTestId(TestIds.milestonesDialogSubmit).click();
    await expect(dialog).toBeHidden({ timeout: 20_000 });
    await expect(this.rowByName(name)).toBeVisible();
  }

  rowByName(name: string) {
    return this.page.getByTestId(TestIds.milestoneRow).filter({
      has: this.page
        .getByTestId(TestIds.milestoneRowName)
        .filter({ hasText: name }),
    });
  }

  async openReport(name: string) {
    await this.rowByName(name).getByTestId(TestIds.milestoneRowReport).click();
    await expect(
      this.page.getByTestId(TestIds.milestonesReportPanel),
    ).toBeVisible({ timeout: 20_000 });
  }
}
