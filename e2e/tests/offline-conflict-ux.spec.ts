import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'

/**
 * Injects a queued offline result + mocks a permanent 409 so the conflict
 * toast affordance is asserted without driving a full offline save flow.
 */
async function seedQueuedResultAndConflict(page: import('@playwright/test').Page) {
  await page.route('**/api/v1/projects/*/runs/*/results/execute', async (route) => {
    await route.fulfill({
      status: 409,
      contentType: 'application/problem+json',
      body: JSON.stringify({
        code: 'conflict',
        detail: 'already executed',
        title: 'Conflict',
      }),
    })
  })

  await page.evaluate(async () => {
    const DB_NAME = 'vulyk-offline'
    const entry = {
      id: 'e2e-offline-conflict-1',
      projectId: '00000000-0000-4000-8000-000000000001',
      runId: '00000000-0000-4000-8000-000000000002',
      body: { run_item_id: 'item-1', status: 'passed' },
      createdAt: Date.now(),
      attempts: 0,
      caseKey: 'VQA-42',
      caseTitle: 'Offline conflict fixture',
      caseId: '00000000-0000-4000-8000-000000000003',
    }
    await new Promise<void>((resolve, reject) => {
      const req = indexedDB.open(DB_NAME, 1)
      req.onupgradeneeded = () => {
        const db = req.result
        if (!db.objectStoreNames.contains('queue')) {
          db.createObjectStore('queue', { keyPath: 'id' })
        }
        if (!db.objectStoreNames.contains('cases')) {
          db.createObjectStore('cases', { keyPath: 'key' })
        }
        if (!db.objectStoreNames.contains('runs')) {
          db.createObjectStore('runs', { keyPath: 'key' })
        }
      }
      req.onerror = () => reject(req.error ?? new Error('idb open failed'))
      req.onsuccess = () => {
        const db = req.result
        const tx = db.transaction('queue', 'readwrite')
        tx.objectStore('queue').put(entry)
        tx.oncomplete = () => {
          db.close()
          resolve()
        }
        tx.onerror = () => reject(tx.error ?? new Error('idb put failed'))
      }
    })
  })

  // Reload so startOfflineSyncWatch picks up the queue and hits the 409 mock.
  await page.reload()
  await expect(page.locator('.app-shell')).toBeVisible({ timeout: 60_000 })
}

test.describe('Offline queue conflict UX', () => {
  test.beforeAll(async ({ request }) => {
    await ensureAdminSession(request)
  })

  test('conflict toast names the case and exposes resolve actions', {
    tag: ['@VQA-407', '@VUE-273'],
    annotation: [
      { type: 'vulyk', description: 'VQA-407' },
      { type: 'vulyk', description: 'VUE-273' },
    ],
  }, async ({ page }) => {
    await loginAsAdmin(page)
    await seedQueuedResultAndConflict(page)

    const toast = page.getByTestId(TestIds.pwaToastConflict)
    await expect(toast).toBeVisible({ timeout: 30_000 })
    await expect(toast).toContainText('VQA-42')
    await expect(toast).toContainText(/conflict|conflicts/i)
    await expect(page.getByTestId(TestIds.pwaConflictRetryButton)).toBeVisible()
    await expect(page.getByTestId(TestIds.pwaConflictDiscardButton)).toBeVisible()
    await expect(page.getByTestId(TestIds.pwaConflictOpenCaseButton)).toBeVisible()
    await expect(page.getByTestId(TestIds.pwaConflictResolveButton)).toBeVisible()
  })
})
