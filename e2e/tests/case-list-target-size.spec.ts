import AxeBuilder from '@axe-core/playwright'
import { expect, test, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createCase, createProject, createSuite } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { CasesPage } from '../pages/CasesPage'

test.describe.configure({ mode: 'serial' })

async function selectProject(page: Page, projectKey: string) {
  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
}

async function setDensity(page: Page, density: 'comfortable' | 'compact') {
  await page.goto('/appearance')
  await expect(page.getByTestId(TestIds.appearanceDensitySelect)).toBeVisible({
    timeout: 30_000,
  })
  await page.getByTestId(TestIds.appearanceDensitySelect).selectOption(density)
  await expect(page.locator('html')).toHaveAttribute('data-density', density)
}

function isCaseListTargetControl(target: unknown): boolean {
  const text = Array.isArray(target)
    ? target.map(String).join(' ')
    : String(target ?? '')
  return (
    text.includes(TestIds.caseRowCheckbox) ||
    text.includes(TestIds.folderNodeTwistie) ||
    text.includes(TestIds.folderUnfiledTwistie)
  )
}

async function expectNoTargetSizeOnCaseListControls(page: Page, label: string) {
  const results = await new AxeBuilder({ page })
    .include('.case-browser')
    .withRules(['target-size'])
    .analyze()
  const hits = results.violations
    .filter((v) => v.id === 'target-size')
    .flatMap((v) =>
      v.nodes.filter((n) =>
        (n.target ?? []).some((t) => isCaseListTargetControl(t)),
      ),
    )
  expect(
    hits,
    `axe target-size on case-list controls (${label}): ${JSON.stringify(
      hits.map((n) => ({ target: n.target, failureSummary: n.failureSummary })),
    )}`,
  ).toEqual([])
}

async function expectHitAreaAtLeast24(page: Page, testId: string) {
  const box = await page.getByTestId(testId).first().boundingBox()
  expect(box, `${testId} visible`).toBeTruthy()
  expect(box!.width, `${testId} width`).toBeGreaterThanOrEqual(24)
  expect(box!.height, `${testId} height`).toBeGreaterThanOrEqual(24)
}

test('case-list checkboxes and folder twisties meet 24px target-size in both densities', {
  tag: ['@VQA-426', '@VUE-292'],
  annotation: [
    { type: 'vulyk', description: 'VQA-426' },
    { type: 'vulyk', description: 'VUE-292' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('CTS')
  const project = await createProject(request, admin.token, {
    key,
    name: `Target size ${key}`,
  })
  await createSuite(request, admin.token, project.id, `Folder ${key}`)
  for (let i = 0; i < 8; i += 1) {
    await createCase(request, admin.token, project.id, {
      title: `Row ${i} ${key}`,
      status: 'ready',
      priority: 'medium',
    })
  }

  await loginAsAdmin(page)

  for (const density of ['comfortable', 'compact'] as const) {
    await setDensity(page, density)
    await selectProject(page, key)
    const cases = new CasesPage(page)
    await cases.open()
    await expect(cases.listPanel()).toBeVisible({ timeout: 30_000 })
    await expect(page.getByTestId(TestIds.caseRowCheckbox).first()).toBeVisible({
      timeout: 20_000,
    })
    await expect(page.getByTestId(TestIds.folderNodeTwistie).first()).toBeVisible()
    await expect(page.getByTestId(TestIds.folderUnfiledTwistie)).toBeVisible()

    if (density === 'compact') {
      await page.setViewportSize({ width: 1280, height: 800 })
      await expect(cases.listPanel()).toBeVisible()
      const rowCount = await page.getByTestId(TestIds.caseRow).count()
      expect(rowCount, 'compact density usable at 1280px').toBeGreaterThanOrEqual(3)
    }

    await expectHitAreaAtLeast24(page, TestIds.caseRowCheckbox)
    await expectHitAreaAtLeast24(page, TestIds.folderNodeTwistie)
    await expectHitAreaAtLeast24(page, TestIds.folderUnfiledTwistie)
    await expectNoTargetSizeOnCaseListControls(page, density)
  }
})
