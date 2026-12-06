import AxeBuilder from '@axe-core/playwright'
import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import {
  dismissPwaToasts,
  ensureAdminSession,
  loginAsAdmin,
} from '../fixtures/auth'
import { API_URL, uniqueKey } from '../fixtures/env'
import { ExecutionsPage } from '../pages/ExecutionsPage'

test.describe.configure({ mode: 'serial' })

let projectId = ''
let projectKey = ''
let adminToken = ''
let plannedOnlyKey = ''
let unplannedKey = ''
test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  adminToken = admin.token
  projectKey = uniqueKey('EX')

  const project = await request.post(`${API_URL}/api/v1/projects`, {
    headers: { Authorization: `Bearer ${adminToken}` },
    data: { key: projectKey, name: `Executions ${projectKey}` },
  })
  expect(project.ok()).toBeTruthy()
  const projectBody = await project.json()
  projectId = projectBody.id

  const caseRes = await request.post(
    `${API_URL}/api/v1/projects/${projectId}/cases`,
    {
      headers: { Authorization: `Bearer ${adminToken}` },
      data: {
        title: `${projectKey}-1 landing loads`,
        status: 'ready',
      },
    },
  )
  expect(caseRes.ok()).toBeTruthy()
  const caseDetail = await caseRes.json()
  const caseBody = caseDetail.case ?? caseDetail

  const plannedOnlyRes = await request.post(
    `${API_URL}/api/v1/projects/${projectId}/cases`,
    {
      headers: { Authorization: `Bearer ${adminToken}` },
      data: {
        title: `${projectKey}-2 planned only`,
        status: 'ready',
      },
    },
  )
  expect(plannedOnlyRes.ok()).toBeTruthy()
  const plannedOnlyBody = (await plannedOnlyRes.json()).case
  plannedOnlyKey = plannedOnlyBody.key as string

  const unplannedRes = await request.post(
    `${API_URL}/api/v1/projects/${projectId}/cases`,
    {
      headers: { Authorization: `Bearer ${adminToken}` },
      data: {
        title: `${projectKey}-3 unplanned run`,
        status: 'ready',
      },
    },
  )
  expect(unplannedRes.ok()).toBeTruthy()
  const unplannedBody = (await unplannedRes.json()).case
  unplannedKey = unplannedBody.key as string

  const campaign = await request.post(
    `${API_URL}/api/v1/projects/${projectId}/campaigns`,
    {
      headers: { Authorization: `Bearer ${adminToken}` },
      data: { name: 'Integration_Automation' },
    },
  )
  expect(campaign.ok()).toBeTruthy()
  const campaignBody = await campaign.json()

  const iteration = await request.post(
    `${API_URL}/api/v1/projects/${projectId}/campaigns/${campaignBody.id}/iterations`,
    {
      headers: { Authorization: `Bearer ${adminToken}` },
      data: {
        name: 'Daily - e2e',
        reference: 'Daily',
        mode: 'mixed',
        cadence: 'daily',
        case_ids: [caseBody.id, plannedOnlyBody.id],
      },
    },
  )
  expect(iteration.ok()).toBeTruthy()
  await iteration.json()

  const caseKey = caseBody.key as string
  const junit = `<?xml version="1.0"?>
<testsuite name="pw" tests="3" failures="1">
  <testcase classname="a.spec.ts" name="${caseKey} landing loads" time="1.2"/>
  <testcase classname="a.spec.ts" name="${unplannedKey} unplanned run" time="0.5"/>
  <testcase classname="a.spec.ts" name="orphan fail" time="0.3">
    <failure message="boom">stack</failure>
  </testcase>
</testsuite>`

  const ingest = await request.post(
    `${API_URL}/api/v1/projects/${projectId}/ingest`,
    {
      headers: { Authorization: `Bearer ${adminToken}` },
      data: {
        format: 'junit',
        content: junit,
        campaign: 'Integration_Automation',
        iteration: 'Daily - e2e',
        created_by_name: 'WALL-E-rror',
        environment: { runner: 'Playwright' },
        artifacts: [
          {
            kind: 'report',
            label: 'HTML',
            url: 'https://example.invalid/report',
          },
        ],
      },
    },
  )
  expect(ingest.ok()).toBeTruthy()
})

test('executions tree, dashboard, suites drawer', {
  tag: ['@VQA-261', '@VUE-38'], annotation: [{ type: 'vulyk', description: 'VQA-261' }, { type: 'vulyk', description: 'VUE-38' }],
}, async ({ page }) => {
  await loginAsAdmin(page)
  await dismissPwaToasts(page)

  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })

  const executions = new ExecutionsPage(page)
  await executions.open()
  await executions.selectIteration(/Daily - e2e/)
  await executions.expectDashboard()

  // Status tokens with labels
  await expect(page.locator('.status-pill').first()).toBeVisible()

  await executions.expectSuites()
  await expect(
    page.getByTestId(TestIds.automatedSuitesTable).getByText('WALL-E-rror'),
  ).toBeVisible()
  await expect(
    page.getByTestId(TestIds.iterationRunsManualHint),
  ).toBeVisible()
  await executions.openFirstSuiteDetails()
})

