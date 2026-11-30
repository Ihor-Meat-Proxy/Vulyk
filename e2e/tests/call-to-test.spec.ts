import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createCase, createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { CasesPage } from '../pages/CasesPage'

test.describe.configure({ mode: 'serial' })

let projectKey = ''
let projectId = ''
let callerTitle = ''
let calleeTitle = ''
let calleeKey = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('CTT')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Call to test ${projectKey}`,
  })
  projectId = project.id
  callerTitle = `Caller case ${projectKey}`
  calleeTitle = `Callee case ${projectKey}`
  const callee = await createCase(request, admin.token, projectId, {
    title: calleeTitle,
    steps: [
      { action: 'Callee step A', expected_result: 'A ok', data: '' },
      { action: 'Callee step B', expected_result: 'B ok', data: '' },
    ],
  })
  calleeKey = callee.case.key
  await createCase(request, admin.token, projectId, {
    title: callerTitle,
    steps: [{ action: 'Caller seed', expected_result: 'ok', data: '' }],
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

test('call to test insert, save, and authoring round-trip', {
  tag: ['@VQA-372', '@VUE-238'],
  annotation: [
    { type: 'vulyk', description: 'VQA-372' },
    { type: 'vulyk', description: 'VUE-238' },
  ],
}, async ({ page }) => {
  await loginAsAdmin(page)
  await selectProject(page)

  const cases = new CasesPage(page)
  await cases.open()
  await cases.search(callerTitle)
  await cases.openCaseByTitle(callerTitle)
  await page.getByTestId(TestIds.caseDetailEditButton).click()
  await page.getByTestId(TestIds.caseDetailInsertCallToTestButton).click()

  const picker = page.getByTestId(TestIds.caseDetailCallToTestPickerPanel)
  await expect(picker).toBeVisible()
  await page
    .getByTestId(TestIds.caseDetailCallToTestPickerSearch)
    .fill(calleeTitle)
  await picker
    .getByTestId(TestIds.caseDetailCallToTestPickerItem)
    .filter({ hasText: calleeKey })
    .click()
  await expect(picker).toBeHidden({ timeout: 20_000 })

  const callRow = page.getByTestId(TestIds.caseDetailCallToTestRow)
  await expect(callRow).toBeVisible()
  await expect(callRow).toContainText(calleeKey)
  await expect(callRow).toContainText(calleeTitle)
  // Placeholder only — callee steps must not appear as expanded authoring lines.
  await expect(page.getByText('Callee step A')).toHaveCount(0)

  await page.getByTestId(TestIds.caseDetailSaveButton).click()
  await expect(page.getByTestId(TestIds.caseDetailStickyBar)).toBeHidden({
    timeout: 30_000,
  })

  await page.reload()
  await expect(page.getByTestId(TestIds.caseDetailPage)).toBeVisible({
    timeout: 30_000,
  })
  await expect(page.getByTestId(TestIds.caseDetailCallToTestRow)).toBeVisible({
    timeout: 20_000,
  })
  await expect(page.getByTestId(TestIds.caseDetailCallToTestRow)).toContainText(
    calleeKey,
  )
})
