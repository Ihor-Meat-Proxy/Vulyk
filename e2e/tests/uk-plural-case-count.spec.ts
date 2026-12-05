import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { chooseLocale } from '../fixtures/header'

test('uk case-list count uses Slavic plural forms', {
  tag: ['@VQA-401', '@VUE-267'],
  annotation: [
    { type: 'vulyk', description: 'VQA-401' },
    { type: 'vulyk', description: 'VUE-267' },
  ],
}, async ({ page, request }) => {
  await ensureAdminSession(request)
  await loginAsAdmin(page)
  await expect(page.getByTestId(TestIds.appShell)).toBeVisible({
    timeout: 60_000,
  })

  await chooseLocale(page, 'Українська')
  await expect(page.locator('html')).toHaveAttribute('lang', 'uk')

  const count = page.getByTestId(TestIds.caseListCount)
  await expect(count).toBeVisible({ timeout: 30_000 })
  const text = (await count.innerText()).trim()
  // Number + Ukrainian case noun (one/few/many), never English "cases" / "case(s)".
  expect(text).toMatch(/\d[\d\s]*\s+(кейс|кейси|кейсів)(?:\s|·|$)/)
  expect(text.toLowerCase()).not.toMatch(/\bcase/)
})
