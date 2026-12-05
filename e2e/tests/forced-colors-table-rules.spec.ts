/**
 * Forced-colors: case-list (and HTML table) row rules stay visible.
 * Closes #551.
 */
import AxeBuilder from '@axe-core/playwright'
import {
  expect,
  test,
  type APIRequestContext,
  type Page,
} from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createCase, createProject, createRun } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'

test.describe.configure({ mode: 'serial' })

async function selectProject(page: Page, projectKey: string) {
  const select = page.locator('.project-select')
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

function isTransparentColor(value: string): boolean {
  const v = value.trim().toLowerCase()
  if (!v || v === 'transparent') return true
  const rgba = v.match(
    /^rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)(?:\s*,\s*([\d.]+))?\s*\)$/,
  )
  if (rgba) {
    const alpha = rgba[4] === undefined ? 1 : Number(rgba[4])
    return alpha === 0
  }
  return false
}

async function assertVisibleRowRule(
  locator: ReturnType<Page['locator']>,
  label: string,
) {
  await expect(locator).toBeVisible()
  const style = await locator.evaluate((el) => {
    const s = getComputedStyle(el)
    return {
      color: s.borderBottomColor,
      width: s.borderBottomWidth,
      style: s.borderBottomStyle,
    }
  })
  expect(
    isTransparentColor(style.color),
    `${label} borderBottomColor should not be transparent (got ${style.color})`,
  ).toBe(false)
  expect(
    parseFloat(style.width),
    `${label} borderBottomWidth should be > 0 (got ${style.width})`,
  ).toBeGreaterThan(0)
  expect(style.style).not.toBe('none')
}

async function runForcedColorsTableRules(
  page: Page,
  request: APIRequestContext,
) {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('FCTR')
  const project = await createProject(request, admin.token, {
    key,
    name: `Forced colors table ${key}`,
  })
  await createCase(request, admin.token, project.id, {
    title: `Table rules ${key}`,
  })
  // runs-list table only mounts when the project has at least one run
  await createRun(request, admin.token, project.id, {
    name: `Rules run ${key}`,
    start: true,
    include_all_cases: true,
  })

  await page.emulateMedia({ forcedColors: 'active', colorScheme: 'light' })
  await loginAsAdmin(page)
  await selectProject(page, key)

  await page.goto('/')
  await expect(page.getByTestId(TestIds.caseListPanel)).toBeVisible({
    timeout: 30_000,
  })

  const caseRow = page.getByTestId(TestIds.caseRow).first()
  await assertVisibleRowRule(caseRow, 'case list row')

  await expectNoSeriousAxe(page, 'cases forced-colors table rules')

  await page.goto('/runs')
  await expect(page.getByTestId(TestIds.runsList)).toBeVisible({
    timeout: 30_000,
  })
  const tableCell = page.locator('.table td, .table th').first()
  await assertVisibleRowRule(tableCell, 'runs table cell')
  await expectNoSeriousAxe(page, 'runs forced-colors table rules')
}

test(
  'forced-colors: case list and table row rules stay visible',
  {
    tag: ['@VQA-423', '@VUE-284'],
    annotation: [
      { type: 'vulyk', description: 'VQA-423' },
      { type: 'vulyk', description: 'VUE-284' },
    ],
  },
  async ({ page, request }) => {
    await runForcedColorsTableRules(page, request)
  },
)
