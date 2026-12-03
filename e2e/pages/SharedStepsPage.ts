import { expect, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'

export class SharedStepsPage {
  constructor(readonly page: Page) {}

  async open() {
    await this.page.getByTestId(TestIds.navLinkCases).click()
    await expect(this.page.getByTestId(TestIds.casesSectionSubnav)).toBeVisible()
    await this.page.getByTestId(TestIds.navLinkSharedSteps).click()
    await expect(this.page.getByTestId(TestIds.sharedStepsPage)).toBeVisible()
  }

  async create(name: string, lines: { action: string; expected: string }[]) {
    await this.page.getByTestId(TestIds.sharedStepsCreateButton).click()
    const dialog = this.page.getByTestId(TestIds.sharedStepsDialogPanel)
    await expect(dialog).toBeVisible()
    await dialog.getByTestId(TestIds.sharedStepsDialogName).fill(name)

    for (let i = 0; i < lines.length; i++) {
      if (i > 0) {
        await dialog.getByTestId(TestIds.sharedStepsDialogAddLine).click()
      }
      const row = dialog.getByTestId(TestIds.sharedStepsDialogLine).nth(i)
      await row
        .getByTestId(TestIds.sharedStepsDialogLineAction)
        .fill(lines[i]!.action)
      await row
        .getByTestId(TestIds.sharedStepsDialogLineExpected)
        .fill(lines[i]!.expected)
    }

    await dialog.getByTestId(TestIds.sharedStepsDialogSubmit).click()
    await expect(dialog).toBeHidden({ timeout: 20_000 })
    await expect(this.rowByName(name)).toBeVisible()
  }

  rowByName(name: string) {
    return this.page.getByTestId(TestIds.sharedStepRow).filter({
      has: this.page
        .getByTestId(TestIds.sharedStepRowName)
        .filter({ hasText: name }),
    })
  }

  async usageCount(name: string): Promise<number> {
    const text = await this.rowByName(name)
      .getByTestId(TestIds.sharedStepRowUsage)
      .innerText()
    return Number(text.trim())
  }

  async deleteExpectBlocked(name: string) {
    await this.rowByName(name).getByTestId(TestIds.sharedStepRowDelete).click()
    await this.page.getByTestId(TestIds.confirmDialogConfirm).click()
    await expect(this.page.getByTestId(TestIds.sharedStepsError)).toBeVisible({
      timeout: 20_000,
    })
    await expect(this.rowByName(name)).toBeVisible()
  }
}
