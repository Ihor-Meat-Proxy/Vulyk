/**
 * UI wall-clock budgets for a ~12k-case PERF seed (F-J3 / #546).
 *
 * Always asserts the budget contract file.
 * Full measurement (list open / filter / 5k-fail report) runs when
 * PERF_UI_BUDGET=1 and DATABASE_URL is set (SQL seed). CI wires this as an
 * advisory step so variance cannot block merges.
 */
import { expect, test } from '@playwright/test'
import { execFileSync } from 'node:child_process'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { createProject, createRun } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { TestIds } from '../../frontend/src/testing/testIds'

const ROOT = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  '../..',
)
const BUDGETS_PATH = path.join(ROOT, 'scripts/ui-perf-budgets.json')

type BudgetsFile = {
  seed_cases: number
  fail_results: number
  metrics: Record<string, { baseline_ms: number; budget_ms: number }>
}

function loadBudgets(): BudgetsFile {
  return JSON.parse(readFileSync(BUDGETS_PATH, 'utf8')) as BudgetsFile
}

function sqlSeed(projectId: string, caseCount: number, failCount: number, runId: string) {
  const databaseUrl = process.env.DATABASE_URL
  if (!databaseUrl) {
    throw new Error('DATABASE_URL required for PERF_UI_BUDGET seed')
  }
  const sql = `
INSERT INTO test_cases (project_id, key, title, description, precondition, priority, status)
SELECT
  '${projectId}'::uuid,
  'PERF-' || lpad(g::text, 6, '0'),
  'Perf case ' || g::text,
  'ui-perf',
  '',
  'medium',
  'ready'
FROM generate_series(1, ${caseCount}) AS g
ON CONFLICT (project_id, key) DO NOTHING;

INSERT INTO test_results (run_id, case_id, status, message, source)
SELECT
  '${runId}'::uuid,
  tc.id,
  'Failed',
  'ui-perf fail',
  'ci'
FROM test_cases tc
WHERE tc.project_id = '${projectId}'::uuid
  AND tc.key LIKE 'PERF-%'
ORDER BY tc.key
LIMIT ${failCount};
`
  execFileSync('psql', [databaseUrl, '-v', 'ON_ERROR_STOP=1', '-c', sql], {
    stdio: 'inherit',
  })
}

test('UI perf budget contract is recorded', {
  tag: ['@VQA-401', '@VUE-267'],
  annotation: [
    { type: 'vulyk', description: 'VQA-401' },
    { type: 'vulyk', description: 'VUE-267' },
  ],
}, async () => {
  const budgets = loadBudgets()
  expect(budgets.seed_cases).toBeGreaterThanOrEqual(10000)
  expect(budgets.fail_results).toBeGreaterThanOrEqual(5000)
  for (const key of [
    'cases_list_open_ms',
    'cases_filter_ms',
    'run_report_5k_fail_ms',
  ] as const) {
    const m = budgets.metrics[key]
    expect(m, key).toBeTruthy()
    expect(m.budget_ms).toBeGreaterThanOrEqual(m.baseline_ms)
  }
})

test('UI list/filter/report timings stay within budgets on ~12k seed', {
  tag: ['@VQA-401', '@VUE-267'],
  annotation: [
    { type: 'vulyk', description: 'VQA-401' },
    { type: 'vulyk', description: 'VUE-267' },
  ],
}, async ({ page, request }) => {
  test.skip(
    process.env.PERF_UI_BUDGET !== '1',
    'Set PERF_UI_BUDGET=1 (and DATABASE_URL) to measure UI budgets',
  )
  test.skip(!process.env.DATABASE_URL, 'DATABASE_URL required for SQL seed')

  const budgets = loadBudgets()
  const admin = await ensureAdminSession(request)
  const projectKey = uniqueKey('UIP')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `UI perf ${projectKey}`,
    description: 'F-J3 timing seed',
  })

  const run = await createRun(request, admin.token, project.id, {
    name: 'UI perf 5k fails',
    source: 'ci',
    start: true,
    include_all_cases: false,
  })

  sqlSeed(
    project.id,
    budgets.seed_cases,
    budgets.fail_results,
    run.run.id,
  )

  await loginAsAdmin(page)
  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })

  const t0 = Date.now()
  await page.goto('/cases')
  await expect(page.getByTestId(TestIds.caseListCount)).toBeVisible({
    timeout: 60_000,
  })
  await expect
    .poll(async () => page.getByTestId(TestIds.caseListCount).innerText())
    .toMatch(/12[, ]?000|12000/)
  const casesListOpenMs = Date.now() - t0

  const search = page.getByTestId(TestIds.caseListSearchInput)
  const tFilter = Date.now()
  await search.fill('Perf case 5000')
  await expect
    .poll(async () => page.getByTestId(TestIds.caseListCount).innerText(), {
      timeout: 60_000,
    })
    .toMatch(/[1-9]/)
  const casesFilterMs = Date.now() - tFilter

  const tReport = Date.now()
  await page.goto(`/reports/runs/${run.run.id}`)
  await expect(page.getByTestId(TestIds.reportsRunPage)).toBeVisible({
    timeout: 60_000,
  })
  await expect(page.getByTestId(TestIds.runReportOverview)).toBeVisible({
    timeout: 60_000,
  })
  const runReport5kFailMs = Date.now() - tReport

  const timings = {
    cases_list_open_ms: casesListOpenMs,
    cases_filter_ms: casesFilterMs,
    run_report_5k_fail_ms: runReport5kFailMs,
  }
  // Workspace path (not os temp) so scanners do not flag a predictable /tmp file.
  const outPath =
    process.env.PERF_UI_TIMINGS_JSON ||
    path.join(ROOT, 'e2e/test-results/ui-perf-timings.json')
  mkdirSync(path.dirname(outPath), { recursive: true })
  writeFileSync(outPath, JSON.stringify(timings, null, 2))
  // eslint-disable-next-line no-console -- measurement attachment for operators
  console.log(`UI perf timings → ${outPath}`, timings)

  expect(
    casesListOpenMs,
    `cases_list_open_ms ${casesListOpenMs} > ${budgets.metrics.cases_list_open_ms.budget_ms}`,
  ).toBeLessThanOrEqual(budgets.metrics.cases_list_open_ms.budget_ms)
  expect(
    casesFilterMs,
    `cases_filter_ms ${casesFilterMs} > ${budgets.metrics.cases_filter_ms.budget_ms}`,
  ).toBeLessThanOrEqual(budgets.metrics.cases_filter_ms.budget_ms)
  expect(
    runReport5kFailMs,
    `run_report_5k_fail_ms ${runReport5kFailMs} > ${budgets.metrics.run_report_5k_fail_ms.budget_ms}`,
  ).toBeLessThanOrEqual(budgets.metrics.run_report_5k_fail_ms.budget_ms)
})
