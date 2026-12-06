import { expect, test } from '@playwright/test'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { TestIds } from '../../frontend/src/testing/testIds'
import {
  createApiToken,
  createCase,
  createProject,
  createRun,
  createSuite,
} from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { API_URL, uniqueKey } from '../fixtures/env'
import { ReportsPage } from '../pages/ReportsPage'
import { RunsPage } from '../pages/RunsPage'

const __dirname = path.dirname(fileURLToPath(import.meta.url))
const fixtures = path.join(__dirname, '..', 'fixtures')

test.describe.configure({ mode: 'serial' })

let projectId = ''
let projectKey = ''
let adminToken = ''
let runId = ''
let runName = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  adminToken = admin.token
  projectKey = uniqueKey('IR')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Import ${projectKey}`,
  })
  projectId = project.id
  await createSuite(request, admin.token, projectId, 'ImportSuite')
  await createCase(request, admin.token, projectId, {
    key: `${projectKey}-1`,
    title: `Seed ${projectKey}`,
    priority: 'medium',
    status: 'ready',
    steps: [{ action: 'x', expected_result: 'y' }],
  })
  runName = `JUnit ${projectKey}`
  const run = await createRun(request, admin.token, projectId, {
    name: runName,
    start: true,
    include_all_cases: true,
  })
  runId = run.run.id
})

test('JUnit upload via API token', {
  tag: ['@VQA-271', '@VUE-48'], annotation: [{ type: 'vulyk', description: 'VQA-271' }, { type: 'vulyk', description: 'VUE-48' }],
}, async ({ request }) => {
  const token = await createApiToken(
    request,
    adminToken,
    `e2e-junit-${projectKey}`,
    {
      projectId,
      permissions: ['view_project', 'upload_results', 'execute_runs'],
    },
  )
  const xml = fs.readFileSync(path.join(fixtures, 'sample-junit.xml'), 'utf8')
  const res = await request.post(`${API_URL}/api/v1/runs/${runId}/ingest`, {
    headers: {
      Authorization: `Bearer ${token.secret}`,
      'Content-Type': 'application/json',
    },
    data: { format: 'junit', content: xml, source: 'e2e-api-token' },
  })
  expect(res.ok(), await res.text()).toBeTruthy()
  const body = await res.json()
  expect(body.parsed).toBeGreaterThan(0)
})

test('import TestLink, Xray, Squash TM samples', {
  tag: ['@VQA-272', '@VUE-47'], annotation: [{ type: 'vulyk', description: 'VQA-272' }, { type: 'vulyk', description: 'VUE-47' }],
}, async ({ page }) => {
  await loginAsAdmin(page)
  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })

  const nav = page.getByTestId(TestIds.primaryNav)
  await nav.getByRole('link', { name: /Import|Імпорт|Importer|Importar/i }).click()
  await expect(page.getByTestId(TestIds.importPage)).toBeVisible()

  async function restartWizard() {
    // After success the nav stays on Import; reload to reset wizard state.
    await page.getByTestId(TestIds.navLinkImport).click()
    await expect(page.getByTestId(TestIds.importPage)).toBeVisible()
    if (await page.getByTestId(TestIds.importSuccess).isVisible().catch(() => false)) {
      await page.reload()
      await expect(page.getByTestId(TestIds.importPage)).toBeVisible()
    }
  }

  /** Caller is on the upload step with file/content already set. */
  async function walkToConfirm() {
    await page.getByTestId(TestIds.importWizardNext).click() // → map
    await page.getByTestId(TestIds.importWizardNext).click() // → preview (dry-run)
    await expect(page.getByTestId(TestIds.importPreviewPanel)).toBeVisible({
      timeout: 30_000,
    })
    await page.getByTestId(TestIds.importWizardNext).click() // → confirm
  }

  async function importWith(
    importerLabel: string,
    format: string,
    content: string,
  ) {
    await restartWizard()
    await page.getByTestId(TestIds.importImporterSelect).selectOption({
      label: importerLabel,
    })
    await page.getByTestId(TestIds.importFormatSelect).selectOption(format)
    await page.getByTestId(TestIds.importWizardNext).click()
    await page.getByTestId(TestIds.importFileInput).fill(content)
    await walkToConfirm()
    await page.getByTestId(TestIds.importSubmitButton).click()
    await expect(page.getByTestId(TestIds.importSuccess)).toBeVisible({
      timeout: 30_000,
    })
  }

  await importWith(
    'TestLink',
    'xml',
    fs.readFileSync(path.join(fixtures, 'testlink-sample.xml'), 'utf8'),
  )
  await importWith(
    'Jira Xray',
    'json',
    fs.readFileSync(path.join(fixtures, 'xray-sample.json'), 'utf8'),
  )

  // Squash is binary XLSX — use the Import page file drop zone.
  await restartWizard()
  await page.getByTestId(TestIds.importImporterSelect).selectOption({
    label: 'Squash TM',
  })
  await page.getByTestId(TestIds.importFormatSelect).selectOption('xlsx')
  await page.getByTestId(TestIds.importWizardNext).click()
  await page
    .getByTestId(TestIds.importUploadInput)
    .setInputFiles(path.join(fixtures, 'squash-sample.xlsx'))
  await expect(page.getByTestId(TestIds.importFileName)).toContainText(
    'squash-sample.xlsx',
  )
  await walkToConfirm()
  await page.getByTestId(TestIds.importSubmitButton).click()
  await expect(page.getByTestId(TestIds.importSuccess)).toBeVisible({
    timeout: 30_000,
  })
})

test('requirements can be created', {
  tag: ['@VQA-273', '@VUE-50'], annotation: [{ type: 'vulyk', description: 'VQA-273' }, { type: 'vulyk', description: 'VUE-50' }],
}, async ({ page }) => {
  await loginAsAdmin(page)
  const select = page.locator('.project-select')
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })

  await page
    .getByTestId(TestIds.primaryNav)
    .getByRole('link', { name: /Requirements|Вимоги/i })
    .click()
  await expect(page.getByRole('heading', { name: 'Requirements' })).toBeVisible()
  const title = `Req ${projectKey}`
  await page.getByLabel('Requirement title').fill(title)
  await page.getByRole('button', { name: 'Add' }).click()
  await expect(page.getByText(title)).toBeVisible({ timeout: 20_000 })
})

test('reports page and CSV export', {
  tag: ['@VQA-274', '@VUE-49'], annotation: [{ type: 'vulyk', description: 'VQA-274' }, { type: 'vulyk', description: 'VUE-49' }],
}, async ({ page }) => {
  await loginAsAdmin(page)
  const select = page.getByTestId(TestIds.headerProjectSelect)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })

  // Also upload via UI path once for smoke continuity
  const runs = new RunsPage(page)
  await runs.uploadJunit(runName, path.join(fixtures, 'sample-junit.xml')).catch(
    () => undefined,
  )

  const reports = new ReportsPage(page)
  await reports.open()
  await reports.expectKpis()
  await reports.exportCsv()
})
