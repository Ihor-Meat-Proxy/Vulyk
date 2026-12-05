import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createCase, createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { CasesPage } from '../pages/CasesPage'

/**
 * Case list paginates at 200 (PAGE_SIZE). Status copy must show how many of the
 * matching cases are loaded; Load more remains a keyboard-focusable control.
 */
test.describe('case list Load more pagination clarity', () => {
  test('Load more increases loaded count; status text stays accurate', {
    tag: ['@VQA-418', '@VUE-284'],
    annotation: [
      { type: 'vulyk', description: 'VQA-418' },
      { type: 'vulyk', description: 'VUE-284' },
    ],
  }, async ({ page, request }) => {
    const admin = await ensureAdminSession(request)
    const key = uniqueKey('LM')
    const project = await createProject(request, admin.token, {
      key,
      name: `Load more ${key}`,
    })

    const total = 210
    const body = (title: string) => ({
      title,
      status: 'ready',
      priority: 'medium',
      steps: [] as unknown[],
    })
    for (let start = 1; start <= total; start += 20) {
      const end = Math.min(start + 19, total)
      await Promise.all(
        Array.from({ length: end - start + 1 }, (_, k) =>
          createCase(
            request,
            admin.token,
            project.id,
            body(`Load more case ${start + k}`),
          ),
        ),
      )
    }

    await loginAsAdmin(page)
    const select = page.getByTestId(TestIds.headerProjectSelect)
    await expect
      .poll(async () => select.locator('option').count())
      .toBeGreaterThan(0)
    const options = await select.locator('option').allTextContents()
    const idx = options.findIndex((o) => o.includes(key))
    expect(idx).toBeGreaterThanOrEqual(0)
    await select.selectOption({ index: idx })

    const cases = new CasesPage(page)
    await cases.open()

    await expect(cases.caseCount()).toContainText('Showing 200 of 210 matching', {
      timeout: 30_000,
    })
    await expect(cases.linkFirstPageOnlyNote()).toBeVisible()
    const loadMore = cases.loadMoreButton()
    await expect(loadMore).toBeVisible()
    await expect(loadMore).toContainText('200')
    await expect(loadMore).toContainText('210')
    await expect(loadMore).toBeEnabled()
    await loadMore.focus()
    await expect(loadMore).toBeFocused()

    await loadMore.click()
    await expect(cases.caseCount()).toContainText('210', { timeout: 30_000 })
    await expect(cases.caseCount()).not.toContainText('Showing')
    await expect(cases.loadMoreButton()).toHaveCount(0)
    await expect(cases.linkFirstPageOnlyNote()).toHaveCount(0)
  })
})
