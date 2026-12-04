import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'

test.describe.configure({ mode: 'serial' })

let projectKey = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('SW')
  await createProject(request, admin.token, {
    key: projectKey,
    name: `Sidebar width ${projectKey}`,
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
  'sidebar width fits longest nav label without clipping',
  {
    tag: ['@VQA-389', '@VUE-255'],
    annotation: [
      { type: 'vulyk', description: 'VQA-389' },
      { type: 'vulyk', description: 'VUE-255' },
    ],
  },
  async ({ page }) => {
    await loginAsAdmin(page)
    await selectProject(page)
    await page.setViewportSize({ width: 1440, height: 900 })

    const sidebar = page.getByTestId(TestIds.navDrawer)
    await expect(sidebar).toBeVisible()
    const box = await sidebar.boundingBox()
    expect(box).toBeTruthy()
    // Narrower than the old fixed 260px desktop width.
    expect(box!.width).toBeLessThan(260)
    expect(box!.width).toBeGreaterThanOrEqual(120)

    const links = sidebar.getByTestId(TestIds.primaryNav).locator('a')
    const count = await links.count()
    expect(count).toBeGreaterThan(3)
    for (let i = 0; i < count; i++) {
      const link = links.nth(i)
      await expect(link).toBeVisible()
      const overflow = await link.evaluate((el) => {
        const style = getComputedStyle(el)
        return {
          wrap: style.whiteSpace,
          scrollWidth: el.scrollWidth,
          clientWidth: el.clientWidth,
        }
      })
      expect(overflow.wrap).toBe('nowrap')
      expect(overflow.scrollWidth).toBeLessThanOrEqual(overflow.clientWidth + 1)
    }
  },
)
