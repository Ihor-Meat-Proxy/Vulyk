import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { API_URL, ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { chooseLocale } from '../fixtures/header'
import { CasesPage } from '../pages/CasesPage'

test.describe.configure({ mode: 'serial' })

test.beforeAll(async ({ request }) => {
  await ensureAdminSession(request)
})

test.afterAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  await request.patch(`${API_URL}/api/v1/auth/me`, {
    headers: { Authorization: `Bearer ${admin.token}` },
    data: { locale: 'en' },
  })
})

const LOCALES: Array<{
  native: 'Deutsch' | 'Français' | 'Українська' | 'Español'
  code: string
  searchAria: string
  automationPlanned: string
  browsers: string
  exportPdf: string
  ciAria: string
}> = [
  {
    native: 'Deutsch',
    code: 'de',
    searchAria: 'Fälle per Volltextsuche suchen',
    automationPlanned: 'Automatisierung geplant',
    browsers: 'Browser',
    exportPdf: 'Als PDF exportieren',
    ciAria: 'Kontinuierliche Integration',
  },
  {
    native: 'Français',
    code: 'fr',
    searchAria: 'Rechercher des cas en plein texte',
    automationPlanned: 'Automatisation prévue',
    browsers: 'Navigateurs',
    exportPdf: 'Exporter en PDF',
    ciAria: 'Intégration continue',
  },
  {
    native: 'Українська',
    code: 'uk',
    searchAria: 'Пошук кейсів повнотекстовим пошуком',
    automationPlanned: 'Автоматизацію заплановано',
    browsers: 'Браузери',
    exportPdf: 'Експортувати PDF',
    ciAria: 'Безперервна інтеграція',
  },
  {
    native: 'Español',
    code: 'es',
    searchAria: 'Buscar casos con búsqueda de texto completo',
    automationPlanned: 'Automatización planificada',
    browsers: 'Navegadores',
    exportPdf: 'Exportar como PDF',
    ciAria: 'Integración continua',
  },
]

test('cases list filter chrome is localised (no leftover English FTS/seed labels)', {
  tag: ['@VQA-404', '@VUE-270'],
  annotation: [
    { type: 'vulyk', description: 'VQA-404' },
    { type: 'vulyk', description: 'VUE-270' },
  ],
}, async ({ page }) => {
  await loginAsAdmin(page)
  const cases = new CasesPage(page)
  await cases.open()
  await expect(page.getByTestId(TestIds.caseListSearchInput)).toBeVisible({
    timeout: 20_000,
  })

  for (const loc of LOCALES) {
    await chooseLocale(page, loc.native)
    await expect(page.locator('html')).toHaveAttribute('lang', loc.code)

    const search = page.getByTestId(TestIds.caseListSearchInput)
    await expect(search).toHaveAttribute('aria-label', loc.searchAria)
    const placeholder = (await search.getAttribute('placeholder')) ?? ''
    expect(placeholder).not.toMatch(/FTS/i)
    expect(placeholder).not.toBe('Search cases…')

    const automatedCf = page.locator(
      `[data-testid="${TestIds.caseListCustomFieldFilter}"][data-entity-key="automated"]`,
    )
    const browsersCf = page.locator(
      `[data-testid="${TestIds.caseListCustomFieldFilter}"][data-entity-key="browsers"]`,
    )
    await expect(automatedCf).toBeVisible()
    await expect(browsersCf).toBeVisible()
    await expect(automatedCf).toHaveAttribute(
      'aria-label',
      loc.automationPlanned,
    )
    await expect(browsersCf).toHaveAttribute('aria-label', loc.browsers)
    await expect(automatedCf).not.toHaveAttribute(
      'aria-label',
      'Automation planned',
    )
    await expect(browsersCf).not.toHaveAttribute('aria-label', 'Browsers')

    const pdfBtn = page.getByTestId(TestIds.caseRowExportPdf).first()
    if (await pdfBtn.count()) {
      const aria = (await pdfBtn.getAttribute('aria-label')) ?? ''
      expect(aria).toContain(loc.exportPdf)
      expect(aria).not.toMatch(/^Export as PDF/i)
    }

    const ci = page.getByTestId(TestIds.navLinkCi)
    if (await ci.count()) {
      await expect(ci).toHaveAttribute('aria-label', loc.ciAria)
    }
  }

  await chooseLocale(page, 'English')
  await expect(page.locator('html')).toHaveAttribute('lang', 'en')
})
