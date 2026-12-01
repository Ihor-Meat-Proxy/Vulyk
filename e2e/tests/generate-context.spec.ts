import { expect, test } from '@playwright/test'
import { createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { API_URL, uniqueKey } from '../fixtures/env'
import { GeneratePage } from '../pages/GeneratePage'
import { TestIds } from '../../frontend/src/testing/testIds'

test.describe.configure({ mode: 'serial' })

test('Generate context selection shows preview meter', {
  tag: ['@VQA-380', '@VUE-246'],
  annotation: [
    { type: 'vulyk', description: 'VQA-380' },
    { type: 'vulyk', description: 'VUE-246' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('GC')
  const project = await createProject(request, admin.token, {
    key,
    name: `Generate Context ${key}`,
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
  expect(cfg.ok()).toBeTruthy()

  await loginAsAdmin(page)
  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(key))
  if (idx >= 0) await select.selectOption({ index: idx })

  const gen = new GeneratePage(page)
  await gen.open()

  const section = page.getByTestId(TestIds.generateContextSection)
  await expect(section).toBeVisible()
  await expect(page.getByTestId(TestIds.generateRequirementsInput)).toBeVisible()
  await expect(page.getByTestId(TestIds.generateContextPreviewButton)).toBeVisible()
  await expect(page.getByTestId(TestIds.generatePresetSelect)).toBeVisible()
  await expect(page.getByTestId(TestIds.generateDocumentUploadButton)).toBeVisible()
  await expect(page.getByTestId(TestIds.generateContextCasePicker)).toBeVisible()

  await page.getByTestId(TestIds.generateRequirementsInput).fill(
    'Users can reset passwords via email link within 24 hours',
  )
  await page.getByTestId(TestIds.generateContextPreviewButton).click()

  await expect(page.getByTestId(TestIds.generateContextBudget)).toBeVisible({
    timeout: 20_000,
  })
  await expect(page.getByTestId(TestIds.generateContextItemList)).toBeVisible()
  await expect(page.getByTestId(TestIds.generateContextBudget)).toContainText(/8000|budget|бюджет|Budget|presupuesto|jetons/i)
})
