import { expect, type Page } from "@playwright/test";
import { TestIds } from "../../frontend/src/testing/testIds";

export class ConfigurationsPage {
  constructor(readonly page: Page) {}

  async open() {
    await this.page.getByTestId(TestIds.navLinkRuns).click();
    await expect(
      this.page.getByTestId(TestIds.runsSectionSubnav),
    ).toBeVisible();
    await this.page.getByTestId(TestIds.navLinkConfigurations).click();
    await expect(
      this.page.getByTestId(TestIds.configurationsPage),
    ).toBeVisible();
  }

  async createGroup(name: string, description = "") {
    await this.page
      .getByTestId(TestIds.configurationsCreateGroupButton)
      .click();
    const dialog = this.page.getByTestId(
      TestIds.configurationsGroupDialogPanel,
    );
    await expect(dialog).toBeVisible();
    await dialog.getByTestId(TestIds.configurationsGroupDialogName).fill(name);
    if (description) {
      await dialog
        .getByTestId(TestIds.configurationsGroupDialogDescription)
        .fill(description);
    }
    await dialog.getByTestId(TestIds.configurationsGroupDialogSubmit).click();
    await expect(dialog).toBeHidden({ timeout: 20_000 });
    await expect(this.groupRowByName(name)).toBeVisible();
  }

  groupRowByName(name: string) {
    return this.page.getByTestId(TestIds.configurationGroupRow).filter({
      has: this.page
        .getByTestId(TestIds.configurationGroupRowName)
        .filter({ hasText: name }),
    });
  }

  async selectGroup(name: string) {
    await this.groupRowByName(name)
      .getByTestId(TestIds.configurationGroupRowSelect)
      .click();
  }

  async createConfiguration(
    name: string,
    variables: { key: string; value: string }[],
  ) {
    await this.page.getByTestId(TestIds.configurationsCreateButton).click();
    const dialog = this.page.getByTestId(TestIds.configurationsDialogPanel);
    await expect(dialog).toBeVisible();
    await dialog.getByTestId(TestIds.configurationsDialogName).fill(name);

    for (let i = 0; i < variables.length; i++) {
      if (i > 0) {
        await dialog.getByTestId(TestIds.configurationsDialogAddVar).click();
      }
      const row = dialog.getByTestId(TestIds.configurationsDialogVar).nth(i);
      await row
        .getByTestId(TestIds.configurationsDialogVarKey)
        .fill(variables[i]!.key);
      await row
        .getByTestId(TestIds.configurationsDialogVarValue)
        .fill(variables[i]!.value);
    }

    await dialog.getByTestId(TestIds.configurationsDialogSubmit).click();
    await expect(dialog).toBeHidden({ timeout: 20_000 });
    await expect(this.configRowByName(name)).toBeVisible();
  }

  configRowByName(name: string) {
    return this.page.getByTestId(TestIds.configurationRow).filter({
      has: this.page
        .getByTestId(TestIds.configurationRowName)
        .filter({ hasText: name }),
    });
  }
}
