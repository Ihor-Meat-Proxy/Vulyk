/**
 * #532 — Case-list filters use persistent accessible names, not placeholders alone.
 */
import AxeBuilder from '@axe-core/playwright'
import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'

test.describe('Case list filter labels (#532)', () => {
  test.beforeEach(async ({ request }) => {
    await ensureAdminSession(request)
  })

  test('filter bar has labeled controls at mobile viewport', {
    tag: ['@VQA-406', '@VUE-272'],
    annotation: [
      { type: 'vulyk', description: 'VQA-406' },
      { type: 'vulyk', description: 'VUE-272' },
    ],
  }, async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 })
    await loginAsAdmin(page)
    await page.goto('/')
    await expect(page.getByTestId(TestIds.caseListPanel)).toBeVisible({
      timeout: 30_000,
    })

    const filters = page.getByTestId(TestIds.caseListFilters)
    await expect(filters).toBeVisible()

    const search = filters.getByTestId(TestIds.caseListSearchInput)
    const tag = filters.getByTestId(TestIds.caseListTagInput)
    const status = filters.getByTestId(TestIds.caseListStatusFilter)
    const automated = filters.getByTestId(TestIds.caseListAutomatedFilter)

    await expect(search).toHaveAccessibleName(/search|пошук|rechercher|buscar|suchen/i)
    await expect(tag).toHaveAccessibleName(/tag|тег|étiquette|etiqueta/i)
    await expect(status).toHaveAccessibleName(
      /status|статус|statut|estado|Status/i,
    )
    await expect(automated).toHaveAccessibleName(
      /automat|автомат/i,
    )

    // Placeholders are examples, not the sole accessible name.
    await expect(search).not.toHaveAttribute('placeholder', /search cases$/i)
    await expect(tag).not.toHaveAttribute('placeholder', /^tag$/i)

    const results = await new AxeBuilder({ page })
      .include(`[data-testid="${TestIds.caseListFilters}"]`)
      .withRules(['label', 'select-name'])
      .analyze()
    expect(
      results.violations,
      `label/select-name on case-list filters: ${JSON.stringify(
        results.violations.map((v) => ({
          id: v.id,
          nodes: v.nodes.map((n) => n.html),
          help: v.help,
        })),
      )}`,
    ).toEqual([])
  })
})
