import { expect, test } from '@playwright/test'
import {
  apiJson,
  createCase,
  createProject,
  createRun,
  createSuite,
} from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { TestIds } from '../../frontend/src/testing/testIds'

test.describe.configure({ mode: 'serial' })

let projectId = ''
let projectKey = ''
let mixedRunId = ''
let passRunId = ''
let caseIds: string[] = []

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('FC')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Fail cats ${projectKey}`,
  })
  projectId = project.id
  const suite = await createSuite(request, admin.token, projectId, 'Pay')

  const titles = ['TimeoutA', 'AssertA', 'AssertB', 'InfraA', 'ProductA']
  caseIds = []
  for (let i = 0; i < titles.length; i++) {
    const created = await createCase(request, admin.token, projectId, {
      key: `${projectKey}-${i + 1}`,
      title: titles[i],
      suite_id: suite.id,
      priority: 'medium',
      status: 'ready',
      steps: [{ action: 'act', expected_result: 'ok' }],
    })
    caseIds.push(created.case.id)
  }

  // Earlier rule shadows Assertion → CustomAssert for Expected* messages.
  await apiJson(
    request,
    'PUT',
    `/api/v1/projects/${projectId}/reports/category-rules`,
    {
      token: admin.token,
      data: {
        rules: [
          {
            name: 'CustomAssert',
            matchedStatuses: ['Failed'],
            messageRegex: '(?is).*Expected.*',
            flaky: null,
          },
        ],
      },
    },
  )

  const mixed = await createRun(request, admin.token, projectId, {
    name: `Mixed ${projectKey}`,
    source: 'ci',
    include_all_cases: true,
    start: true,
  })
  mixedRunId = mixed.run.id

  const sharedMsg =
    'NullPointer at 2024-01-02T03:04:05.678Z id=aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee'
  await apiJson(request, 'POST', `/api/v1/runs/${mixedRunId}/results:bulk`, {
    token: admin.token,
    data: {
      results: [
        {
          case_id: caseIds[0],
          status: 'Failed',
          message: 'Timeout waiting for selector',
        },
        {
          case_id: caseIds[1],
          status: 'Failed',
          message: 'Expected true to be false',
        },
        {
          case_id: caseIds[2],
          status: 'Failed',
          message: sharedMsg,
        },
        {
          case_id: caseIds[3],
          status: 'Failed',
          message: sharedMsg.replace(
            'aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee',
            '11111111-2222-3333-4444-555555555555',
          ),
        },
        {
          case_id: caseIds[4],
          status: 'Broken',
          message: 'suite setup exploded',
        },
      ],
    },
  })

  const pass = await createRun(request, admin.token, projectId, {
    name: `Pass ${projectKey}`,
    source: 'ci',
    include_all_cases: true,
    start: true,
  })
  passRunId = pass.run.id
  await apiJson(request, 'POST', `/api/v1/runs/${passRunId}/results:bulk`, {
    token: admin.token,
    data: {
      results: caseIds.map((id) => ({
        case_id: id,
        status: 'Passed',
        message: 'ok',
      })),
    },
  })
})

async function selectProject(page: import('@playwright/test').Page) {
  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
}

test('run report categories filter and cluster', {
  tag: ['@VQA-394', '@VUE-260'],
  annotation: [
    { type: 'vulyk', description: 'VQA-394' },
    { type: 'vulyk', description: 'VUE-260' },
  ],
}, async ({ page }) => {
  await loginAsAdmin(page)
  await selectProject(page)

  await page.goto('/reports')
  await expect(page.getByTestId(TestIds.reportsCategories)).toBeVisible()
  await expect(page.getByTestId(TestIds.reportsCategoriesItem).first()).toBeVisible()

  await page.goto(`/reports/runs/${mixedRunId}`)
  await expect(page.getByTestId(TestIds.runReportCategories)).toBeVisible()
  // Wait until chips mount (section can render before the fetch settles).
  await expect(page.getByTestId(TestIds.runReportCategoryChip).first()).toBeVisible()
  await expect(page.getByTestId(TestIds.runReportCategoryNode).first()).toBeVisible()
  const chipCount = await page.getByTestId(TestIds.runReportCategoryChip).count()
  await expect(page.getByTestId(TestIds.runReportCategoryNode)).toHaveCount(
    chipCount - 1,
  )

  // Shadowed Assertion → CustomAssert; Broken → Test defects (default).
  await expect(page.getByTestId(TestIds.runReportCategories)).toContainText(
    'CustomAssert',
  )
  await expect(page.getByTestId(TestIds.runReportCategories)).toContainText(
    'Test defects',
  )

  const chips = page.getByTestId(TestIds.runReportCategoryChip)
  await chips.filter({ hasText: 'CustomAssert' }).click()
  await expect(page.getByTestId(TestIds.runReportCategoryNode)).toHaveCount(1)
  await expect(page.getByTestId(TestIds.runReportCategoryNode)).toContainText(
    'CustomAssert',
  )

  // Twin NullPointer failures share a signature under Product defects.
  await chips.filter({ hasText: 'Product defects' }).click()
  await expect(page.getByTestId(TestIds.runReportCategoryNode)).toHaveCount(1)
  const twinMsg = page
    .getByTestId(TestIds.runReportCategoryNode)
    .locator('.category-messages > li')
    .filter({ has: page.locator('.category-results > li:nth-child(2)') })
  await twinMsg.getByTestId(TestIds.runReportCategoryClusterBtn).click()
  await expect(page.getByTestId(TestIds.runReportCategoryCluster)).toBeVisible()
  await expect(
    page.getByTestId(TestIds.runReportCategoryClusterItem),
  ).toHaveCount(2)

  await page.goto(`/reports/runs/${passRunId}`)
  await expect(page.getByTestId(TestIds.runReportCategoriesEmpty)).toBeVisible()
})
