/**
 * #592 — case title heading is key + title only; copy controls sit beside it.
 */
import AxeBuilder from '@axe-core/playwright'
import { expect, test, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createCase, createProject, createSuite } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'

async function selectProject(page: Page, projectKey: string) {
  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  expect(idx, `project ${projectKey} in ${options.join('|')}`).toBeGreaterThanOrEqual(0)
  await select.selectOption({ index: idx })
}

test('case heading accessible name is key and title without copy buttons', {
  tag: ['@VQA-423', '@VUE-289'],
  annotation: [
    { type: 'vulyk', description: 'VQA-423' },
    { type: 'vulyk', description: 'VUE-289' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('HDG')
  const title = `Submit city open-air event permit ${key}`
  const project = await createProject(request, admin.token, {
    key,
    name: `Heading a11y ${key}`,
  })
  const suite = await createSuite(
    request,
    admin.token,
    project.id,
    `Suite ${key}`,
  )
  const created = await createCase(request, admin.token, project.id, {
    title,
    suite_id: suite.id,
  })
  const caseKey = created.case.key

  await loginAsAdmin(page)
  await selectProject(page, key)
  await page.goto(`/cases/${caseKey}`)
  await expect(page.getByTestId(TestIds.caseDetailPage)).toBeVisible({
    timeout: 30_000,
  })

  const heading = page.getByTestId(TestIds.caseDetailTitle)
  await expect(heading).toBeVisible()
  await expect(heading).toHaveAccessibleName(new RegExp(`${caseKey}.*${title}`, 's'))
  await expect(heading.locator('button')).toHaveCount(0)
  await expect(heading.getByTestId(TestIds.caseDetailKeyBadge)).toHaveText(caseKey)

  const copyKey = page.getByTestId(TestIds.caseDetailCopyKey)
  const copyLink = page.getByTestId(TestIds.caseDetailCopyLink)
  await expect(copyKey).toBeVisible()
  await expect(copyLink).toBeVisible()
  await expect(copyKey).toHaveAttribute('aria-label', new RegExp(caseKey))
  await expect(copyLink).toHaveAttribute('aria-label', new RegExp(caseKey))
  // Buttons are siblings of the heading, not descendants.
  await expect(heading.locator(`[data-testid="${TestIds.caseDetailCopyKey}"]`)).toHaveCount(0)

  const axe = await new AxeBuilder({ page })
    .include(`[data-testid="${TestIds.caseDetailTitle}"]`)
    .include(`[data-testid="${TestIds.caseDetailCopyKey}"]`)
    .include(`[data-testid="${TestIds.caseDetailCopyLink}"]`)
    .analyze()
  expect(axe.violations, JSON.stringify(axe.violations, null, 2)).toEqual([])
})
