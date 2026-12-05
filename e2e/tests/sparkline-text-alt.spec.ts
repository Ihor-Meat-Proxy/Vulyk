/**
 * #534 — Case-detail sparklines expose a text alternative for AT.
 */
import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { apiJson, createCase, createProject, createRun } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'

test.describe('Sparkline text alternative (#534)', () => {
  test.beforeEach(async ({ request }) => {
    await ensureAdminSession(request)
  })

  test('case detail sparkline exposes sr-only summary', {
    tag: ['@VQA-407', '@VUE-273'],
    annotation: [
      { type: 'vulyk', description: 'VQA-407' },
      { type: 'vulyk', description: 'VUE-273' },
    ],
  }, async ({ page, request }) => {
    const admin = await ensureAdminSession(request)
    const key = uniqueKey('SPK')
    const project = await createProject(request, admin.token, {
      key,
      name: `Sparkline ${key}`,
    })
    const created = await createCase(request, admin.token, project.id, {
      title: `Spark case ${key}`,
    })
    const caseId = created.case.id

    const run1 = await createRun(request, admin.token, project.id, {
      name: `Spark run ${key}`,
      include_all_cases: true,
      start: true,
    })
    await apiJson(
      request,
      'POST',
      `/api/v1/projects/${project.id}/runs/${run1.run.id}/results`,
      {
        token: admin.token,
        data: {
          results: [{ case_id: caseId, status: 'passed', message: 'ok' }],
        },
      },
    )

    const run2 = await createRun(request, admin.token, project.id, {
      name: `Spark run 2 ${key}`,
      include_all_cases: true,
      start: true,
    })
    await apiJson(
      request,
      'POST',
      `/api/v1/projects/${project.id}/runs/${run2.run.id}/results`,
      {
        token: admin.token,
        data: {
          results: [{ case_id: caseId, status: 'failed', message: 'boom' }],
        },
      },
    )

    await loginAsAdmin(page)
    const select = page.locator('.project-select')
    await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
    const options = await select.locator('option').allTextContents()
    const idx = options.findIndex((o) => o.includes(key))
    if (idx >= 0) await select.selectOption({ index: idx })

    await page.goto(`/cases/${caseId}`)
    await expect(page.getByTestId(TestIds.caseDetailPage)).toBeVisible({
      timeout: 30_000,
    })
    await page.getByTestId(TestIds.caseDetailTabExecutions).click()

    const spark = page.getByTestId(TestIds.caseDetailSparkline)
    await expect(spark).toBeVisible({ timeout: 20_000 })
    await expect(spark.locator('svg')).toHaveAttribute('aria-hidden', 'true')
    const sr = spark.locator('.sr-only')
    await expect(sr).toBeAttached()
    await expect(sr).toContainText(/\d+/)
    await expect(sr).toContainText(
      /passed|пройшло|réussis|aprobados|bestanden/i,
    )
  })
})
