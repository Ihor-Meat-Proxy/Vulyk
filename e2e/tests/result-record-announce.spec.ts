/**
 * #589 — after recording a result, focus returns to the case row and a polite
 * live region announces e.g. "KC-010 marked Passed".
 */
import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import {
  createCase,
  createProject,
  createRun,
  createSuite,
} from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'

test('recording Passed returns focus to case row and announces status', {
  tag: ['@VQA-418', '@VUE-284'],
  annotation: [
    { type: 'vulyk', description: 'VQA-418' },
    { type: 'vulyk', description: 'VUE-284' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('ANN')
  const project = await createProject(request, admin.token, {
    key,
    name: `Result announce ${key}`,
  })
  const suite = await createSuite(request, admin.token, project.id, 'Smoke')
  const created = await createCase(request, admin.token, project.id, {
    title: `Announce case ${key}`,
    suite_id: suite.id,
  })
  const caseKey = created.case.key
  const run = await createRun(request, admin.token, project.id, {
    name: `Announce run ${key}`,
    start: true,
    include_all_cases: true,
  })

  await loginAsAdmin(page)
  await page.goto(`/runs/${run.run.id}`)
  await expect(page.getByTestId(TestIds.runDetailPanel)).toBeVisible({
    timeout: 30_000,
  })

  // Desktop table is the default viewport; the mobile list is display:none.
  const caseRow = page.locator(
    `.run-table-desktop [data-testid="${TestIds.runDetailCaseRow}"][data-entity-key="${caseKey}"]`,
  )
  await expect(caseRow).toBeVisible({ timeout: 20_000 })
  await caseRow.click()

  const passBtn = page.getByTestId(TestIds.executionPassButton)
  await expect(passBtn).toBeVisible({ timeout: 20_000 })
  await passBtn.click()

  const announce = page.getByTestId(TestIds.runDetailResultAnnounce)
  await expect(announce).toHaveAttribute('aria-live', 'polite')
  await expect(announce).toHaveAttribute('role', 'status')
  await expect(announce).toHaveText(`${caseKey} marked Passed`, {
    timeout: 20_000,
  })

  await expect(caseRow).toBeFocused({ timeout: 10_000 })
})
