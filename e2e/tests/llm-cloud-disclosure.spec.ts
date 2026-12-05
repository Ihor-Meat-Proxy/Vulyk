import { expect, test } from '@playwright/test'
import { createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { API_URL, uniqueKey } from '../fixtures/env'
import { GeneratePage } from '../pages/GeneratePage'
import { ReviewQueuePage } from '../pages/ReviewQueuePage'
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

async function openChat(page: import('@playwright/test').Page) {
  await page.getByTestId(TestIds.navLinkChat).click()
  await expect(page.getByTestId(TestIds.chatPage)).toBeVisible()
}

test(
  'cloud LLM disclosure shows for cloud provider and hides for mock',
  {
    tag: ['@VQA-423', '@VUE-283'],
    annotation: [
      { type: 'vulyk', description: 'VQA-423' },
      { type: 'vulyk', description: 'VUE-283' },
    ],
  },
  async ({ page, request }) => {
    const admin = await ensureAdminSession(request)
    const key = uniqueKey('CD')
    const project = await createProject(request, admin.token, {
      key,
      name: `Cloud Disclosure ${key}`,
    })

    // Explicit mock default — no cloud egress disclosure.
    const mockCfg = await request.post(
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
    expect(mockCfg.ok(), await mockCfg.text()).toBeTruthy()
    const mockBody = (await mockCfg.json()) as { id: string }

    await loginAsAdmin(page)
    await selectProjectByKey(page, key)

    const generate = new GeneratePage(page)
    await generate.open()
    await expect(page.getByTestId(TestIds.llmCloudDisclosure)).toHaveCount(0)

    await openChat(page)
    await expect(page.getByTestId(TestIds.llmCloudDisclosure)).toHaveCount(0)

    const review = new ReviewQueuePage(page)
    await review.open()
    await expect(page.getByTestId(TestIds.llmCloudDisclosure)).toHaveCount(0)

    // Cloud vendor config only (no generate/ask — never hit the vendor).
    const del = await request.delete(
      `${API_URL}/api/v1/projects/${project.id}/llm/configs/${mockBody.id}`,
      { headers: { Authorization: `Bearer ${admin.token}` } },
    )
    expect(del.ok(), await del.text()).toBeTruthy()

    const cloudCfg = await request.post(
      `${API_URL}/api/v1/projects/${project.id}/llm/configs`,
      {
        headers: { Authorization: `Bearer ${admin.token}` },
        data: {
          provider: 'openrouter',
          name: `OR ${key}`,
          model: 'unused-model',
          api_key: 'sk-test-not-used',
          is_default: true,
        },
      },
    )
    expect(cloudCfg.ok(), await cloudCfg.text()).toBeTruthy()

    // Reload so model pickers pick up the new default (no sticky mock id).
    await page.reload()
    await selectProjectByKey(page, key)

    await generate.open()
    await expect(page.getByTestId(TestIds.llmCloudDisclosure)).toBeVisible()
    await expect(
      page.getByTestId(TestIds.llmCloudDisclosureProvider),
    ).toContainText(/openrouter/i)
    await expect(
      page.getByTestId(`${TestIds.docsGuideLink}-llm-cloud-disclosure`),
    ).toBeVisible()

    await openChat(page)
    await expect(page.getByTestId(TestIds.llmCloudDisclosure)).toBeVisible()
    await expect(
      page.getByTestId(TestIds.llmCloudDisclosureProvider),
    ).toContainText(/openrouter/i)

    await review.open()
    await expect(page.getByTestId(TestIds.llmCloudDisclosure)).toBeVisible()
    await expect(
      page.getByTestId(TestIds.llmCloudDisclosureProvider),
    ).toContainText(/openrouter/i)
  },
)