test(
  'iteration dashboard shows planned vs executed drift',
  {
    tag: ['@VQA-426', '@VUE-267'],
    annotation: [
      { type: 'vulyk', description: 'VQA-426' },
      { type: 'vulyk', description: 'VUE-267' },
    ],
  },
  async ({ page }) => {
    await loginAsAdmin(page)
    await dismissPwaToasts(page)

    const select = page.locator('.project-select')
    await expect
      .poll(async () => select.locator('option').count())
      .toBeGreaterThan(0)
    const options = await select.locator('option').allTextContents()
    const idx = options.findIndex((o) => o.includes(projectKey))
    if (idx >= 0) await select.selectOption({ index: idx })

    const executions = new ExecutionsPage(page)
    await executions.open()
    await executions.selectIteration(/Daily - e2e/)
    await executions.expectPlannedVsExecuted()

    await expect(
      page.getByTestId(TestIds.iterationPlannedNotExecutedItem).filter({
        hasText: plannedOnlyKey,
      }),
    ).toBeVisible()
    await expect(
      page.getByTestId(TestIds.iterationExecutedNotPlannedItem).filter({
        hasText: unplannedKey,
      }),
    ).toBeVisible()
    await expect(
      page.getByTestId(TestIds.iterationRunsManualHint),
    ).toBeVisible()

    const axe = await new AxeBuilder({ page })
      .include(`[data-testid="${TestIds.iterationPlannedVsExecuted}"]`)
      .withTags(['wcag2a', 'wcag2aa'])
      .disableRules(['color-contrast'])
      .analyze()
    const serious = axe.violations.filter(
      (v) => v.impact === 'critical' || v.impact === 'serious',
    )
    expect(
      serious,
      `axe serious/critical on planned vs executed: ${JSON.stringify(
        serious.map((v) => ({ id: v.id, nodes: v.nodes.length })),
      )}`,
    ).toEqual([])
  },
)

test(
  'executions campaigns tree keeps long names on one line with tooltip',
  {
    tag: ['@VQA-388', '@VUE-254'],
    annotation: [
      { type: 'vulyk', description: 'VQA-388' },
      { type: 'vulyk', description: 'VUE-254' },
    ],
  },
  async ({ page, request }) => {
    const longName =
      'Very Long Campaign Name That Should Ellipsize In The Tree Column'
    const campaign = await request.post(
      `${API_URL}/api/v1/projects/${projectId}/campaigns`,
      {
        headers: { Authorization: `Bearer ${adminToken}` },
        data: { name: longName },
      },
    )
    expect(campaign.ok()).toBeTruthy()
    const campaignBody = await campaign.json()
    const iteration = await request.post(
      `${API_URL}/api/v1/projects/${projectId}/campaigns/${campaignBody.id}/iterations`,
      {
        headers: { Authorization: `Bearer ${adminToken}` },
        data: {
          name: 'Layout check iteration',
          reference: 'Layout',
          mode: 'automated',
          cadence: 'daily',
          case_ids: [],
        },
      },
    )
    expect(iteration.ok()).toBeTruthy()

    await loginAsAdmin(page)
    await dismissPwaToasts(page)
    const select = page.locator('.project-select')
    await expect
      .poll(async () => select.locator('option').count())
      .toBeGreaterThan(0)
    const options = await select.locator('option').allTextContents()
    const idx = options.findIndex((o) => o.includes(projectKey))
    if (idx >= 0) await select.selectOption({ index: idx })

    const executions = new ExecutionsPage(page)
    await executions.open()

    for (const width of [1440, 1280, 390] as const) {
      await page.setViewportSize({
        width,
        height: width === 390 ? 844 : 900,
      })
      const tree = page.getByTestId(TestIds.executionsTree)
      await expect(tree).toBeVisible()
      const name = tree.locator('.exec-tree-name', { hasText: longName })
      await expect(name).toBeVisible()
      await expect(name).toHaveAttribute('title', longName)
      const box = await name.boundingBox()
      expect(box).toBeTruthy()
      // Single-line row: name height stays near one line of text.
      expect(box!.height).toBeLessThanOrEqual(28)
      if (width >= 1280) {
        const treeBox = await tree.boundingBox()
        expect(treeBox).toBeTruthy()
        expect(treeBox!.width).toBeGreaterThanOrEqual(240)
      }
    }
  },
)

test('case executions tab shows history sparkline', {
  tag: ['@VQA-262', '@VUE-37'], annotation: [{ type: 'vulyk', description: 'VQA-262' }, { type: 'vulyk', description: 'VUE-37' }],
}, async ({ page, request }) => {
  await loginAsAdmin(page)
  await dismissPwaToasts(page)

  const cases = await request.get(
    `${API_URL}/api/v1/projects/${projectId}/cases?limit=5`,
    { headers: { Authorization: `Bearer ${adminToken}` } },
  )
  const body = await cases.json()
  const caseId = body.items?.[0]?.id ?? body[0]?.id
  expect(caseId).toBeTruthy()

  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })

  await page.goto(`/cases/${caseId}`)
  await page.getByTestId(TestIds.caseDetailTabExecutions).click()
  await expect(page.locator('.exec-sparkline')).toBeVisible({
    timeout: 20_000,
  })
  // Prefer test id: global /Pass rate/i matches leftover project names
  // (e.g. "Pass rate …" from ui-layout-polish).
  await expect(
    page.getByTestId(TestIds.caseDetailExecutionsPassRate),
  ).toBeVisible()
})
