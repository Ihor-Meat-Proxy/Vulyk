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


const NON_TEXT_MIN = 3

function parseCssColor(input: string): [number, number, number] | null {
  const s = input.trim()
  if (s === 'transparent' || s === 'rgba(0, 0, 0, 0)') return null
  const hex = /^#([0-9a-f]{6})$/i.exec(s)
  if (hex) {
    const c = hex[1]!
    return [
      parseInt(c.slice(0, 2), 16),
      parseInt(c.slice(2, 4), 16),
      parseInt(c.slice(4, 6), 16),
    ]
  }
  const rgb = /^rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)/i.exec(s)
  if (rgb) {
    return [Number(rgb[1]), Number(rgb[2]), Number(rgb[3])]
  }
  // Chrome may serialize custom props / color-mix as color(srgb r g b / a)
  const srgb =
    /^color\(srgb\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)(?:\s*\/\s*[\d.]+)?\s*\)$/i.exec(
      s,
    )
  if (srgb) {
    return [
      Math.round(Number(srgb[1]) * 255),
      Math.round(Number(srgb[2]) * 255),
      Math.round(Number(srgb[3]) * 255),
    ]
  }
  return null
}

function relativeLuminance(rgb: [number, number, number]): number {
  const lin = rgb.map((channel) => {
    const v = channel / 255
    return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4
  })
  return 0.2126 * lin[0]! + 0.7152 * lin[1]! + 0.0722 * lin[2]!
}

function contrastRatio(
  a: [number, number, number],
  b: [number, number, number],
): number {
  const L1 = relativeLuminance(a)
  const L2 = relativeLuminance(b)
  const lighter = Math.max(L1, L2)
  const darker = Math.min(L1, L2)
  return (lighter + 0.05) / (darker + 0.05)
}

async function forceDarkTheme(page: Page) {
  await page.goto('/appearance')
  await expect(
    page.getByRole('heading', { name: /Appearance|Вигляд/i }),
  ).toBeVisible({ timeout: 30_000 })
  await page.locator('.appearance-page select').nth(0).selectOption('dark')
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark')
}

async function assertBorderContrast(
  page: Page,
  locator: ReturnType<Page['locator']>,
  borderSide: 'borderBottomColor' | 'borderRightColor',
  label: string,
) {
  const sample = await locator.first().evaluate(
    (el, side) => {
      const style = getComputedStyle(el)
      const border = style[side as 'borderBottomColor' | 'borderRightColor']
      let surfaceEl: Element | null = el
      let bg = 'transparent'
      while (surfaceEl) {
        bg = getComputedStyle(surfaceEl).backgroundColor
        if (bg && bg !== 'transparent' && bg !== 'rgba(0, 0, 0, 0)') break
        surfaceEl = surfaceEl.parentElement
      }
      if (!bg || bg === 'transparent' || bg === 'rgba(0, 0, 0, 0)') {
        bg = getComputedStyle(document.documentElement).getPropertyValue('--bg')
      }
      const widthKey =
        side === 'borderBottomColor' ? 'borderBottomWidth' : 'borderRightWidth'
      return {
        border,
        bg,
        width: style[widthKey as 'borderBottomWidth' | 'borderRightWidth'],
      }
    },
    borderSide,
  )

  expect(parseFloat(sample.width), `${label} border width`).toBeGreaterThan(0)
  const borderRgb = parseCssColor(sample.border)
  const bgRgb = parseCssColor(sample.bg)
  expect(borderRgb, `${label} border colour parse (${sample.border})`).toBeTruthy()
  expect(bgRgb, `${label} surface colour parse (${sample.bg})`).toBeTruthy()
  const ratio = contrastRatio(borderRgb!, bgRgb!)
  expect(
    ratio,
    `${label}: border ${sample.border} on ${sample.bg} = ${ratio.toFixed(2)}:1`,
  ).toBeGreaterThanOrEqual(NON_TEXT_MIN)
}

