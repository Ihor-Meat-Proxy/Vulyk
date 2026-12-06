import { ApiError, api } from '../api'
import {
  listQueuedStepResults,
  removeQueuedStepResult,
  updateQueuedStepResult,
  type QueuedStepResult,
} from './offlineDb'

/** Permanent offline-queue failure awaiting operator action (#541). */
export type OfflineQueueConflict = {
  id: string
  projectId: string
  runId: string
  body: Record<string, unknown>
  caseKey?: string
  caseTitle?: string
  caseId?: string
  status: number
  code: string | null
  message: string
}

export type SyncState = {
  online: boolean
  pending: number
  syncing: boolean
  lastError: string | null
  lastSyncedAt: number | null
  conflicts: OfflineQueueConflict[]
}

type Listener = (state: SyncState) => void

const listeners = new Set<Listener>()

let state: SyncState = {
  online: typeof navigator === 'undefined' ? true : navigator.onLine,
  pending: 0,
  syncing: false,
  lastError: null,
  lastSyncedAt: null,
  conflicts: [],
}

function emit() {
  for (const l of listeners) l(state)
}

export function getSyncState(): SyncState {
  return state
}

export function subscribeSync(listener: Listener): () => void {
  listeners.add(listener)
  listener(state)
  return () => {
    listeners.delete(listener)
  }
}

/**
 * Offline queue should only keep network / 5xx failures.
 * Permanent 4xx (validation, not found, conflict, auth) must not block the queue.
 */
export function isRetryableOfflineError(err: unknown): boolean {
  if (err instanceof ApiError) {
    if (err.status >= 500) return true
    // 408 Request Timeout / 429 Too Many Requests are transient.
    if (err.status === 408 || err.status === 429) return true
    return false
  }
  // fetch failed (TypeError: Failed to fetch) or aborted mid-flight.
  return true
}

function conflictFromItem(
  item: QueuedStepResult,
  err: unknown,
): OfflineQueueConflict {
  const status =
    err instanceof ApiError
      ? err.status
      : typeof item.conflictStatus === 'number'
        ? item.conflictStatus
        : 0
  const code =
    err instanceof ApiError ? err.code || null : (item.conflictCode ?? null)
  const message =
    err instanceof Error
      ? err.message
      : item.lastError ||
        (typeof err === 'string' ? err : String(err ?? 'error'))
  return {
    id: item.id,
    projectId: item.projectId,
    runId: item.runId,
    body: item.body,
    caseKey: item.caseKey,
    caseTitle: item.caseTitle,
    caseId: item.caseId,
    status,
    code,
    message,
  }
}

function conflictsFromQueue(items: QueuedStepResult[]): OfflineQueueConflict[] {
  return items
    .filter((item) => Boolean(item.permanentError))
    .map((item) => conflictFromItem(item, null))
}

async function refreshPendingCount() {
  try {
    const items = await listQueuedStepResults()
    const pending = items.filter((item) => !item.permanentError).length
    state = {
      ...state,
      pending,
      conflicts: conflictsFromQueue(items),
    }
    emit()
  } catch {
    /* ignore */
  }
}

export function dismissOfflineConflict(id: string): void {
  void (async () => {
    await removeQueuedStepResult(id)
    await refreshPendingCount()
  })()
}

/** Manual retry from the conflict toast — never auto-loops. */
export async function retryOfflineConflict(id: string): Promise<void> {
  const conflict = state.conflicts.find((c) => c.id === id)
  if (!conflict) return
  try {
    await api.createResult(conflict.projectId, conflict.runId, conflict.body)
    await removeQueuedStepResult(id)
    await refreshPendingCount()
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err)
    if (!isRetryableOfflineError(err)) {
      const status = err instanceof ApiError ? err.status : 0
      const code = err instanceof ApiError ? err.code || null : null
      await updateQueuedStepResult({
        id: conflict.id,
        projectId: conflict.projectId,
        runId: conflict.runId,
        body: conflict.body,
        createdAt: Date.now(),
        attempts: 0,
        caseKey: conflict.caseKey,
        caseTitle: conflict.caseTitle,
        caseId: conflict.caseId,
        lastError: message,
        permanentError: true,
        conflictStatus: status,
        conflictCode: code ?? undefined,
      })
      await refreshPendingCount()
      return
    }
    // Transient again — clear permanent flag so the normal sweep can retry.
    await updateQueuedStepResult({
      id: conflict.id,
      projectId: conflict.projectId,
      runId: conflict.runId,
      body: conflict.body,
      createdAt: Date.now(),
      attempts: 0,
      caseKey: conflict.caseKey,
      caseTitle: conflict.caseTitle,
      caseId: conflict.caseId,
      lastError: message,
    })
    await refreshPendingCount()
  }
}

export async function syncOfflineQueue(): Promise<void> {
  if (typeof navigator !== 'undefined' && !navigator.onLine) {
    state = { ...state, online: false }
    emit()
    return
  }
  if (state.syncing) return

  state = { ...state, syncing: true, online: true, lastError: null }
  emit()

  let items: QueuedStepResult[]
  try {
    items = await listQueuedStepResults()
  } catch (err) {
    state = {
      ...state,
      syncing: false,
      lastError: err instanceof Error ? err.message : String(err),
    }
    emit()
    return
  }

  let lastError: string | null = null
  for (const item of items) {
    if (item.permanentError) continue
    try {
      await api.createResult(item.projectId, item.runId, item.body)
      await removeQueuedStepResult(item.id)
    } catch (err) {
      const message = err instanceof Error ? err.message : String(err)
      if (!isRetryableOfflineError(err)) {
        // Keep the payload in IndexedDB (reload still shows the toast) but
        // mark it permanent so the sweep never tight-loops on it.
        const status = err instanceof ApiError ? err.status : 0
        const code = err instanceof ApiError ? err.code || null : null
        await updateQueuedStepResult({
          ...item,
          attempts: item.attempts + 1,
          lastError: message,
          permanentError: true,
          conflictStatus: status,
          conflictCode: code ?? undefined,
        })
        lastError = message
        continue
      }
      await updateQueuedStepResult({
        ...item,
        attempts: item.attempts + 1,
        lastError: message,
      })
      lastError = message
      break
    }
  }

  await refreshPendingCount()
  state = {
    ...state,
    syncing: false,
    lastError,
    lastSyncedAt: Date.now(),
  }
  emit()
}

export function startOfflineSyncWatch(): () => void {
  void refreshPendingCount()

  const onOnline = () => {
    state = { ...state, online: true }
    emit()
    void syncOfflineQueue()
  }
  const onOffline = () => {
    state = { ...state, online: false }
    emit()
  }

  window.addEventListener('online', onOnline)
  window.addEventListener('offline', onOffline)

  if (navigator.onLine) {
    void syncOfflineQueue()
  }

  return () => {
    window.removeEventListener('online', onOnline)
    window.removeEventListener('offline', onOffline)
  }
}

export async function bumpPendingCount(): Promise<void> {
  await refreshPendingCount()
}

/** Test helper — clears module sync state between vitest cases. */
export function resetOfflineSyncStateForTests(): void {
  state = {
    online: typeof navigator === 'undefined' ? true : navigator.onLine,
    pending: 0,
    syncing: false,
    lastError: null,
    lastSyncedAt: null,
    conflicts: [],
  }
  emit()
}
