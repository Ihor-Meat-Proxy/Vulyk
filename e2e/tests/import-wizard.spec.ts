/**
 * #530 — import multi-step wizard (source → upload → map → preview → confirm).
 */
import { expect, test } from '@playwright/test'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createProject } from '../fixtures/api'
import {
  createUserWithRole,
  ensureAdminSession,
  loginAs,
  loginAsAdmin,
} from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { ImportWizardPage } from '../pages/ImportPage'

const __dirname = path.dirname(fileURLToPath(import.meta.url))
const fixtures = path.join(__dirname, '..', 'fixtures')
const sampleCsv = path.join(fixtures, 'import-wizard-sample.csv')

test.describe.configure({ mode: 'serial' })

let projectId = ''
let projectKey = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('IW')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Import wizard ${projectKey}`,
  })
  projectId = project.id
})

async function selectProject(
  page: import('@playwright/test').Page,
  key: string,
) {
  const select = page.getByTestId(TestIds.headerProjectSelect)
  await expect
    .poll(async () => select.locator('option').count())
    .toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(key))
  expect(idx, `project option for ${key}`).toBeGreaterThanOrEqual(0)
  await select.selectOption({ index: idx })
  await expect
    .poll(async () => {
      const value = await select.inputValue()
      const label = await select.locator(`option[value="${value}"]`).textContent()
      return label ?? ''
    })
    .toContain(key)
}

test('import wizard walks steps then succeeds for import role', {
  tag: ['@VQA-437', '@VUE-299'],
  annotation: [
    { type: 'vulyk', description: 'VQA-437' },
    { type: 'vulyk', description: 'VUE-299' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  // test_architect has import_cases; not only system admin.
  const importer = await createUserWithRole(
    request,
    admin.token,
    projectId,
    'test_architect',
  )
  await loginAs(page, importer.email, importer.password)
  await selectProject(page, projectKey)

  const wiz = new ImportWizardPage(page)
  await wiz.openFromNav()
  await wiz.expectCurrentStep('source')

  await page.getByTestId(TestIds.importImporterSelect).selectOption({
    label: 'Generic CSV',
  })
  await page.getByTestId(TestIds.importFormatSelect).selectOption('csv')
  await wiz.next()
  await wiz.expectCurrentStep('upload')

  await page.getByTestId(TestIds.importUploadInput).setInputFiles(sampleCsv)
  await expect(page.getByTestId(TestIds.importFileName)).toContainText(
    'import-wizard-sample.csv',
  )

  // Back keeps file; forward keeps mapping defaults.
  await wiz.back()
  await wiz.expectCurrentStep('source')
  await wiz.next()
  await expect(page.getByTestId(TestIds.importFileName)).toContainText(
    'import-wizard-sample.csv',
  )

  await wiz.next()
  await wiz.expectCurrentStep('map')
  const titleMap = page.locator(
    `[data-testid="${TestIds.importMappingInput}"][data-entity-key="title"]`,
  )
  await expect(titleMap).toHaveValue('title')

  await wiz.next()
  await expect(page.getByTestId(TestIds.importPreviewPanel)).toBeVisible({
    timeout: 30_000,
  })
  await expect(page.getByTestId(TestIds.importPreviewPanel)).toContainText(
    /Preview|Перегляд|Aperçu|Vista previa|Vorschau/i,
  )
  await expect(page.getByTestId(TestIds.importPreviewPanel)).toContainText(
    'Import wizard sample case',
  )

  await wiz.back()
  await wiz.expectCurrentStep('map')
  await expect(titleMap).toHaveValue('title')
  await wiz.next()
  await expect(page.getByTestId(TestIds.importPreviewPanel)).toBeVisible({
    timeout: 30_000,
  })

  await wiz.next()
  await wiz.expectCurrentStep('confirm')
  await expect(page.getByTestId(TestIds.importConfirmSummary)).toBeVisible()
  await expect(page.getByTestId(TestIds.importConfirmSummary)).toContainText('1')

  await page.getByTestId(TestIds.importSubmitButton).click()
  await expect(page.getByTestId(TestIds.importSuccess)).toBeVisible({
    timeout: 30_000,
  })
})

test('viewer without import sees permission empty state not wizard', {
  tag: ['@VQA-437', '@VUE-299'],
  annotation: [
    { type: 'vulyk', description: 'VQA-437' },
    { type: 'vulyk', description: 'VUE-299' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const viewer = await createUserWithRole(
    request,
    admin.token,
    projectId,
    'viewer',
  )
  await loginAs(page, viewer.email, viewer.password)
  await selectProject(page, projectKey)

  await page.goto('/import')
  await expect(page.getByTestId(TestIds.importNoPermission)).toBeVisible({
    timeout: 30_000,
  })
  await expect(page.getByTestId(TestIds.importWizardSteps)).toHaveCount(0)
  await expect(page.getByTestId(TestIds.importPage)).toHaveCount(0)
  void loginAsAdmin
})