test('dark theme case list and run detail separators meet non-text contrast', {
  tag: ['@VQA-410', '@VUE-276'],
  annotation: [
    { type: 'vulyk', description: 'VQA-410' },
    { type: 'vulyk', description: 'VUE-276' },
  ],
}, async ({
  page,
  request,
}) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('DTS')
  const project = await createProject(request, admin.token, {
    key,
    name: `Dark sep ${key}`,
  })
  await createSuite(request, admin.token, project.id, 'Suite')
  await createCase(request, admin.token, project.id, {
    title: `Row A ${key}`,
    status: 'ready',
    priority: 'medium',
  })
  await createCase(request, admin.token, project.id, {
    title: `Row B ${key}`,
    status: 'ready',
    priority: 'medium',
  })
  const run = await createRun(request, admin.token, project.id, {
    name: `Run ${key}`,
    start: true,
    include_all_cases: true,
  })

  await loginAsAdmin(page)
  await forceDarkTheme(page)

  const select = page.getByTestId(TestIds.headerProjectSelect)
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(key))
  if (idx >= 0) await select.selectOption({ index: idx })

  const cases = new CasesPage(page)
  await cases.open()
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark')
  await expect(cases.listPanel()).toBeVisible({ timeout: 20_000 })
  await expect(page.getByTestId(TestIds.caseRow).first()).toBeVisible({
    timeout: 20_000,
  })

  await assertBorderContrast(
    page,
    page.getByTestId(TestIds.caseRow),
    'borderBottomColor',
    'cases list row',
  )
  await assertBorderContrast(
    page,
    page.locator('.case-tree-panel'),
    'borderRightColor',
    'cases pane split',
  )

  const casesAxe = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa'])
    .disableRules(['color-contrast']) // text contrast covered by token unit tests
    .analyze()
  const casesSerious = casesAxe.violations.filter(
    (v) => v.impact === 'critical' || v.impact === 'serious',
  )
  expect(
    casesSerious,
    `axe cases: ${JSON.stringify(casesSerious.map((v) => v.id))}`,
  ).toEqual([])

  await page.goto(`/runs/${run.run.id}`)
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark')
  await expect(page.getByTestId(TestIds.runDetailPanel)).toBeVisible({
    timeout: 30_000,
  })
  await expect(page.getByTestId(TestIds.runDetailCaseRow).first()).toBeVisible({
    timeout: 20_000,
  })

  // Desktop run detail uses `.table td` borders (mobile list is display:none).
  await assertBorderContrast(
    page,
    page
      .locator('.run-table-desktop')
      .getByTestId(TestIds.runDetailCaseRow)
      .locator('td')
      .first(),
    'borderBottomColor',
    'run detail table row',
  )
  const lineToken = await page.evaluate(() => {
    const root = document.documentElement
    const line = getComputedStyle(root).getPropertyValue('--line').trim()
    const bg = getComputedStyle(root).getPropertyValue('--bg').trim()
    const elev = getComputedStyle(root).getPropertyValue('--bg-elevated').trim()
    return { line, bg, elev }
  })
  const lineRgb = parseCssColor(lineToken.line)
  const bgRgb = parseCssColor(lineToken.bg)
  const elevRgb = parseCssColor(lineToken.elev)
  expect(lineRgb).toBeTruthy()
  expect(bgRgb).toBeTruthy()
  expect(elevRgb).toBeTruthy()
  expect(contrastRatio(lineRgb!, bgRgb!)).toBeGreaterThanOrEqual(NON_TEXT_MIN)
  expect(contrastRatio(lineRgb!, elevRgb!)).toBeGreaterThanOrEqual(NON_TEXT_MIN)

  const runAxe = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa'])
    .disableRules(['color-contrast'])
    .analyze()
  const runSerious = runAxe.violations.filter(
    (v) => v.impact === 'critical' || v.impact === 'serious',
  )
  expect(
    runSerious,
    `axe run detail: ${JSON.stringify(runSerious.map((v) => v.id))}`,
  ).toEqual([])
})
