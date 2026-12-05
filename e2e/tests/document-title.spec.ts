/**
 * #508 — contextual document.title per route (incl. /login ≠ bare "Vulyk").
 */
import { expect, test, type Page } from '@playwright/test'
import {
  createCase,
  createProject,
  createRun,
  createSuite,
} from '../fixtures/api'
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

test('document titles are contextual on login, cases, case detail, run, reports', {
  tag: ['@VQA-413', '@VUE-279'],
  annotation: [
    { type: 'vulyk', description: 'VQA-413' },
    { type: 'vulyk', description: 'VUE-279' },
  ],
}, async ({ page, request }) => {
  // /login while signed out — must not stay bare "Vulyk".
  await page.context().clearCookies()
  await page.goto('/login')
  await expect(page).toHaveTitle(/Sign in|Увійти|Connexion|Iniciar|Anmelden/i)
  await expect(page).toHaveTitle(/Vulyk/)
  const loginTitle = await page.title()
  expect(loginTitle.trim()).not.toBe('Vulyk')

  const admin = await ensureAdminSession(request)
  const key = uniqueKey('TITLE')
  const projectName = `Title proj ${key}`
  const project = await createProject(request, admin.token, {
    key,
    name: projectName,
  })
  const suite = await createSuite(
    request,
    admin.token,
    project.id,
    `Suite ${key}`,
  )
  const created = await createCase(request, admin.token, project.id, {
    title: `Case ${key}`,
    suite_id: suite.id,
  })
  const caseKey = created.case.key
  const run = await createRun(request, admin.token, project.id, {
    name: `Run ${key}`,
    start: true,
    include_all_cases: true,
  })
  const runTitle = run.run.display_id || run.run.name

  await loginAsAdmin(page)
  await selectProject(page, key)

  await page.goto('/')
  await expect(page).toHaveTitle(/Cases|Кейси|Casos|Cas|Fälle/i)
  await expect(
    page,
  ).toHaveTitle(new RegExp(projectName.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')))
  await expect(page).toHaveTitle(/Vulyk/)

  await page.goto(`/cases/${caseKey}`)
  await expect(page).toHaveTitle(new RegExp(caseKey))
  await expect(page).toHaveTitle(/Vulyk/)

  await page.goto(`/runs/${run.run.id}`)
  await expect(page).toHaveTitle(
    new RegExp(runTitle.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')),
  )
  await expect(page).toHaveTitle(/Vulyk/)

  await page.goto('/reports')
  await expect(page).toHaveTitle(/Reports|Звіти|Rapports|Informes|Berichte/i)
  await expect(page).toHaveTitle(/Vulyk/)
})