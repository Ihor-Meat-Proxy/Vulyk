import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createCase, createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { CasesPage } from '../pages/CasesPage'

test.describe.configure({ mode: 'serial' })

let projectKey = ''
let projectId = ''
let caseTitle = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('SAS')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Save as shared ${projectKey}`,
  })
  projectId = project.id
  caseTitle = `Save as shared case ${projectKey}`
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

async function openEditor(page: import('@playwright/test').Page) {
  await loginAsAdmin(page)
  await selectProject(page)
  const cases = new CasesPage(page)
  await cases.open()
  await cases.search(caseTitle)
  await cases.openCaseByTitle(caseTitle)
  await page.getByTestId(TestIds.caseDetailEditButton).click()
  await expect(page.getByTestId(TestIds.caseDetailStickyBar)).toBeVisible()
}

test('save as shared step: accept, dismiss, and don’t-show-again', {
  tag: ['@VQA-391', '@VUE-257'],
  annotation: [
    { type: 'vulyk', description: 'VQA-391' },
    { type: 'vulyk', description: 'VUE-257' },
  ],
}, async ({ page }) => {
  await openEditor(page)

  // Accept: new step → prompt → save as shared → linked block
  await page.getByTestId(TestIds.caseDetailAddStepButton).click()
  const steps = page.getByTestId(TestIds.caseDetailStep)
  await steps
    .last()
    .getByTestId(TestIds.caseDetailStepAction)
    .fill(`Promote me ${projectKey}`)
  const prompt = page.getByTestId(TestIds.caseDetailSaveAsSharedPrompt)
  await expect(prompt).toBeVisible()
  await prompt.getByTestId(TestIds.caseDetailSaveAsSharedAccept).click()
  await expect(page.getByTestId(TestIds.caseDetailSharedStepBlock)).toBeVisible({
    timeout: 20_000,
  })
  await expect(prompt).toHaveCount(0)

  // Dismiss: another new step → dismiss hides for that step only
  await page.getByTestId(TestIds.caseDetailAddStepButton).click()
  await steps
    .last()
    .getByTestId(TestIds.caseDetailStepAction)
    .fill(`Dismiss me ${projectKey}`)
  await expect(prompt).toBeVisible()
  await prompt.getByTestId(TestIds.caseDetailSaveAsSharedDismiss).click()
  await expect(prompt).toHaveCount(0)

  // Don’t show again on a fresh step
  await page.getByTestId(TestIds.caseDetailAddStepButton).click()
  await steps
    .last()
    .getByTestId(TestIds.caseDetailStepAction)
    .fill(`Dont show ${projectKey}`)
  await expect(prompt).toBeVisible()
  await prompt.getByTestId(TestIds.caseDetailSaveAsSharedDontShowAgain).click()
  await expect(prompt).toHaveCount(0)

  // Preference sticks for the next new step in this session
  await page.getByTestId(TestIds.caseDetailAddStepButton).click()
  await steps
    .last()
    .getByTestId(TestIds.caseDetailStepAction)
    .fill(`Still hidden ${projectKey}`)
  await expect(
    page.getByTestId(TestIds.caseDetailSaveAsSharedPrompt),
  ).toHaveCount(0)

  // And after leaving / re-entering edit (localStorage)
  await page.reload()
  await selectProject(page)
  const cases = new CasesPage(page)
  await cases.open()
  await cases.search(caseTitle)
  await cases.openCaseByTitle(caseTitle)
  await page.getByTestId(TestIds.caseDetailEditButton).click()
  await page.getByTestId(TestIds.caseDetailAddStepButton).click()
  await page
    .getByTestId(TestIds.caseDetailStep)
    .last()
    .getByTestId(TestIds.caseDetailStepAction)
    .fill(`After reload ${projectKey}`)
  await expect(
    page.getByTestId(TestIds.caseDetailSaveAsSharedPrompt),
  ).toHaveCount(0)
})
