import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createCase, createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { CasesPage } from '../pages/CasesPage'
import { SharedStepsPage } from '../pages/SharedStepsPage'

test.describe.configure({ mode: 'serial' })

let projectKey = ''
let projectId = ''
let caseTitle = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('SS')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Shared steps ${projectKey}`,
  })
  projectId = project.id
  caseTitle = `Shared steps case ${projectKey}`
  await createCase(request, admin.token, projectId, {
    title: caseTitle,
    steps: [{ action: 'Seed step', expected_result: 'ok', data: '' }],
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

test('shared steps library create, insert into case, usage_count, delete blocked', {
  tag: ['@VQA-367', '@VUE-237'],
  annotation: [
    { type: 'vulyk', description: 'VQA-367' },
    { type: 'vulyk', description: 'VUE-237' },
  ],
}, async ({ page }) => {
  await loginAsAdmin(page)
  await selectProject(page)

  const sharedName = `Login block ${projectKey}`
  const library = new SharedStepsPage(page)
  await library.open()
  await library.create(sharedName, [
    { action: 'Open login', expected: 'Form visible' },
    { action: 'Submit credentials', expected: 'Dashboard loads' },
  ])
  expect(await library.usageCount(sharedName)).toBe(0)

  const cases = new CasesPage(page)
  await cases.open()
  await cases.search(caseTitle)
  await cases.openCaseByTitle(caseTitle)
  await page.getByTestId(TestIds.caseDetailEditButton).click()
  await page.getByTestId(TestIds.caseDetailInsertSharedStepButton).click()

  const picker = page.getByTestId(TestIds.caseDetailSharedStepPickerPanel)
  await expect(picker).toBeVisible()
  await picker
    .getByTestId(TestIds.caseDetailSharedStepPickerItem)
    .filter({ hasText: sharedName })
    .click()
  await expect(picker).toBeHidden({ timeout: 20_000 })
  await expect(
    page.getByTestId(TestIds.caseDetailSharedStepBlock),
  ).toBeVisible()
  await page.getByTestId(TestIds.caseDetailSaveButton).click()
  await expect(page.getByTestId(TestIds.caseDetailStickyBar)).toBeHidden({
    timeout: 30_000,
  })

  await library.open()
  await expect
    .poll(async () => library.usageCount(sharedName), { timeout: 20_000 })
    .toBe(1)
  await library.deleteExpectBlocked(sharedName)
})
