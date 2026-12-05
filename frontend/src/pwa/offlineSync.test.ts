/** @vitest-environment jsdom */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ApiError } from '../api'
import {
  installFakeIndexedDb,
  resetFakeIndexedDb,
} from '../testing/fakeIndexedDb'
import {
  enqueueStepResult,
  listQueuedStepResults,
  updateQueuedStepResult,
} from './offlineDb'
import {
  dismissOfflineConflict,
  getSyncState,
  isRetryableOfflineError,
  resetOfflineSyncStateForTests,
  retryOfflineConflict,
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

beforeEach(() => {
  installFakeIndexedDb()
  resetFakeIndexedDb()
  resetOfflineSyncStateForTests()
  Object.defineProperty(navigator, 'onLine', {
    configurable: true,
    get: () => true,
  })
})

afterEach(() => {
  vi.clearAllMocks()
  resetFakeIndexedDb()
  resetOfflineSyncStateForTests()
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
  it('surfaces a conflict record for permanent 4xx and continues later items (#541)', async () => {
    const bad = await enqueueStepResult({
      projectId: 'proj',
      runId: 'run',
      body: { item_id: 'bad', status: 'passed' },
      caseKey: 'VQA-1',
      caseTitle: 'Login works',
      caseId: 'case-bad',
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
      .mockRejectedValueOnce(new ApiError('already executed', 409, 'conflict'))
      .mockResolvedValueOnce({} as never)

    await syncOfflineQueue()

    expect(createResult).toHaveBeenCalledTimes(2)
    const remaining = await listQueuedStepResults()
    expect(remaining).toHaveLength(1)
    expect(remaining[0].id).toBe(bad.id)
    expect(remaining[0].permanentError).toBe(true)
    expect(getSyncState().pending).toBe(0)

    const conflicts = getSyncState().conflicts
    expect(conflicts).toHaveLength(1)
    expect(conflicts[0]).toMatchObject({
      id: bad.id,
      caseKey: 'VQA-1',
      caseTitle: 'Login works',
      status: 409,
      code: 'conflict',
      message: 'already executed',
    })
  })

  it('does not silently re-queue permanent conflicts into a retry loop', async () => {
    await enqueueStepResult({
      projectId: 'proj',
      runId: 'run',
      body: { item_id: 'x', status: 'passed' },
      caseKey: 'DEMO-9',
    })
    vi.mocked(api.createResult).mockRejectedValue(
      new ApiError('conflict', 409, 'conflict'),
    )

    await syncOfflineQueue()
    await syncOfflineQueue()

    // One attempt total — second sync skips permanentError items.
    expect(vi.mocked(api.createResult)).toHaveBeenCalledTimes(1)
    expect(getSyncState().conflicts).toHaveLength(1)
    expect(await listQueuedStepResults()).toHaveLength(1)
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
    expect(vi.mocked(api.createResult)).toHaveBeenCalledTimes(1)
    expect(getSyncState().conflicts).toHaveLength(0)
  })

  it('retryOfflineConflict clears on success; dismiss removes the toast', async () => {
    await enqueueStepResult({
      projectId: 'proj',
      runId: 'run',
      body: { item_id: 'x', status: 'passed' },
      caseKey: 'VQA-2',
      caseTitle: 'Save',
    })
    vi.mocked(api.createResult).mockRejectedValueOnce(
      new ApiError('conflict', 409, 'conflict'),
    )
    await syncOfflineQueue()
    const id = getSyncState().conflicts[0].id

    vi.mocked(api.createResult).mockResolvedValueOnce({} as never)
    await retryOfflineConflict(id)
    expect(getSyncState().conflicts).toHaveLength(0)
    expect(await listQueuedStepResults()).toHaveLength(0)

    await enqueueStepResult({
      id: 'c2',
      projectId: 'proj',
      runId: 'run',
      body: { item_id: 'y', status: 'failed' },
      caseKey: 'VQA-3',
    })
    vi.mocked(api.createResult).mockRejectedValueOnce(
      new ApiError('gone', 404, 'not_found'),
    )
    await syncOfflineQueue()
    expect(getSyncState().conflicts).toHaveLength(1)
    dismissOfflineConflict(getSyncState().conflicts[0].id)
    await vi.waitFor(async () => {
      expect(getSyncState().conflicts).toHaveLength(0)
    })
  })
})
