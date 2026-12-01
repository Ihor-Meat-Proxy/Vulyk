import { expect, type Page } from "@playwright/test";
import { TestIds } from "../../frontend/src/testing/testIds";

export class DefectsPage {
  constructor(readonly page: Page) {}

  async open() {
    await this.page.getByTestId(TestIds.navLinkDefects).click();
    await expect(this.page.getByTestId(TestIds.defectsPage)).toBeVisible();
  }

  async linkExisting(title: string, key: string, url: string) {
    await this.page.getByTestId(TestIds.defectsLinkButton).click();
    const dialog = this.page.getByTestId(TestIds.defectsDialogPanel);
    await expect(dialog).toBeVisible();
    await dialog.getByTestId(TestIds.defectsDialogModeLink).check();
    await dialog.getByTestId(TestIds.defectsDialogTitle).fill(title);
    await dialog.getByTestId(TestIds.defectsDialogExternalKey).fill(key);
    await dialog.getByTestId(TestIds.defectsDialogExternalUrl).fill(url);
    await dialog.getByTestId(TestIds.defectsDialogSubmit).click();
    await expect(dialog).toBeHidden({ timeout: 20_000 });
    await expect(this.rowByTitle(title)).toBeVisible();
  }

  rowByTitle(title: string) {
    return this.page.getByTestId(TestIds.defectRow).filter({
      has: this.page
        .getByTestId(TestIds.defectRowTitle)
        .filter({ hasText: title }),
    });
  }
}
