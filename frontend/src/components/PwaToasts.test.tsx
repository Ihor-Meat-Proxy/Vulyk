/** @vitest-environment jsdom */
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ApiError } from '../api'
import {
  installFakeIndexedDb,
  resetFakeIndexedDb,
} from '../testing/fakeIndexedDb'
import { TestIds } from '../testing/testIds'
import { enqueueStepResult } from '../pwa/offlineDb'
import {
  resetOfflineSyncStateForTests,
  syncOfflineQueue,
} from '../pwa/offlineSync'

const navigate = vi.fn()

vi.mock('react-router-dom', () => ({
  useNavigate: () => navigate,
}))

vi.mock('../i18n', () => ({
  useI18n: () => ({
    t: (key: string, vars?: Record<string, string | number>) => {
      if (key === 'pwa.queueConflict') {
        return `Could not sync ${vars?.case}: ${vars?.reason}`
      }
      if (key === 'pwa.queueConflictUnknownCase') return 'Queued result'
      if (key === 'pwa.retry') return 'Retry'
      if (key === 'pwa.discard') return 'Discard'
      if (key === 'pwa.openCase') return 'Open case'
      if (key === 'pwa.resolveConflict') return 'Resolve conflict'
      if (key === 'errors.conflict') {
        return 'That change conflicts with the current data. Refresh and try again.'
      }
      return key
    },
  }),
}))

vi.mock('../pwa/registerPwa', () => ({
  getPwaState: () => ({
    needRefresh: false,
    offlineReady: false,
    update: vi.fn(),
  }),
  subscribePwa: () => () => undefined,
}))

vi.mock('../api', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../api')>()
  return {
    ...actual,
    api: {
      ...actual.api,
      createResult: vi.fn(),
    },
  }
})

import { api } from '../api'
import { PwaToasts } from './PwaToasts'

describe('PwaToasts offline conflict affordance (#541)', () => {
  let container: HTMLDivElement
  let root: Root

  beforeEach(() => {
    installFakeIndexedDb()
    resetFakeIndexedDb()
    resetOfflineSyncStateForTests()
    navigate.mockReset()
    Object.defineProperty(navigator, 'onLine', {
      configurable: true,
      get: () => true,
    })
    container = document.createElement('div')
    document.body.appendChild(container)
    root = createRoot(container)
  })

  afterEach(() => {
    act(() => {
      root.unmount()
    })
    container.remove()
    vi.clearAllMocks()
    resetFakeIndexedDb()
    resetOfflineSyncStateForTests()
  })

  it('names the case, reason, and conflict actions after a mocked 409', async () => {
    await enqueueStepResult({
      projectId: 'proj-1',
      runId: 'run-1',
      body: { run_item_id: 'item-1', status: 'passed' },
      caseKey: 'VQA-42',
      caseTitle: 'Offline save',
      caseId: 'case-42',
    })
    vi.mocked(api.createResult).mockRejectedValueOnce(
      new ApiError('already executed', 409, 'conflict'),
    )
    await syncOfflineQueue()

    await act(async () => {
      root.render(<PwaToasts />)
    })

    const toast = container.querySelector(
      `[data-testid="${TestIds.pwaToastConflict}"]`,
    )
    expect(toast).toBeTruthy()
    expect(toast?.textContent).toContain('VQA-42: Offline save')
    expect(toast?.textContent).toContain(
      'That change conflicts with the current data',
    )
    expect(
      container.querySelector(
        `[data-testid="${TestIds.pwaConflictRetryButton}"]`,
      ),
    ).toBeTruthy()
    expect(
      container.querySelector(
        `[data-testid="${TestIds.pwaConflictDiscardButton}"]`,
      ),
    ).toBeTruthy()
    expect(
      container.querySelector(
        `[data-testid="${TestIds.pwaConflictOpenCaseButton}"]`,
      ),
    ).toBeTruthy()
    expect(
      container.querySelector(
        `[data-testid="${TestIds.pwaConflictResolveButton}"]`,
      ),
    ).toBeTruthy()
  })
})
