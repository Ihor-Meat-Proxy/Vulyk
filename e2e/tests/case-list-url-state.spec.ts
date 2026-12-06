/**
 * #523 — case-list search/filters/sort/suite live in the URL (share + reload).
 */
import AxeBuilder from '@axe-core/playwright'
import { expect, test, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import {
  createCase,
  createProject,
  createSuite,
} from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { CasesPage } from '../pages/CasesPage'

test.describe.configure({ mode: 'serial' })

let projectKey = ''
let projectId = ''
let suiteId = ''
let suiteName = 'UrlFolder'
let matchTitle = ''
let otherTitle = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('CU')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Case URL ${projectKey}`,
  })
  projectId = project.id
  const suite = await createSuite(request, admin.token, projectId, suiteName)
  suiteId = suite.id
  matchTitle = `UrlMatch ${projectKey}`
  otherTitle = `UrlOther ${projectKey}`
  await createCase(request, admin.token, projectId, {
    title: matchTitle,
    suite_id: suiteId,
    status: 'ready',
  })
  await createCase(request, admin.token, projectId, {
    title: otherTitle,
    suite_id: suiteId,
    status: 'draft',
  })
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

async function expectNoSeriousAxe(page: Page, label: string) {
  const results = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa'])
    .disableRules(['color-contrast'])
    .analyze()
  const serious = results.violations.filter(
    (v) => v.impact === 'critical' || v.impact === 'serious',
  )
  expect(
    serious,
    `axe serious/critical on ${label}: ${JSON.stringify(
      serious.map((v) => ({
        id: v.id,
        impact: v.impact,
        nodes: v.nodes.length,
        help: v.help,
      })),
    )}`,
  ).toEqual([])
}

test('case-list filters, sort, and suite restore from URL', {
  tag: ['@VQA-440', '@VUE-302'],
  annotation: [
    { type: 'vulyk', description: 'VQA-440' },
    { type: 'vulyk', description: 'VUE-302' },
  ],
}, async ({ page }) => {
  await loginAsAdmin(page)
  await selectProject(page)

  const cases = new CasesPage(page)
  await cases.open()
  await expect(page.getByTestId(TestIds.caseListPanel)).toBeVisible({
    timeout: 30_000,
  })

  await cases.selectFolder(suiteName)
  await expect
    .poll(() => new URL(page.url()).searchParams.get('suite'))
    .toBe(suiteId)

  await cases.search('UrlMatch')
  await expect
    .poll(() => new URL(page.url()).searchParams.get('suite'))
    .toBe(suiteId)
  await cases.filterStatus('ready')
  await expect
    .poll(() => new URL(page.url()).searchParams.get('suite'))
    .toBe(suiteId)
  await cases.sortByColumn('title')

  await expect
    .poll(() => {
      const p = new URL(page.url()).searchParams
      return `${p.get('q')}|${p.get('status')}|${p.get('sort')}|${p.get('order')}|${p.get('suite')}`
    })
    .toBe(`UrlMatch|ready|title|asc|${suiteId}`)

  await expect(page.getByTestId(TestIds.caseListSearchInput)).toHaveValue(
    'UrlMatch',
  )
  await expect(page.getByTestId(TestIds.caseListStatusFilter)).toHaveValue(
    'ready',
  )
  await expect(
    page.getByTestId(TestIds.caseRowTitle).filter({ hasText: matchTitle }),
  ).toBeVisible({ timeout: 20_000 })
  await expect(
    page.getByTestId(TestIds.caseRowTitle).filter({ hasText: otherTitle }),
  ).toHaveCount(0)

  const sharedUrl = page.url()

  await page.goto('/runs')
  await expect(page.getByTestId(TestIds.runsPage)).toBeVisible({
    timeout: 30_000,
  })

  await page.goto(sharedUrl)
  await expect(page.getByTestId(TestIds.caseListPanel)).toBeVisible({
    timeout: 30_000,
  })

  const restored = new URL(page.url()).searchParams
  expect(restored.get('q')).toBe('UrlMatch')
  expect(restored.get('status')).toBe('ready')
  expect(restored.get('sort')).toBe('title')
  expect(restored.get('order')).toBe('asc')
  expect(restored.get('suite')).toBe(suiteId)

  await expect(page.getByTestId(TestIds.caseListSearchInput)).toHaveValue(
    'UrlMatch',
  )
  await expect(page.getByTestId(TestIds.caseListStatusFilter)).toHaveValue(
    'ready',
  )
  await expect(
    page
      .getByTestId(TestIds.folderNode)
      .filter({ hasText: suiteName })
      .first(),
  ).toHaveAttribute('aria-selected', 'true')
  await expect(
    page.getByTestId(TestIds.caseRowTitle).filter({ hasText: matchTitle }),
  ).toBeVisible({ timeout: 20_000 })
  await expect(
    page.getByTestId(TestIds.caseRowTitle).filter({ hasText: otherTitle }),
  ).toHaveCount(0)

  await expectNoSeriousAxe(page, 'case-list URL restore')
})
