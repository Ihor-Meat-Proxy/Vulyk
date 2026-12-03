import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { ConfigurationsPage } from '../pages/ConfigurationsPage'

test.describe.configure({ mode: 'serial' })

let projectKey = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('RCN')
  await createProject(request, admin.token, {
    key: projectKey,
    name: `Runs configurations nav ${projectKey}`,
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
  'Runs section hosts Configurations; old URL works',
  {
    tag: ['@VQA-387', '@VUE-253'],
    annotation: [
      { type: 'vulyk', description: 'VQA-387' },
      { type: 'vulyk', description: 'VUE-253' },
    ],
  },
  async ({ page }) => {
    await loginAsAdmin(page)
    await selectProject(page)

    const primaryNav = page.getByTestId(TestIds.primaryNav)
    await expect(
      primaryNav.getByTestId(TestIds.navLinkConfigurations),
    ).toHaveCount(0)

    await page.getByTestId(TestIds.navLinkRuns).click()
    const subnav = page.getByTestId(TestIds.runsSectionSubnav)
    await expect(subnav).toBeVisible()
    await expect(
      subnav.getByTestId(TestIds.navLinkConfigurations),
    ).toBeVisible()

    const configs = new ConfigurationsPage(page)
    await configs.open()
    await expect(
      page.getByTestId(TestIds.configurationsCreateGroupButton),
    ).toBeVisible()
    await expect(
      page.getByTestId(TestIds.runsSectionBreadcrumbs),
    ).toBeVisible()
    await expect(
      page.getByTestId(TestIds.runsSectionBreadcrumbParent),
    ).toBeVisible()
    await expect(
      page.getByTestId(TestIds.runsSectionBreadcrumbCurrent),
    ).toBeVisible()
    await expect(page.getByTestId(TestIds.navLinkRuns)).toHaveClass(/active/)

    await page.goto('/configurations')
    await expect(page.getByTestId(TestIds.configurationsPage)).toBeVisible()
    await expect(page.getByTestId(TestIds.navLinkRuns)).toHaveClass(/active/)

    await page.setViewportSize({ width: 390, height: 844 })
    await page.getByTestId(TestIds.headerMenuToggle).click()
    await expect(
      page.getByTestId(TestIds.primaryNav).getByTestId(
        TestIds.navLinkConfigurations,
      ),
    ).toHaveCount(0)
  },
)
