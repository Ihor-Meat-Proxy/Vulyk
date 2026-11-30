import { expect, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'

export class RequirementsPage {
  constructor(readonly page: Page) {}

  async open() {
    await this.page.getByTestId(TestIds.navLinkRequirements).click()
    await expect(this.page.getByTestId(TestIds.requirementsPage)).toBeVisible({
      timeout: 15_000,
    })
  }

  async createFolder(name: string) {
    await this.page.getByTestId(TestIds.reqFolderTreeNewButton).click()
    const input = this.page.getByTestId(TestIds.folderCreateDialogInput)
    await expect(input).toBeVisible()
    await input.fill(name)
    await this.page.getByTestId(TestIds.promptDialogConfirm).click()
    await expect(
      this.page
        .getByTestId(TestIds.reqFolderNode)
        .filter({
          has: this.page
            .getByTestId(TestIds.reqFolderNodeName)
            .filter({ hasText: name }),
        }),
    ).toBeVisible({ timeout: 20_000 })
  }

  folderByName(name: string) {
    return this.page.getByTestId(TestIds.reqFolderNode).filter({
      has: this.page
        .getByTestId(TestIds.reqFolderNodeName)
        .filter({ hasText: name }),
    })
  }

  async selectFolder(name: string) {
    await this.folderByName(name)
      .getByTestId(TestIds.reqFolderNodeButton)
      .click()
  }

  async renameFolder(name: string, next: string) {
    await this.folderByName(name)
      .getByTestId(TestIds.reqFolderNodeRename)
      .click()
    const input = this.page.getByTestId(TestIds.folderRenameDialogInput)
    await expect(input).toBeVisible()
    await input.fill(next)
    await this.page.getByTestId(TestIds.promptDialogConfirm).click()
    await expect(this.folderByName(next)).toBeVisible({ timeout: 20_000 })
  }

  async deleteEmptyFolder(name: string) {
    await this.folderByName(name)
      .getByTestId(TestIds.reqFolderNodeDelete)
      .click()
    await this.page.getByTestId(TestIds.confirmDialogConfirm).click()
    await expect(this.folderByName(name)).toHaveCount(0, { timeout: 20_000 })
  }

  async createRequirement(title: string) {
    await this.page.getByTestId(TestIds.requirementsTitleInput).fill(title)
    await this.page.getByTestId(TestIds.requirementsAddButton).click()
    await expect(
      this.page.getByTestId(TestIds.requirementRow).filter({ hasText: title }),
    ).toBeVisible({ timeout: 20_000 })
  }
}
