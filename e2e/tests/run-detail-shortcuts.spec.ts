import AxeBuilder from '@axe-core/playwright'
import { expect, test, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import {
  createCase,
  createProject,
  createRun,
  createSuite,
} from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'

test.describe.configure({ mode: 'serial' })

async function selectProject(page: Page, projectKey: string) {
  const select = page.getByTestId(TestIds.headerProjectSelect)
  await expect
    .poll(async () => select.locator('option').count())
    .toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
}

async function openFirstRunCase(page: Page) {
  const list = page.getByTestId(TestIds.runDetailCases)
  await expect(list.getByTestId(TestIds.runDetailCaseRow).first()).toBeVisible({
    timeout: 20_000,
  })
  await list.getByTestId(TestIds.runDetailCaseRow).first().click()
  await expect(
    page.getByRole('group', { name: 'Result status' }),
  ).toBeVisible({ timeout: 20_000 })
  await expect(page.getByTestId(TestIds.executionPassButton)).toBeEnabled({
    timeout: 15_000,
  })
}

test('run detail P/F/B shortcuts record status; ignored in comment', {
  tag: ['@VQA-401', '@VUE-267'],
  annotation: [
    { type: 'vulyk', description: 'VQA-401' },
    { type: 'vulyk', description: 'VUE-267' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('RS')
  const project = await createProject(request, admin.token, {
    key,
    name: `Run shortcuts ${key}`,
  })
  const suite = await createSuite(request, admin.token, project.id, 'Queue')
  await createCase(request, admin.token, project.id, {
    title: `Shortcut case ${key}`,
    suite_id: suite.id,
    status: 'ready',
    priority: 'high',
    steps: [{ action: 'Do the thing', expected_result: 'It works' }],
  })
  const run = await createRun(request, admin.token, project.id, {
    name: `Shortcuts ${key}`,
    start: true,
    include_all_cases: true,
  })

  await loginAsAdmin(page)
  await selectProject(page, key)
  await page.goto(`/runs/${run.run.id}`)
  await expect(page.getByTestId(TestIds.runDetailPanel)).toBeVisible({
    timeout: 20_000,
  })

  await openFirstRunCase(page)

  // Tooltip mentions the shortcut key until the ? cheat sheet lands.
  await expect(page.getByTestId(TestIds.executionPassButton)).toHaveAttribute(
    'title',
    /\(P\)/,
  )

  // Case row focus is not an editable field — P/F/B record results.
  await page.keyboard.press('p')
  await expect(page.locator('.status-pill.status-passed').first()).toBeVisible({
    timeout: 20_000,
  })

  await openFirstRunCase(page)
  await page.keyboard.press('f')
  await expect(page.locator('.status-pill.status-failed').first()).toBeVisible({
    timeout: 20_000,
  })

  await openFirstRunCase(page)
  await page.keyboard.press('b')
  await expect(page.locator('.status-pill.status-blocked').first()).toBeVisible({
    timeout: 20_000,
  })

  // Keys typed into the comment field must not record a result.
  await openFirstRunCase(page)
  const comment = page.getByTestId(TestIds.executionCommentInput)
  await comment.click()
  await comment.fill('')
  await page.keyboard.type('p')
  await expect(comment).toHaveValue('p')
  // Shortcut did not submit: exec panel stays open with status actions.
  await expect(page.getByRole('group', { name: 'Result status' })).toBeVisible()
  await expect(page.getByTestId(TestIds.executionPassButton)).toBeEnabled()

  const axe = await new AxeBuilder({ page })
    .include(`[data-testid="${TestIds.runDetailPanel}"]`)
    .withTags(['wcag2a', 'wcag2aa'])
    .disableRules(['color-contrast'])
    .analyze()
  const serious = axe.violations.filter(
    (v) => v.impact === 'critical' || v.impact === 'serious',
  )
  expect(
    serious,
    `axe serious/critical on run detail: ${JSON.stringify(
      serious.map((v) => ({ id: v.id, impact: v.impact, help: v.help })),
    )}`,
  ).toEqual([])
})
