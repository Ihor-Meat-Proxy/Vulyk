import { expect, test, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createCase, createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { chooseLocale } from '../fixtures/header'
import { CasesPage } from '../pages/CasesPage'

test.describe.configure({ mode: 'serial' })

async function selectProject(page: Page, projectKey: string) {
  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
}

async function assertLongTitleExposed(page: Page, fullTitle: string, suffix: string) {
  const titleLink = page.getByTestId(TestIds.caseRowTitle).first()
  await expect(titleLink).toBeVisible({ timeout: 20_000 })
  await expect(titleLink).toHaveAttribute('title', fullTitle)
  await expect(titleLink).toHaveAttribute('aria-label', fullTitle)
  await expect(titleLink).toHaveAccessibleName(fullTitle)

  const tail = titleLink.getByTestId(TestIds.caseRowTitleMidTail)
  await expect(tail).toBeVisible()
  await expect(tail).toHaveText(suffix)

  const head = titleLink.getByTestId(TestIds.caseRowTitleMidHead)
  const headOverflows = await head.evaluate(
    (el) => el.scrollWidth > el.clientWidth + 1,
  )
  expect(headOverflows).toBe(true)
}

test('long case title keeps suffix visible and full name for AT (en + de)', {
  tag: ['@VQA-405', '@VUE-271'],
  annotation: [
    { type: 'vulyk', description: 'VQA-405' },
    { type: 'vulyk', description: 'VUE-271' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('LTS')
  const project = await createProject(request, admin.token, {
    key,
    name: `Long title ${key}`,
  })
  // Unique part at the end — mid-ellipsis keeps the last 24 characters.
  const suffix = `END-${key}`.slice(0, 24)
  const fullTitle =
    'Sehr langer Falltitel der in der Spalte gekuerzt wird und das unterscheidende Ende behalten muss ' +
    'x'.repeat(60) +
    suffix

  await createCase(request, admin.token, project.id, {
    title: fullTitle,
    priority: 'high',
    status: 'ready',
  })

  await loginAsAdmin(page)
  await selectProject(page, key)
  const cases = new CasesPage(page)
  await cases.open()
  await expect(cases.caseListHead()).toBeVisible({ timeout: 20_000 })

  const visibleSuffix = fullTitle.slice(-24)
  expect(visibleSuffix).toContain(suffix)
  await assertLongTitleExposed(page, fullTitle, visibleSuffix)

  await chooseLocale(page, 'Deutsch')
  await expect(page.locator('html')).toHaveAttribute('lang', 'de')
  await cases.open()
  await expect(cases.caseListHead()).toBeVisible({ timeout: 20_000 })
  await assertLongTitleExposed(page, fullTitle, visibleSuffix)

  await chooseLocale(page, 'English')
  await expect(page.locator('html')).toHaveAttribute('lang', 'en')
})
