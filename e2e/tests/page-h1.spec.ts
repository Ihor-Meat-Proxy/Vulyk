/**
 * #591 — Each authenticated route exposes exactly one h1 naming the page
 * (not the project name). Project name stays in the topbar banner.
 */
import AxeBuilder from '@axe-core/playwright'
import { expect, test, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'

type SampledRoute = {
  path: string
  ready: (page: Page) => Promise<void>
  heading: RegExp
}

const ROUTES: SampledRoute[] = [
  {
    path: '/',
    ready: async (page) => {
      await expect(page.getByTestId(TestIds.caseListPanel)).toBeVisible({
        timeout: 30_000,
      })
    },
    heading: /Cases|Кейси|Casos de prueba|Cas de test|Testfälle/i,
  },
  {
    path: '/runs',
    ready: async (page) => {
      await expect(page.getByTestId(TestIds.runsPage)).toBeVisible({
        timeout: 30_000,
      })
    },
    heading: /Runs|Прогони|Exécutions|Ejecuciones|Testläufe/i,
  },
  {
    path: '/executions',
    ready: async (page) => {
      await expect(page.getByTestId(TestIds.executionsPage)).toBeVisible({
        timeout: 30_000,
      })
    },
    heading:
      /Automation executions|Автоматизовані виконання|Exécutions automatisées|Ejecuciones automatizadas|Automatisierte Ausführungen/i,
  },
  {
    path: '/defects',
    ready: async (page) => {
      await expect(page.getByTestId(TestIds.defectsPage)).toBeVisible({
        timeout: 30_000,
      })
    },
    heading: /Defects|Дефекти|Défauts|Defectos|Fehler/i,
  },
  {
    path: '/reports',
    ready: async (page) => {
      await expect(page.getByTestId(TestIds.reportsPage)).toBeVisible({
        timeout: 30_000,
      })
    },
    heading: /Reports|Звіти|Rapports|Informes|Berichte/i,
  },
]

async function expectSinglePageHeading(
  page: Page,
  label: string,
  heading: RegExp,
  projectName: string,
) {
  const headings = page.locator('h1')
  await expect(headings, `${label}: exactly one h1`).toHaveCount(1)
  const h1 = page.getByRole('heading', { level: 1 })
  await expect(h1).toBeVisible()
  await expect(h1).toHaveText(heading)
  await expect(h1).not.toContainText(projectName)

  const banner = page.getByTestId(TestIds.headerProjectBanner)
  await expect(banner).toBeVisible()
  await expect(banner).toContainText(projectName)
  await expect(banner).toHaveJSProperty('tagName', 'P')

  const results = await new AxeBuilder({ page })
    .include('#content')
    .withTags(['wcag2a', 'wcag2aa'])
    .disableRules(['color-contrast'])
    .analyze()
  const headingRules = results.violations.filter((v) =>
    ['page-has-heading-one', 'empty-heading', 'heading-order'].includes(v.id),
  )
  expect(
    headingRules,
    `axe heading rules on ${label}: ${JSON.stringify(headingRules)}`,
  ).toEqual([])
}

test('authenticated routes expose exactly one page-named h1', {
  tag: ['@VQA-421', '@VUE-287'],
  annotation: [
    { type: 'vulyk', description: 'VQA-421' },
    { type: 'vulyk', description: 'VUE-287' },
  ],
}, async ({ page, request }) => {
  await ensureAdminSession(request)
  await loginAsAdmin(page)
  await expect(page.getByTestId(TestIds.appShell)).toBeVisible({
    timeout: 60_000,
  })

  const banner = page.getByTestId(TestIds.headerProjectBanner)
  await expect(banner).toBeVisible({ timeout: 30_000 })
  const projectName = (await banner.innerText()).replace(/\s*SAMPLE\s*$/i, '').trim()
  expect(projectName.length).toBeGreaterThan(0)

  for (const route of ROUTES) {
    await page.goto(route.path)
    await route.ready(page)
    await expectSinglePageHeading(page, route.path, route.heading, projectName)
  }
})
