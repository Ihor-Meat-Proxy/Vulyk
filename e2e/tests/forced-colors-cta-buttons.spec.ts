/**
 * Forced-colors: primary CTAs use system ButtonFace / ButtonText.
 * Closes #553.
 */
import AxeBuilder from '@axe-core/playwright'
import {
  expect,
  test,
  type APIRequestContext,
  type Page,
} from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createProject } from '../fixtures/api'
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

async function systemButtonColors(page: Page) {
  return page.evaluate(() => {
    const el = document.createElement('button')
    el.style.cssText =
      'forced-color-adjust:none;background:ButtonFace;color:ButtonText;border:1px solid ButtonText'
    document.body.appendChild(el)
    const s = getComputedStyle(el)
    const out = {
      backgroundColor: s.backgroundColor,
      color: s.color,
      borderTopColor: s.borderTopColor,
    }
    el.remove()
    return out
  })
}

async function runForcedColorsCta(page: Page, request: APIRequestContext) {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('FCCTA')
  await createProject(request, admin.token, {
    key,
    name: `Forced colors CTA ${key}`,
  })

  await page.emulateMedia({ forcedColors: 'active', colorScheme: 'light' })
  await loginAsAdmin(page)
  await selectProject(page, key)

  await page.goto('/')
  await expect(page.getByTestId(TestIds.caseListPanel)).toBeVisible({
    timeout: 30_000,
  })

  const createBtn = page.getByTestId(TestIds.caseListNewCaseButton)
  await expect(createBtn).toBeVisible()
  // Enable styles path (disabled opacity must not hide system mapping).
  await page.getByTestId(TestIds.caseListNewTitleInput).fill(`CTA ${key}`)
  await expect(createBtn).toBeEnabled()

  const actual = await createBtn.evaluate((el) => {
    const s = getComputedStyle(el)
    return {
      backgroundColor: s.backgroundColor,
      color: s.color,
      borderTopColor: s.borderTopColor,
    }
  })
  const expected = await systemButtonColors(page)
  expect(
    actual.backgroundColor,
    `Create case background should be ButtonFace (got ${actual.backgroundColor})`,
  ).toBe(expected.backgroundColor)
  expect(
    actual.color,
    `Create case color should be ButtonText (got ${actual.color})`,
  ).toBe(expected.color)
  expect(
    actual.borderTopColor,
    `Create case border should be ButtonText (got ${actual.borderTopColor})`,
  ).toBe(expected.borderTopColor)

  // Must not keep the normal theme honey accent.
  expect(actual.backgroundColor.toLowerCase()).not.toMatch(/#7a5c18|122,\s*92,\s*24/)
  expect(actual.color.toLowerCase()).not.toMatch(/#f7f1e6|247,\s*241,\s*230/)

  await expectNoSeriousAxe(page, 'cases forced-colors primary CTA')
}

test(
  'forced-colors: Create case uses system button colours',
  {
    tag: ['@VQA-426', '@VUE-293'],
    annotation: [
      { type: 'vulyk', description: 'VQA-426' },
      { type: 'vulyk', description: 'VUE-293' },
    ],
  },
  async ({ page, request }) => {
    await runForcedColorsCta(page, request)
  },
)
