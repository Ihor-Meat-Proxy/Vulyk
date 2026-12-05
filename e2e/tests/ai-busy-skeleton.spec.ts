import { expect, test, type Page, type Route } from '@playwright/test'
import { createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { API_URL, uniqueKey } from '../fixtures/env'
import { GeneratePage } from '../pages/GeneratePage'
import { ReviewQueuePage } from '../pages/ReviewQueuePage'
import { TestIds } from '../../frontend/src/testing/testIds'

test.describe.configure({ mode: 'serial' })

async function selectProjectByKey(page: Page, key: string) {
  const select = page.locator('.project-select')
  await expect
    .poll(async () => select.locator('option').count())
    .toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(key))
  if (idx >= 0) await select.selectOption({ index: idx })
}

async function delayRoute(route: Route, ms: number) {
  await new Promise((r) => setTimeout(r, ms))
  await route.continue()
}

test('AI Chat, Review, Generate toggle aria-busy with skeleton busy states', {
  tag: ['@VQA-428', '@VUE-288'],
  annotation: [
    { type: 'vulyk', description: 'VQA-428' },
    { type: 'vulyk', description: 'VUE-288' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('AB')
  const project = await createProject(request, admin.token, {
    key,
    name: `AI Busy ${key}`,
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

  // —— Chat ——
  await page.route(`**/api/v1/projects/${project.id}/llm/chat`, (route) =>
    delayRoute(route, 800),
  )
  await page.getByTestId(TestIds.navLinkChat).click()
  await expect(page.getByTestId(TestIds.chatPage)).toBeVisible()
  const chatLog = page.getByTestId(TestIds.chatMessages)
  await expect(chatLog).not.toHaveAttribute('aria-busy', 'true')

  await page.getByTestId(TestIds.chatInput).fill('Which cases cover login?')
  await page.getByTestId(TestIds.chatSendButton).click()
  await expect(chatLog).toHaveAttribute('aria-busy', 'true')
  await expect(page.getByTestId(TestIds.chatLoading)).toBeVisible()
  await expect(chatLog).not.toHaveAttribute('aria-busy', 'true', {
    timeout: 20_000,
  })
  await page.unroute(`**/api/v1/projects/${project.id}/llm/chat`)

  // —— Generate ——
  await page.route(
    `**/api/v1/projects/${project.id}/llm/generate-cases`,
    (route) => delayRoute(route, 800),
  )
  const gen = new GeneratePage(page)
  await gen.open()
  const results = page.getByTestId(TestIds.generateResults)
  await expect(results).not.toHaveAttribute('aria-busy', 'true')

  await gen.generateDrafts(`Password reset coverage for ${key}`)
  await expect(results).toHaveAttribute('aria-busy', 'true')
  await expect(page.getByTestId(TestIds.generateLoading)).toBeVisible()
  await expect(results).not.toHaveAttribute('aria-busy', 'true', {
    timeout: 20_000,
  })
  await page.unroute(`**/api/v1/projects/${project.id}/llm/generate-cases`)

  // —— Review ——
  await page.route(
    `**/api/v1/projects/${project.id}/llm/review-queue**`,
    (route) => delayRoute(route, 800),
  )
  const review = new ReviewQueuePage(page)
  await review.open()
  const list = page.getByTestId(TestIds.reviewQueueList)
  await expect(list).toHaveAttribute('aria-busy', 'true')
  await expect(page.getByTestId(TestIds.reviewQueueLoading)).toBeVisible()
  await expect(list).not.toHaveAttribute('aria-busy', 'true', {
    timeout: 20_000,
  })
})
