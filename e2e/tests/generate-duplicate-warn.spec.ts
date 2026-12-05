import { expect, test } from '@playwright/test'
import { createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { API_URL, uniqueKey } from '../fixtures/env'
import { GeneratePage } from '../pages/GeneratePage'
import { TestIds } from '../../frontend/src/testing/testIds'

test.describe.configure({ mode: 'serial' })

async function selectProjectByKey(
  page: import('@playwright/test').Page,
  key: string,
) {
  const select = page.locator('.project-select')
  await expect
    .poll(async () => select.locator('option').count())
    .toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(key))
  if (idx >= 0) await select.selectOption({ index: idx })
}

test(
  'Generate warns or skips near-duplicate drafts (mock LLM)',
  {
    tag: ['@VQA-424', '@VUE-284'],
    annotation: [
      { type: 'vulyk', description: 'VQA-424' },
      { type: 'vulyk', description: 'VUE-284' },
    ],
  },
  async ({ page, request }) => {
    const admin = await ensureAdminSession(request)
    const key = uniqueKey('GD')
    const project = await createProject(request, admin.token, {
      key,
      name: `Generate Dup ${key}`,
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
    await selectProjectByKey(page, key)

    const gen = new GeneratePage(page)
    await gen.open()

    const reqText = `Users can reset passwords via email for ${key}`
    await expect(
      page.getByTestId(TestIds.generateSkipSimilarCheckbox),
    ).toBeChecked()

    await gen.generateDrafts(reqText)
    await expect(page.locator('.notice').first()).toBeVisible({
      timeout: 20_000,
    })
    await expect(
      page.getByTestId(TestIds.generateSimilarWarning),
    ).toHaveCount(0)
    await expect(
      page.getByTestId(TestIds.generateReviewQueueLink),
    ).toBeVisible()

    await gen.generateDrafts(reqText)
    await expect(
      page.getByTestId(TestIds.generateSimilarWarning),
    ).toBeVisible({ timeout: 20_000 })
    await expect(
      page.getByTestId(TestIds.generateSimilarWarningItem).first(),
    ).toBeVisible()
  },
)
