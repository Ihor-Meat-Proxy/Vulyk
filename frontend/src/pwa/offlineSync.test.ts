/** @vitest-environment jsdom */
import 'fake-indexeddb/auto'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ApiError } from '../api'
import {
  enqueueStepResult,
  listQueuedStepResults,
  removeQueuedStepResult,
  updateQueuedStepResult,
} from './offlineDb'
import {
  isRetryableOfflineError,
  syncOfflineQueue,
} from './offlineSync'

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

afterEach(async () => {
  vi.clearAllMocks()
  const items = await listQueuedStepResults()
  await Promise.all(items.map((i) => removeQueuedStepResult(i.id)))
})

describe('isRetryableOfflineError', () => {
  it('treats 4xx (except 408/429) as permanent', () => {
    expect(isRetryableOfflineError(new ApiError('bad', 400))).toBe(false)
    expect(isRetryableOfflineError(new ApiError('forbidden', 403))).toBe(false)
    expect(isRetryableOfflineError(new ApiError('gone', 404))).toBe(false)
    expect(isRetryableOfflineError(new ApiError('conflict', 409))).toBe(false)
    expect(isRetryableOfflineError(new ApiError('unauth', 401))).toBe(false)
  })

  it('treats 5xx / 408 / 429 / network errors as retryable', () => {
    expect(isRetryableOfflineError(new ApiError('boom', 500))).toBe(true)
    expect(isRetryableOfflineError(new ApiError('timeout', 408))).toBe(true)
    expect(isRetryableOfflineError(new ApiError('slow', 429))).toBe(true)
    expect(isRetryableOfflineError(new TypeError('Failed to fetch'))).toBe(true)
  })
})

describe('syncOfflineQueue (IndexedDB)', () => {
  beforeEach(() => {
    Object.defineProperty(navigator, 'onLine', {
      configurable: true,
      get: () => true,
    })
  })

  it('drops a permanent 4xx item and continues syncing later items (regression #422)', async () => {
    // Arrange: bad item first, good item second — pre-fix would break and leave both.
    const bad = await enqueueStepResult({
      projectId: 'proj',
      runId: 'run',
      body: { item_id: 'bad', status: 'passed' },
    })
    const good = await enqueueStepResult({
      projectId: 'proj',
      runId: 'run',
      body: { item_id: 'good', status: 'passed' },
    })
    await updateQueuedStepResult({ ...bad, createdAt: 1000 })
    await updateQueuedStepResult({ ...good, createdAt: 2000 })

    const createResult = vi.mocked(api.createResult)
    createResult
      .mockRejectedValueOnce(new ApiError('item not found', 404, 'not_found'))
      .mockResolvedValueOnce({} as never)

    await syncOfflineQueue()

    expect(createResult).toHaveBeenCalledTimes(2)
    const remaining = await listQueuedStepResults()
    expect(remaining).toHaveLength(0)
  })

  it('keeps retryable 5xx items and stops the sweep for backoff', async () => {
    const first = await enqueueStepResult({
      projectId: 'proj',
      runId: 'run',
      body: { item_id: 'x', status: 'passed' },
    })
    const later = await enqueueStepResult({
      projectId: 'proj',
      runId: 'run',
      body: { item_id: 'y', status: 'passed' },
    })
    await updateQueuedStepResult({ ...first, createdAt: 1000 })
    await updateQueuedStepResult({ ...later, createdAt: 2000 })

    vi.mocked(api.createResult).mockRejectedValueOnce(
      new ApiError('upstream', 503, 'unavailable'),
    )

    await syncOfflineQueue()

    const remaining = await listQueuedStepResults()
    expect(remaining.map((r) => r.id)).toEqual([first.id, later.id])
    expect(remaining[0].attempts).toBe(1)
    expect(remaining[0].lastError).toContain('upstream')
    // Second item never attempted this sweep.
    expect(vi.mocked(api.createResult)).toHaveBeenCalledTimes(1)
  })
})
