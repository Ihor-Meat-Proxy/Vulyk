/**
 * #552 — priority and status stay distinguishable under forced-colors.
 */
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
import { CasesPage } from '../pages/CasesPage'

async function assertNoSeriousAxe(page: Page, label: string) {
  const results = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa'])
    .analyze()
  const serious = results.violations.filter(
    (v) => v.impact === 'critical' || v.impact === 'serious',
  )
  expect(
    serious,
    `axe serious/critical on ${label}: ${JSON.stringify(
      serious.map((v) => ({
        id: v.id,
        nodes: v.nodes.length,
        help: v.help,
      })),
    )}`,
  ).toEqual([])
}

async function assertPriorityAffordance(
  locator: ReturnType<Page['locator']>,
  label: string,
) {
  await expect(locator, label).toBeVisible()
  const text = (await locator.innerText()).trim()
  expect(text.length, `${label} has visible priority text`).toBeGreaterThan(0)
  const bar = locator.locator('.priority-bar')
  await expect(bar, `${label} priority bar`).toHaveCount(1)
  const barVisible = await bar.evaluate((el) => {
    const style = getComputedStyle(el)
    const w = parseFloat(style.width)
    const h = parseFloat(style.height)
    const border =
      parseFloat(style.borderTopWidth) +
      parseFloat(style.borderRightWidth) +
      parseFloat(style.borderBottomWidth) +
      parseFloat(style.borderLeftWidth)
    return w > 0 && h > 0 && (style.backgroundColor !== 'rgba(0, 0, 0, 0)' || border > 0)
  })
  expect(barVisible, `${label} priority bar stays painted/bordered`).toBe(true)
}

async function assertStatusAffordance(
  locator: ReturnType<Page['locator']>,
  label: string,
) {
  await expect(locator, label).toBeVisible()
  const text = (await locator.innerText()).trim()
  expect(text.length, `${label} has visible status text`).toBeGreaterThan(0)
  const icon = locator.locator('.status-icon, .case-status-icon')
  await expect(icon.first(), `${label} status icon`).toBeVisible()
}

test('forced-colors: priority and status stay distinguishable on cases and run detail', {
  tag: ['@VQA-414', '@VUE-280'],
  annotation: [
    { type: 'vulyk', description: 'VQA-414' },
    { type: 'vulyk', description: 'VUE-280' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('FCP')
  const project = await createProject(request, admin.token, {
    key,
    name: `Forced colors ${key}`,
  })
  await createSuite(request, admin.token, project.id, 'Suite')
  await createCase(request, admin.token, project.id, {
    title: `Case ${key}`,
    status: 'ready',
    priority: 'high',
  })
  const run = await createRun(request, admin.token, project.id, {
    name: `Run ${key}`,
    start: true,
    include_all_cases: true,
  })

  await loginAsAdmin(page)
  await page.setViewportSize({ width: 1280, height: 800 })

  const select = page.getByTestId(TestIds.headerProjectSelect)
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(key))
  if (idx >= 0) await select.selectOption({ index: idx })

  for (const scheme of ['light', 'dark'] as const) {
    await page.emulateMedia({ forcedColors: 'active', colorScheme: scheme })

    const cases = new CasesPage(page)
    await cases.open()
    await expect(cases.listPanel()).toBeVisible({ timeout: 20_000 })
    await expect(page.getByTestId(TestIds.caseRow).first()).toBeVisible({
      timeout: 20_000,
    })

    await assertPriorityAffordance(
      page.getByTestId(TestIds.caseRowPriority).first(),
      `cases/${scheme} priority`,
    )
    await assertStatusAffordance(
      page.getByTestId(TestIds.caseRowStatus).first(),
      `cases/${scheme} status`,
    )
    await assertNoSeriousAxe(page, `cases/${scheme}`)

    await page.goto(`/runs/${run.run.id}`)
    await expect(page.getByTestId(TestIds.runDetailPanel)).toBeVisible({
      timeout: 30_000,
    })
    const desktopRow = page
      .locator('.run-table-desktop')
      .getByTestId(TestIds.runDetailCaseRow)
      .first()
    await expect(desktopRow).toBeVisible({ timeout: 20_000 })

    await assertPriorityAffordance(
      desktopRow.getByTestId(TestIds.runDetailCasePriority),
      `run-detail/${scheme} priority`,
    )
    await assertStatusAffordance(
      desktopRow.locator('[data-testid="status-badge"], .status-pill').first(),
      `run-detail/${scheme} status`,
    )
    await assertNoSeriousAxe(page, `run-detail/${scheme}`)
  }
})
