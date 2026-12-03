import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { CasesPage } from '../pages/CasesPage'
import { DatasetsPage } from '../pages/DatasetsPage'
import { SharedStepsPage } from '../pages/SharedStepsPage'

test.describe.configure({ mode: 'serial' })

let projectKey = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('CLN')
  await createProject(request, admin.token, {
    key: projectKey,
    name: `Cases library nav ${projectKey}`,
  })
})

async function selectProject(page: import('@playwright/test').Page) {
  const select = page.getByTestId(TestIds.headerProjectSelect)
  await expect
    .poll(async () => select.locator('option').count())
    .toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
}

test(
  'Cases section hosts Datasets and Shared steps; old URLs work',
  {
    tag: ['@VQA-386', '@VUE-252'],
    annotation: [
      { type: 'vulyk', description: 'VQA-386' },
      { type: 'vulyk', description: 'VUE-252' },
    ],
  },
  async ({ page }) => {
    await loginAsAdmin(page)
    await selectProject(page)

    const primaryNav = page.getByTestId(TestIds.primaryNav)
    await expect(
      primaryNav.getByTestId(TestIds.navLinkDatasets),
    ).toHaveCount(0)
    await expect(
      primaryNav.getByTestId(TestIds.navLinkSharedSteps),
    ).toHaveCount(0)

    const cases = new CasesPage(page)
    await cases.open()
    const subnav = page.getByTestId(TestIds.casesSectionSubnav)
    await expect(subnav).toBeVisible()
    await expect(subnav.getByTestId(TestIds.navLinkDatasets)).toBeVisible()
    await expect(subnav.getByTestId(TestIds.navLinkSharedSteps)).toBeVisible()

    const datasets = new DatasetsPage(page)
    await datasets.open()
    await expect(page.getByTestId(TestIds.datasetsCreateButton)).toBeVisible()
    await expect(
      page.getByTestId(TestIds.casesSectionBreadcrumbs),
    ).toBeVisible()
    await expect(
      page.getByTestId(TestIds.casesSectionBreadcrumbParent),
    ).toHaveText(/cases/i)
    await expect(
      page.getByTestId(TestIds.casesSectionBreadcrumbCurrent),
    ).toBeVisible()
    await expect(page.getByTestId(TestIds.navLinkCases)).toHaveClass(/active/)

    const shared = new SharedStepsPage(page)
    await shared.open()
    await expect(
      page.getByTestId(TestIds.sharedStepsCreateButton),
    ).toBeVisible()
    await expect(
      page.getByTestId(TestIds.casesSectionBreadcrumbCurrent),
    ).toBeVisible()
    await expect(page.getByTestId(TestIds.navLinkCases)).toHaveClass(/active/)

    await page.goto('/datasets')
    await expect(page.getByTestId(TestIds.datasetsPage)).toBeVisible()
    await expect(page.getByTestId(TestIds.navLinkCases)).toHaveClass(/active/)

    await page.goto('/shared-steps')
    await expect(page.getByTestId(TestIds.sharedStepsPage)).toBeVisible()
    await expect(page.getByTestId(TestIds.navLinkCases)).toHaveClass(/active/)

    // Mobile drawer: libraries still absent from primary nav.
    await page.setViewportSize({ width: 390, height: 844 })
    await page.getByTestId(TestIds.headerMenuToggle).click()
    const drawerNav = page.getByTestId(TestIds.primaryNav)
    await expect(
      drawerNav.getByTestId(TestIds.navLinkDatasets),
    ).toHaveCount(0)
    await expect(
      drawerNav.getByTestId(TestIds.navLinkSharedSteps),
    ).toHaveCount(0)
  },
)
