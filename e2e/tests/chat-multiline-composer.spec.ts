import { expect, test } from '@playwright/test'
import { createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { API_URL, uniqueKey } from '../fixtures/env'
import { TestIds } from '../../frontend/src/testing/testIds'

test.describe.configure({ mode: 'serial' })

test('chat composer Shift+Enter inserts newline; Enter sends', {
  tag: ['@VQA-418', '@VUE-288'],
  annotation: [
    { type: 'vulyk', description: 'VQA-418' },
    { type: 'vulyk', description: 'VUE-288' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('ML')
  const project = await createProject(request, admin.token, {
    key,
    name: `Chat Multiline ${key}`,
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

  await page
    .getByTestId(TestIds.primaryNav)
    .getByRole('link', { name: /^Chat$|Чат/i })
    .click()

  const composer = page.getByTestId(TestIds.chatInput)
  await expect(composer).toBeVisible()
  await expect(composer).toHaveAttribute('aria-label', /./)
  expect(await composer.evaluate((el) => el.tagName)).toBe('TEXTAREA')

  await composer.fill('line one')
  await composer.press('Shift+Enter')
  await composer.pressSequentially('line two')
  await expect(composer).toHaveValue('line one\nline two')

  await composer.press('Enter')
  await expect(composer).toHaveValue('')

  const userTurn = page
    .getByTestId(TestIds.chatMessages)
    .getByTestId(TestIds.chatMessage)
    .first()
  await expect(userTurn).toContainText(/line one/)
  await expect(userTurn).toContainText(/line two/)

  await expect(
    page
      .getByTestId(TestIds.chatMessages)
      .getByTestId(TestIds.chatMessage)
      .nth(1),
  ).toBeVisible({ timeout: 20_000 })
})
