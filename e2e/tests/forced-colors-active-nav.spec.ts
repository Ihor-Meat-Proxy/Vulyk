/**
 * Forced-colors dark: active nav stays distinct; case keys stay link-like.
 * Closes #554.
 */
import AxeBuilder from '@axe-core/playwright'
import {
  expect,
  test,
  type APIRequestContext,
  type Page,
} from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createCase, createProject } from '../fixtures/api'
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

async function runForcedColorsActiveNav(
  page: Page,
  request: APIRequestContext,
) {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('FCNAV')
  const project = await createProject(request, admin.token, {
    key,
    name: `Forced colors nav ${key}`,
  })
  await createCase(request, admin.token, project.id, {
    title: `Nav distinct ${key}`,
  })

  await page.emulateMedia({ forcedColors: 'active', colorScheme: 'dark' })
  await loginAsAdmin(page)
  await selectProject(page, key)

  await page.goto('/')
  await expect(page.getByTestId(TestIds.caseListPanel)).toBeVisible({
    timeout: 30_000,
  })

  const nav = page.getByTestId(TestIds.primaryNav)
  const active = nav.getByTestId(TestIds.navLinkCases)
  const inactive = nav.getByTestId(TestIds.navLinkRuns)

  await expect(active).toHaveAttribute('aria-current', 'page')
  await expect(active).toHaveClass(/active/)
  await expect(inactive).not.toHaveAttribute('aria-current', 'page')
  await expect(inactive).not.toHaveClass(/active/)

  const activeStyle = await active.evaluate((el) => {
    const s = getComputedStyle(el)
    return {
      textDecoration: s.textDecorationLine,
      borderWidth: s.borderTopWidth,
      backgroundColor: s.backgroundColor,
      color: s.color,
    }
  })
  const inactiveStyle = await inactive.evaluate((el) => {
    const s = getComputedStyle(el)
    return {
      textDecoration: s.textDecorationLine,
      borderWidth: s.borderTopWidth,
      backgroundColor: s.backgroundColor,
      color: s.color,
    }
  })

  expect(
    activeStyle.textDecoration.includes('underline') ||
      parseFloat(activeStyle.borderWidth) > 0,
    `active nav needs underline or border (got decoration=${activeStyle.textDecoration}, border=${activeStyle.borderWidth})`,
  ).toBe(true)

  const distinct =
    activeStyle.backgroundColor !== inactiveStyle.backgroundColor ||
    activeStyle.color !== inactiveStyle.color ||
    activeStyle.textDecoration !== inactiveStyle.textDecoration ||
    activeStyle.borderWidth !== inactiveStyle.borderWidth
  expect(distinct, 'active nav must differ visually from inactive sibling').toBe(
    true,
  )

  const caseKey = page.getByTestId(TestIds.caseRowKey).first()
  await expect(caseKey).toBeVisible()
  const linkStyle = await caseKey.evaluate((el) => {
    const s = getComputedStyle(el)
    return {
      textDecoration: s.textDecorationLine,
      color: s.color,
    }
  })
  expect(
    linkStyle.textDecoration.includes('underline'),
    `case key link should be underlined (got ${linkStyle.textDecoration})`,
  ).toBe(true)

  await expectNoSeriousAxe(page, 'cases forced-colors dark active nav')
}

test(
  'forced-colors dark: active nav distinct and case keys look like links',
  {
    tag: ['@VQA-405', '@VUE-271'],
    annotation: [
      { type: 'vulyk', description: 'VQA-405' },
      { type: 'vulyk', description: 'VUE-271' },
    ],
  },
  async ({ page, request }) => {
    await runForcedColorsActiveNav(page, request)
  },
)
