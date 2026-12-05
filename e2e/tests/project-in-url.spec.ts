/**
 * #524 — active project lives in ?project= (URL wins over localStorage).
 */
import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'

test.describe.configure({ mode: 'serial' })

let keyA = ''
let keyB = ''
let idA = ''
let idB = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  keyA = uniqueKey('PA')
  keyB = uniqueKey('PB')
  const a = await createProject(request, admin.token, {
    key: keyA,
    name: `URL A ${keyA}`,
  })
  const b = await createProject(request, admin.token, {
    key: keyB,
    name: `URL B ${keyB}`,
  })
  idA = a.id
  idB = b.id
})

test('URL ?project= selects project over localStorage', {
  tag: ['@VQA-411', '@VUE-277'],
  annotation: [
    { type: 'vulyk', description: 'VQA-411' },
    { type: 'vulyk', description: 'VUE-277' },
  ],
}, async ({ page }) => {
  await loginAsAdmin(page)

  const select = page.getByTestId(TestIds.headerProjectSelect)
  await expect
    .poll(async () => select.locator('option').count())
    .toBeGreaterThan(0)

  // Storage holds A; open a cases URL for B.
  await page.evaluate((id) => {
    localStorage.setItem('vulyk.selectedProjectId', id)
  }, idA)

  await page.goto(`/?project=${encodeURIComponent(keyB)}`)
  await expect(page.getByTestId(TestIds.caseListPanel)).toBeVisible({
    timeout: 30_000,
  })

  await expect
    .poll(async () => select.inputValue())
    .toBe(idB)
  await expect
    .poll(() => new URL(page.url()).searchParams.get('project'))
    .toBe(keyB)

  // Switching project updates the URL.
  await select.selectOption(idA)
  await expect
    .poll(() => new URL(page.url()).searchParams.get('project'))
    .toBe(keyA)
  await expect(select).toHaveValue(idA)
})
