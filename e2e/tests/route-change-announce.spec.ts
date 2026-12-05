/**
 * #587 — On in-app route change, focus moves to main (or page h1) and the
 * new page title is announced via a polite live region.
 */
import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'

test('route change focuses main and announces page name', {
  tag: ['@VQA-420', '@VUE-286'],
  annotation: [
    { type: 'vulyk', description: 'VQA-420' },
    { type: 'vulyk', description: 'VUE-286' },
  ],
}, async ({ page, request }) => {
  await ensureAdminSession(request)
  await loginAsAdmin(page)
  await page.goto('/')
  await expect(page.getByTestId(TestIds.appShell)).toBeVisible({
    timeout: 60_000,
  })
  await expect(page.getByTestId(TestIds.caseListPanel)).toBeVisible({
    timeout: 30_000,
  })

  // SPA nav click (not full page.goto) so Layout sees a pathname change.
  await page.getByTestId(TestIds.navLinkReports).click()
  await expect(page).toHaveURL(/\/reports/)
  await expect(page.getByTestId(TestIds.reportsPage)).toBeVisible({
    timeout: 30_000,
  })

  await expect
    .poll(async () =>
      page.evaluate(() => {
        const main = document.getElementById('content')
        const active = document.activeElement
        if (!main || !active) return false
        if (active === main) return true
        return main.contains(active) && active.tagName === 'H1'
      }),
    )
    .toBe(true)

  const announcer = page.getByTestId(TestIds.routeAnnouncer)
  await expect(announcer).toContainText(
    /Reports|Звіти|Rapports|Informes|Berichte/i,
  )

  await page.getByTestId(TestIds.navLinkRuns).click()
  await expect(page).toHaveURL(/\/runs/)
  await expect(page.getByTestId(TestIds.runsPage)).toBeVisible({
    timeout: 30_000,
  })

  await expect
    .poll(async () =>
      page.evaluate(() => {
        const main = document.getElementById('content')
        const active = document.activeElement
        if (!main || !active) return false
        if (active === main) return true
        return main.contains(active) && active.tagName === 'H1'
      }),
    )
    .toBe(true)

  await expect(announcer).toContainText(
    /Runs|Прогони|Exécutions de test|Ejecuciones de pruebas|Testläufe/i,
  )
})
