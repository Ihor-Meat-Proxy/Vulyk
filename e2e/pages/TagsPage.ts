import { expect, type Page } from "@playwright/test";
import { TestIds } from "../../frontend/src/testing/testIds";

export class TagsPage {
  constructor(readonly page: Page) {}

  async open() {
    await this.page.getByTestId(TestIds.navLinkTags).click();
    await expect(this.page.getByTestId(TestIds.tagsPage)).toBeVisible();
  }

  async create(name: string, color?: string) {
    await this.page.getByTestId(TestIds.tagsCreateButton).click();
    const dialog = this.page.getByTestId(TestIds.tagsDialogPanel);
    await expect(dialog).toBeVisible();
    await dialog.getByTestId(TestIds.tagsDialogName).fill(name);
    if (color) {
      await dialog.getByTestId(TestIds.tagsDialogColor).fill(color);
    }
    await dialog.getByTestId(TestIds.tagsDialogSubmit).click();
    await expect(dialog).toBeHidden({ timeout: 20_000 });
    await expect(this.rowByName(name)).toBeVisible();
  }

  rowByName(name: string) {
    return this.page.getByTestId(TestIds.tagRow).filter({
      has: this.page.getByTestId(TestIds.tagRowName).filter({ hasText: name }),
    });
  }

  async edit(name: string, next: { name?: string; color?: string }) {
    await this.rowByName(name).getByTestId(TestIds.tagRowEdit).click();
    const dialog = this.page.getByTestId(TestIds.tagsDialogPanel);
    await expect(dialog).toBeVisible();
    if (next.name != null) {
      await dialog.getByTestId(TestIds.tagsDialogName).fill(next.name);
    }
    if (next.color != null) {
      await dialog.getByTestId(TestIds.tagsDialogColor).fill(next.color);
    }
    await dialog.getByTestId(TestIds.tagsDialogSubmit).click();
    await expect(dialog).toBeHidden({ timeout: 20_000 });
    const finalName = next.name ?? name;
    await expect(this.rowByName(finalName)).toBeVisible();
    if (next.color) {
      await expect(
        this.rowByName(finalName).getByTestId(TestIds.tagRowColor),
      ).toContainText(next.color, { ignoreCase: true });
    }
  }

  async delete(name: string) {
    await this.rowByName(name).getByTestId(TestIds.tagRowDelete).click();
    await this.page.getByTestId(TestIds.confirmDialogConfirm).click();
    await expect(this.rowByName(name)).toBeHidden({ timeout: 20_000 });
  }
}
