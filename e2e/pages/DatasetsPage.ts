import { expect, type Page } from "@playwright/test";
import { TestIds } from "../../frontend/src/testing/testIds";

export class DatasetsPage {
  constructor(readonly page: Page) {}

  async open() {
    await this.page.getByTestId(TestIds.navLinkCases).click();
    await expect(this.page.getByTestId(TestIds.casesSectionSubnav)).toBeVisible();
    await this.page.getByTestId(TestIds.navLinkDatasets).click();
    await expect(this.page.getByTestId(TestIds.datasetsPage)).toBeVisible();
  }

  async create(
    name: string,
    params: string[],
    rows: { label?: string; values: Record<string, string> }[],
  ) {
    await this.page.getByTestId(TestIds.datasetsCreateButton).click();
    const dialog = this.page.getByTestId(TestIds.datasetsDialogPanel);
    await expect(dialog).toBeVisible();
    await dialog.getByTestId(TestIds.datasetsDialogName).fill(name);

    for (let i = 0; i < params.length; i++) {
      if (i > 0) {
        await dialog.getByTestId(TestIds.datasetsDialogAddParam).click();
      }
      const paramRow = dialog.getByTestId(TestIds.datasetsDialogParam).nth(i);
      await paramRow
        .getByTestId(TestIds.datasetsDialogParamName)
        .fill(params[i]!);
    }

    for (let i = 0; i < rows.length; i++) {
      if (i > 0) {
        await dialog.getByTestId(TestIds.datasetsDialogAddRow).click();
      }
      const dataRow = dialog.getByTestId(TestIds.datasetsDialogRow).nth(i);
      const label = rows[i]!.label;
      if (label) {
        await dataRow.getByTestId(TestIds.datasetsDialogRowLabel).fill(label);
      }
      for (const [param, value] of Object.entries(rows[i]!.values)) {
        await dataRow
          .locator(
            `[data-testid="${TestIds.datasetsDialogRowValue}"][data-param="${param}"]`,
          )
          .fill(value);
      }
    }

    await dialog.getByTestId(TestIds.datasetsDialogSubmit).click();
    await expect(dialog).toBeHidden({ timeout: 20_000 });
    await expect(this.rowByName(name)).toBeVisible();
  }

  rowByName(name: string) {
    return this.page.getByTestId(TestIds.datasetRow).filter({
      has: this.page
        .getByTestId(TestIds.datasetRowName)
        .filter({ hasText: name }),
    });
  }

  async usageCount(name: string): Promise<number> {
    const text = await this.rowByName(name)
      .getByTestId(TestIds.datasetRowUsage)
      .innerText();
    return Number(text.trim());
  }

  async deleteExpectBlocked(name: string) {
    await this.rowByName(name).getByTestId(TestIds.datasetRowDelete).click();
    await this.page.getByTestId(TestIds.confirmDialogConfirm).click();
    await expect(this.page.getByTestId(TestIds.datasetsError)).toBeVisible({
      timeout: 20_000,
    });
    await expect(this.rowByName(name)).toBeVisible();
  }
}
