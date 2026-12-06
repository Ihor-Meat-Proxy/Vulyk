import { expect, test, type Page, type Route } from '@playwright/test'
import { createCase, createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { CasesPage } from '../pages/CasesPage'
import { TestIds } from '../../frontend/src/testing/testIds'

test.describe.configure({ mode: 'serial' })

let projectKey = ''
let projectId = ''
let adminToken = ''
let caseTitle = ''
let caseId = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  adminToken = admin.token
  projectKey = uniqueKey('CF')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Conflict ${projectKey}`,
  })
  projectId = project.id
  caseTitle = `Conflict base ${projectKey}`
  const created = await createCase(request, adminToken, projectId, {
    title: caseTitle,
    steps: [
      { action: 'Open case', expected_result: 'Editor loads', data: '' },
    ],
  })
  caseId = created.case.id
})

async function selectProject(page: Page) {
  const select = page.getByTestId(TestIds.headerProjectSelect)
  await expect
    .poll(async () => select.locator('option').count())
    .toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
}

async function openCaseEditor(page: Page) {
  await loginAsAdmin(page)
  await selectProject(page)
  const cases = new CasesPage(page)
  await cases.open()
  await cases.search(caseTitle)
  await cases.openCaseByTitle(caseTitle)
  await page.getByTestId(TestIds.caseDetailEditButton).click()
  await expect(page.getByTestId(TestIds.caseDetailStickyBar)).toBeVisible()
}

test(
  'case save 409 opens compare UI; keep local without losing text',
  {
    tag: ['@VQA-438', '@VUE-300'],
    annotation: [
      { type: 'vulyk', description: 'VQA-438' },
      { type: 'vulyk', description: 'VUE-300' },
    ],
  },
  async ({ page }) => {
    await openCaseEditor(page)

    const localTitle = `Local edit ${projectKey}`
    const serverTitle = `Server wins ${projectKey}`
    await page.getByTestId(TestIds.caseDetailTitleInput).fill(localTitle)
    await expect(page.getByTestId(TestIds.caseDetailStickyUnsaved)).toBeVisible()

    let putCount = 0
    const caseUrl = `**/api/v1/projects/${projectId}/cases/${caseId}`

    const serverDetail = {
      case: {
        id: caseId,
        project_id: projectId,
        suite_id: null,
        key: `${projectKey}-1`,
        title: serverTitle,
        description: 'server description',
        precondition: '',
        priority: 'medium',
        status: 'draft',
        version: 2,
        automation_id: null,
        created_at: new Date().toISOString(),
        updated_at: new Date().toISOString(),
      },
      steps: [
        {
          id: 'step-server',
          case_id: caseId,
          position: 0,
          action: 'Server step',
          expected_result: 'ok',
          data: '',
        },
      ],
      tags: [],
      custom_fields: [],
    }

    await page.route(caseUrl, async (route: Route) => {
      const method = route.request().method()
      if (method === 'PUT') {
        putCount += 1
        // First two PUTs are conflicted saves (initial + after dismiss).
        // The keep-local auto-retry is PUT #3+.
        if (putCount <= 2) {
          await route.fulfill({
            status: 409,
            contentType: 'application/json',
            body: JSON.stringify({
              code: 'conflict',
              detail: 'case version mismatch: expected 1, current 2',
            }),
          })
          return
        }
        const body = route.request().postDataJSON() as {
          title?: string
          expected_version?: number
        }
        expect(body.title).toBe(localTitle)
        expect(body.expected_version).toBe(2)
        await route.fulfill({
          status: 200,
          contentType: 'application/json',
          body: JSON.stringify({
            case: {
              ...serverDetail.case,
              title: localTitle,
              version: 3,
            },
            steps: serverDetail.steps,
            tags: [],
            custom_fields: [],
          }),
        })
        return
      }
      if (method === 'GET') {
        await route.fulfill({
          status: 200,
          contentType: 'application/json',
          body: JSON.stringify(serverDetail),
        })
        return
      }
      await route.continue()
    })

    await page.getByTestId(TestIds.caseDetailSaveButton).click()

    const dialog = page.getByTestId(TestIds.caseConflictDialog)
    await expect(dialog).toBeVisible({ timeout: 15_000 })
    await expect(
      dialog.getByTestId(TestIds.caseConflictField).first(),
    ).toBeVisible()
    // Unsaved local title still in the editor behind the dialog.
    await expect(page.getByTestId(TestIds.caseDetailTitleInput)).toHaveValue(
      localTitle,
    )

    await page.getByTestId(TestIds.caseConflictDismiss).click()
    await expect(dialog).toHaveCount(0)
    await expect(page.getByTestId(TestIds.caseDetailTitleInput)).toHaveValue(
      localTitle,
    )

    // Second save: 409 again, then keep-local retries with server version.
    await page.getByTestId(TestIds.caseDetailSaveButton).click()
    await expect(dialog).toBeVisible({ timeout: 15_000 })
    await page.getByTestId(TestIds.caseConflictKeepLocal).click()

    await expect(dialog).toHaveCount(0, { timeout: 20_000 })
    expect(putCount).toBeGreaterThanOrEqual(3)
    await expect(
      page
        .getByTestId(TestIds.appToast)
        .filter({ hasText: /saved|збереж|enregistr|guardad|gespeichert/i }),
    ).toBeVisible({ timeout: 20_000 })
  },
)
