/**
 * #525 — group run report by error signature + bulk classify.
 */
import AxeBuilder from '@axe-core/playwright'
import { expect, test, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import {
  apiJson,
  createCase,
  createProject,
  createRun,
  createSuite,
} from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'

test.describe.configure({ mode: 'serial' })

let projectId = ''
let projectKey = ''
let runId = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('ES')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Err sig ${projectKey}`,
  })
  projectId = project.id
  const suite = await createSuite(request, admin.token, projectId, 'Pay')

  const titles = ['SameA', 'SameB', 'Other']
  const caseIds: string[] = []
  for (let i = 0; i < titles.length; i++) {
    const created = await createCase(request, admin.token, projectId, {
      title: titles[i],
      suite_id: suite.id,
      status: 'ready',
      steps: [{ action: 'act', expected_result: 'ok' }],
    })
    caseIds.push(created.case.id)
  }

  const run = await createRun(request, admin.token, projectId, {
    name: `Sig ${projectKey}`,
    source: 'ci',
    include_all_cases: true,
    start: true,
  })
  runId = run.run.id

  const shared =
    'NullPointer at 2024-01-02T03:04:05.678Z id=aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee'
  await apiJson(request, 'POST', `/api/v1/runs/${runId}/results:bulk`, {
    token: admin.token,
    data: {
      results: [
        { case_id: caseIds[0], status: 'Failed', message: shared },
        {
          case_id: caseIds[1],
          status: 'Failed',
          message: shared.replace(
            'aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee',
            '11111111-2222-3333-4444-555555555555',
          ),
        },
        {
          case_id: caseIds[2],
          status: 'Failed',
          message: 'Timeout waiting for selector',
        },
      ],
    },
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

test('run report groups by error signature and bulk classifies', {
  tag: ['@VQA-424', '@VUE-291'],
  annotation: [
    { type: 'vulyk', description: 'VQA-424' },
    { type: 'vulyk', description: 'VUE-291' },
  ],
}, async ({ page }) => {
  await loginAsAdmin(page)
  await selectProject(page)

  await page.goto(`/reports/runs/${runId}?group_by=error_signature`)
  await expect(page.getByTestId(TestIds.reportsRunGroups)).toBeVisible({
    timeout: 60_000,
  })
  await expect(
    page.getByTestId(TestIds.reportsRunGroupErrorSignature),
  ).toHaveClass(/active/)

  const rows = page.getByTestId(TestIds.reportsRunGroupRow)
  await expect(rows).toHaveCount(2, { timeout: 30_000 })

  const twin = rows.filter({ hasText: /NullPointer/i }).first()
  await twin.click()
  const members = page.getByTestId(TestIds.reportsRunGroupMembers)
  await expect(members).toBeVisible()
  await expect(members.getByTestId(TestIds.reportsRunGroupMember)).toHaveCount(
    2,
  )

  const catSelect = page.getByTestId(TestIds.reportsRunGroupClassifyCategory)
  const optionLabels = await catSelect.locator('option').allTextContents()
  const target =
    optionLabels.find((o) => /timeout/i.test(o)) ??
    optionLabels.find((o) => o.trim().length > 0) ??
    'Timeout'
  await catSelect.selectOption({ label: target })
  await page.getByTestId(TestIds.reportsRunGroupClassify).click()
  await expect(page.getByTestId(TestIds.confirmDialogConfirm)).toBeVisible()
  await page.getByTestId(TestIds.confirmDialogConfirm).click()

  await expect(
    page
      .getByTestId(TestIds.runReportCategoryChip)
      .filter({ hasText: `${target} (` }),
  ).toBeVisible({ timeout: 30_000 })

  await page.goto('/runs')
  await page.goto(`/reports/runs/${runId}?group_by=error_signature`)
  await expect(page.getByTestId(TestIds.reportsRunGroups)).toBeVisible({
    timeout: 60_000,
  })
  await expect(
    page.getByTestId(TestIds.reportsRunGroupErrorSignature),
  ).toHaveClass(/active/)
  await expect(page.getByTestId(TestIds.reportsRunGroupRow)).toHaveCount(2)

  await expectNoSeriousAxe(page, 'error-signature groups')
})
