/** @vitest-environment jsdom */
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import {
  installFakeIndexedDb,
  resetFakeIndexedDb,
} from '../testing/fakeIndexedDb'
import {
  cacheCase,
  cacheRun,
  enqueueStepResult,
  getCachedCase,
  getCachedRun,
  listQueuedStepResults,
  removeQueuedStepResult,
  updateQueuedStepResult,
} from './offlineDb'

beforeEach(() => {
  installFakeIndexedDb()
  resetFakeIndexedDb()
})

afterEach(() => {
  resetFakeIndexedDb()
})

describe('offlineDb (IndexedDB)', () => {
  it('round-trips case cache through IndexedDB (#432)', async () => {
    const projectId = 'proj-cases'
    const caseId = 'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa'
    const payload = {
      case: { id: caseId, title: 'Cached' },
      steps: [{ id: 1 }],
    }
    expect(await getCachedCase(projectId, caseId)).toBeNull()
    await cacheCase(projectId, caseId, payload)
    expect(await getCachedCase(projectId, caseId)).toEqual(payload)
    expect(await getCachedCase(projectId, 'missing')).toBeNull()
  })

  it('finds a case cached by UUID when looked up by PREFIX-N key (#430)', async () => {
    const projectId = 'proj-offline'
    const caseUuid = '11111111-1111-1111-1111-111111111111'
    const caseKey = 'DEMO-42'
    const payload = {
      case: { id: caseUuid, key: caseKey, title: 'Offline case' },
    }
    await cacheCase(projectId, caseUuid, payload, caseKey)

    const byUuid = await getCachedCase(projectId, caseUuid)
    const byKey = await getCachedCase(projectId, caseKey)
    expect(byUuid).toEqual(payload)
    expect(byKey).toEqual(payload)
  })

  it('round-trips run cache through IndexedDB (#432)', async () => {
    const projectId = 'proj-runs'
    const runId = 'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb'
    const payload = { run: { id: runId, name: 'Nightly' }, items: [] }
    expect(await getCachedRun(projectId, runId)).toBeNull()
    await cacheRun(projectId, runId, payload)
    expect(await getCachedRun(projectId, runId)).toEqual(payload)
    expect(await getCachedRun('other', runId)).toBeNull()
  })

  it('persists, lists, updates, and removes queued step results', async () => {
    const entry = await enqueueStepResult({
      projectId: 'proj-1',
      runId: 'run-1',
      body: {
        item_id: 'item-1',
        step_id: 'step-1',
        status: 'passed',
      },
    })
    expect(entry.id).toBeTruthy()

    const listed = await listQueuedStepResults()
    expect(listed).toHaveLength(1)
    expect(listed[0].id).toBe(entry.id)
    expect(listed[0].projectId).toBe('proj-1')
    expect(listed[0].body.status).toBe('passed')
    expect(listed[0].attempts).toBe(0)

    await updateQueuedStepResult({
      ...listed[0],
      attempts: 2,
      lastError: 'temporary',
    })
    const afterUpdate = await listQueuedStepResults()
    expect(afterUpdate[0].attempts).toBe(2)
    expect(afterUpdate[0].lastError).toBe('temporary')

    await removeQueuedStepResult(entry.id)
    expect(await listQueuedStepResults()).toHaveLength(0)
  })

  it('FIFO order: earlier createdAt comes first', async () => {
    const a = await enqueueStepResult({
      projectId: 'p',
      runId: 'r',
      body: { item_id: 'i1', status: 'passed' },
    })
    const b = await enqueueStepResult({
      projectId: 'p',
      runId: 'r',
      body: { item_id: 'i2', status: 'failed' },
    })
    await updateQueuedStepResult({ ...a, createdAt: 1000 })
    await updateQueuedStepResult({ ...b, createdAt: 2000 })

    const listed = await listQueuedStepResults()
    expect(listed.map((x) => x.id)).toEqual([a.id, b.id])
  })
})
