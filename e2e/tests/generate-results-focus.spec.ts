import { expect, test } from '@playwright/test'
import { createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { API_URL, uniqueKey } from '../fixtures/env'
import { GeneratePage } from '../pages/GeneratePage'
import { TestIds } from '../../frontend/src/testing/testIds'

test.describe.configure({ mode: 'serial' })

test('Generate scrolls to and focuses results after mock LLM drafts', {
  tag: ['@VQA-422', '@VUE-290'],
  annotation: [
    { type: 'vulyk', description: 'VQA-422' },
    { type: 'vulyk', description: 'VUE-290' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('GRF')
  const project = await createProject(request, admin.token, {
    key,
    name: `Generate Results Focus ${key}`,
  })

  const cfg = await request.post(
    `${API_URL}/api/v1/projects/${project.id}/llm/configs`,
    {
      headers: { Authorization: `Bearer ${admin.token}` },
      data: {
        provider: 'mock',
        name: `Mock ${key}`,
        model: 'mock-1',
        is_default: true,
      },
    },
  )
  expect(cfg.ok(), await cfg.text()).toBeTruthy()

  await loginAsAdmin(page)
  const select = page.locator('.project-select')
  await expect
    .poll(async () => select.locator('option').count())
    .toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(key))
  if (idx >= 0) await select.selectOption({ index: idx })

  const gen = new GeneratePage(page)
  await gen.open()

  const status = page.getByTestId(TestIds.generateStatus)
  await expect(status).toHaveAttribute('aria-live', 'polite')
  await expect(page.getByTestId(TestIds.generateSectionNav)).toBeVisible()

  // Long page: jump to code section then generate so results are off-screen.
  await page.getByTestId(TestIds.generateSectionNavCode).click()
  await gen.generateDrafts(
    'Users can reset passwords via email link after requesting a reset.',
  )

  const notice = page.getByTestId(TestIds.generateNotice)
  await expect(notice).toBeVisible({ timeout: 20_000 })
  await expect(notice).toContainText(/mock/i)
  await expect(status).toBeVisible()

  const results = page.getByTestId(TestIds.generateCasesResults)
  await expect(results).toBeVisible()
  await expect(results).toBeInViewport()
  await expect(results).toBeFocused({ timeout: 10_000 })
})
