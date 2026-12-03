/** @vitest-environment jsdom */
import 'fake-indexeddb/auto'
import { afterEach, describe, expect, it } from 'vitest'
import {
  enqueueStepResult,
  listQueuedStepResults,
  removeQueuedStepResult,
  updateQueuedStepResult,
} from './offlineDb'

afterEach(async () => {
  const items = await listQueuedStepResults()
  await Promise.all(items.map((i) => removeQueuedStepResult(i.id)))
})

describe('offlineDb (IndexedDB)', () => {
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
    // Force timestamps so order is deterministic even if Date.now() ties.
    await updateQueuedStepResult({ ...a, createdAt: 1000 })
    await updateQueuedStepResult({ ...b, createdAt: 2000 })

    const listed = await listQueuedStepResults()
    expect(listed.map((x) => x.id)).toEqual([a.id, b.id])
  })
})
