import type { Page } from '@playwright/test'
import { expect } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'

/** Walk the import multi-step wizard (file/mapping state retained across Back). */
export class ImportWizardPage {
  constructor(readonly page: Page) {}

  async openFromNav() {
    await this.page.getByTestId(TestIds.navLinkImport).click()
    await expect(this.page.getByTestId(TestIds.importPage)).toBeVisible()
  }

  step(stepId: string) {
    return this.page.locator(
      `[data-testid="${TestIds.importWizardStep}"][data-entity-key="${stepId}"]`,
    )
  }

  async expectCurrentStep(stepId: string) {
    await expect(this.step(stepId)).toHaveAttribute('aria-current', 'step')
  }

  async next() {
    await this.page.getByTestId(TestIds.importWizardNext).click()
  }

  async back() {
    await this.page.getByTestId(TestIds.importWizardBack).click()
  }

  /** source → upload → map → preview (dry-run) → confirm */
  async advanceToConfirm() {
    await this.next()
    await this.expectCurrentStep('upload')
    await this.next()
    await this.expectCurrentStep('map')
    await this.next()
    await expect(this.page.getByTestId(TestIds.importPreviewPanel)).toBeVisible({
      timeout: 30_000,
    })
    await this.expectCurrentStep('preview')
    await this.next()
    await this.expectCurrentStep('confirm')
    await expect(this.page.getByTestId(TestIds.importConfirmSummary)).toBeVisible()
  }
}
