import { useEffect, useRef, useState } from 'react'
import { Link, useNavigate, useParams } from 'react-router-dom'
import {
  api,
  isAbortError,
  RESULT_STATUSES,
  type RunItemExecution,
  type TestRunDetail,
} from '../api'
import {
  displayDatasetRow,
  resolveDatasetRowLabels,
  summarizeDatasetValues,
  type DatasetRowLabelInfo,
} from '../lib/datasetRowLabels'
import { resolveRunConfigurationLabels } from '../lib/runConfigurationLabels'
import { CiPipelineLink } from '../components/CiRunBadges'
import {
  FileDefectDialog,
  type FileDefectPrefill,
} from '../components/FileDefectDialog'
import { FileDropZone } from '../components/FileDropZone'
import { StatusActionButton, StatusBadge } from '../components/StatusBadge'
import { useConfirmDialog } from '../hooks/useConfirmDialog'
import { useProjectPermissions } from '../hooks/useProjectPermissions'
import { cacheRun, enqueueStepResult, getCachedRun } from '../pwa/offlineDb'
import { bumpPendingCount, isRetryableOfflineError } from '../pwa/offlineSync'
import { useDocumentTitleEntity } from '../documentTitle'
import { useI18n } from '../i18n'
import { LiveRunUpdateControls } from '../components/LiveRunUpdateControls'
import { enumLabel } from '../i18n/enumLabel'
import {
  countChangedStatuses,
  isLiveRunStatus,
  LIVE_RUN_POLL_MS,
} from '../lib/liveRun'
import {
  loadResultShortcutPrefs,
  matchResultNavShortcut,
  matchResultShortcut,
  resolveResultShortcutKeys,
} from '../lib/resultShortcuts'
import { isEntityUuid, runPath, runRef } from '../lib/runUrls'
import {
  applyUnlessCancelled,
  createStaleGuard,
  type StaleGuard,
} from '../lib/staleGuard'
import { isEditableTarget } from '../platform'
import { TestIds, listChildProps, listItemProps, testIdProps } from '../testing'

type Props = {
  projectId: string | null
  onEnsureProject?: (projectId: string) => void
}

const STEP_STATUSES = RESULT_STATUSES.filter((s) => s !== 'Retest')

function statusLabel(
  t: (key: string, vars?: Record<string, string | number>) => string,
  status: string,
): string {
  const key = `status.${status.charAt(0).toLowerCase()}${status.slice(1)}`
  const translated = t(key)
  return translated === key ? status : translated
}

function fileToBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader()
    reader.onload = () => {
      const result = String(reader.result ?? '')
      const comma = result.indexOf(',')
      resolve(comma >= 0 ? result.slice(comma + 1) : result)
    }
    reader.onerror = () => reject(reader.error ?? new Error('read failed'))
    reader.readAsDataURL(file)
  })
}

function isAbandonableStatus(status: string): boolean {
  const s = status.toLowerCase()
  return s === 'in_progress' || s === 'running'
}

export function RunDetail({ projectId, onEnsureProject }: Props) {
  const { runId } = useParams()
  const navigate = useNavigate()
  const { t } = useI18n()
  const { confirmAsync, confirmDialog } = useConfirmDialog()
  const [defectDialogOpen, setDefectDialogOpen] = useState(false)
  const [defectPrefill, setDefectPrefill] = useState<
    FileDefectPrefill | undefined
  >()
  const { can } = useProjectPermissions(projectId)
  const canAbandon = can('delete_project')
  const [detail, setDetail] = useState<TestRunDetail | null>(null)
  useDocumentTitleEntity(detail?.run.display_id || detail?.run.name)
  const [active, setActive] = useState<RunItemExecution | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [notice, setNotice] = useState<string | null>(null)
  const [fromCache, setFromCache] = useState(false)
  const [loading, setLoading] = useState(true)
  const [assignee, setAssignee] = useState('')
  const [comment, setComment] = useState('')
  const [stepStatuses, setStepStatuses] = useState<string[]>([])
  const [saving, setSaving] = useState(false)
  const [abandoning, setAbandoning] = useState(false)
  const [mobileStep, setMobileStep] = useState(0)
  const [datasetRowLabels, setDatasetRowLabels] = useState<
    Record<string, DatasetRowLabelInfo>
  >({})
  const [configurationLabels, setConfigurationLabels] = useState<
    Record<string, string>
  >({})
  const [configurationFilter, setConfigurationFilter] = useState('')
  const cameraInputRef = useRef<HTMLInputElement>(null)
  /** Skip poll apply while a local save is in flight (avoids clobbering edits). */
  const savingRef = useRef(false)
  savingRef.current = saving
  /** Auto-open first incomplete case once per run for the keyboard loop. */
  const autoSelectRunIdRef = useRef<string | null>(null)
  const activeItemIdRef = useRef<string | null>(null)
  const itemsRef = useRef<TestRunDetail['items']>([])
  const submitStatusRef = useRef<(status: string) => Promise<void>>(
    async () => {},
  )
  const openItemRef = useRef<(itemId: string) => Promise<void>>(async () => {})
  /** Buffer poll snapshots while the operator pauses automatic updates. */
  const [updatesPaused, setUpdatesPaused] = useState(false)
  const [pendingDetail, setPendingDetail] = useState<TestRunDetail | null>(null)
  const updatesPausedRef = useRef(false)
  updatesPausedRef.current = updatesPaused

  const reload = async (guard?: StaleGuard) => {
    if (!projectId || !runId) return
    try {
      const data = await api.getRun(projectId, runId, { signal: guard?.signal })
      applyUnlessCancelled(guard, () => {
        setDetail(data)
        setFromCache(false)
      })
      if (!guard?.isCancelled()) {
        void cacheRun(projectId, runId, data)
        const rowIds = data.items.map((row) => row.item.dataset_row_id)
        if (rowIds.some(Boolean)) {
          void resolveDatasetRowLabels(projectId, rowIds)
            .then((labels) => {
              if (!guard?.isCancelled()) setDatasetRowLabels(labels)
            })
            .catch(() => {
              /* keep queue usable without labels */
            })
        } else {
          setDatasetRowLabels({})
        }
        const hasConfigCells = data.items.some(
          (row) => row.item.configuration_id,
        )
        if (hasConfigCells) {
          void resolveRunConfigurationLabels(projectId, runId)
            .then((labels) => {
              if (!guard?.isCancelled()) setConfigurationLabels(labels)
            })
            .catch(() => {
              /* keep queue usable without labels */
            })
        } else {
          setConfigurationLabels({})
          setConfigurationFilter('')
        }
      }
    } catch (err) {
      if (isAbortError(err) || guard?.isCancelled()) return
      const cached = (await getCachedRun(
        projectId,
        runId,
      )) as TestRunDetail | null
      if (cached) {
        applyUnlessCancelled(guard, () => {
          setDetail(cached)
          setFromCache(true)
          setNotice(t('runs.cachedOffline'))
        })
        return
      }
      throw err
    }
  }

  useEffect(() => {
    if (!runId) {
      setLoading(false)
      return
    }
    const guard = createStaleGuard()
    setLoading(true)
    ;(async () => {
      try {
        const byId = await api.getRunById(runId, { signal: guard.signal })
        if (guard.isCancelled()) return
        if (byId.project_id !== projectId) {
          onEnsureProject?.(byId.project_id)
          return
        }
        if (!projectId) return
        await reload(guard)
        applyUnlessCancelled(guard, () => setError(null))
        if (
          runId &&
          isEntityUuid(runId) &&
          (byId.slug || byId.display_id) &&
          runRef(byId) !== runId
        ) {
          navigate(runPath(byId), { replace: true })
        }
      } catch (err) {
        if (isAbortError(err) || guard.isCancelled()) return
        applyUnlessCancelled(guard, () =>
          setError(err instanceof Error ? err.message : String(err)),
        )
      } finally {
        applyUnlessCancelled(guard, () => setLoading(false))
      }
    })()
    return () => {
      guard.cancel()
    }
  }, [projectId, runId, onEnsureProject, navigate])

  // Poll while the run is live so CI/reporter progress appears without reload.
  const liveStatus = detail?.run.status
  const isLive = isLiveRunStatus(liveStatus)
  useEffect(() => {
    if (!projectId || !runId || !isLive) return
    const guard = createStaleGuard()
    const id = window.setInterval(() => {
      if (savingRef.current) return
      void (async () => {
        try {
          const data = await api.getRun(projectId, runId, {
            signal: guard.signal,
          })
          if (guard.isCancelled() || savingRef.current) return
          applyUnlessCancelled(guard, () => {
            if (updatesPausedRef.current) {
              setPendingDetail(data)
              return
            }
            setPendingDetail(null)
            setDetail(data)
            setFromCache(false)
          })
          if (!updatesPausedRef.current) {
            void cacheRun(projectId, runId, data)
          }
        } catch (err) {
          if (isAbortError(err) || guard.isCancelled()) return
          /* ignore transient poll errors */
        }
      })()
    }, LIVE_RUN_POLL_MS)
    return () => {
      guard.cancel()
      window.clearInterval(id)
    }
  }, [projectId, runId, isLive])

  useEffect(() => {
    if (!isLive) {
      setUpdatesPaused(false)
      setPendingDetail(null)
    }
  }, [isLive])

  const pendingUpdateCount =
    detail && pendingDetail
      ? countChangedStatuses(
          detail.items.map((row) => ({
            id: row.item.id,
            status: row.item.status,
          })),
          pendingDetail.items.map((row) => ({
            id: row.item.id,
            status: row.item.status,
          })),
        )
      : 0

  const applyPendingUpdates = () => {
    if (!pendingDetail || !projectId || !runId) return
    const data = pendingDetail
    setDetail(data)
    setFromCache(false)
    setPendingDetail(null)
    void cacheRun(projectId, runId, data)
  }

  const openItem = async (itemId: string) => {
    if (!projectId || !runId) return
    try {
      const exec = await api.getRunItem(projectId, runId, itemId)
      setActive(exec)
      setAssignee(exec.item.item.assignee ?? '')
      setComment(exec.item.item.comment ?? '')
      setStepStatuses(exec.steps.map(() => 'Untested'))
      setMobileStep(0)
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }
  openItemRef.current = openItem

  const buildBody = (status: string) => {
    if (!active) return null
    return {
      run_item_id: active.item.item.id,
      status,
      message: comment,
      assignee: assignee || null,
      steps: active.steps.map((step, idx) => ({
        step_id: step.id,
        position: step.position,
        action: step.action,
        expected_result: step.expected_result,
        status:
          stepStatuses[idx]?.toLowerCase() === 'untested'
            ? status
            : stepStatuses[idx],
      })),
    }
  }

  const advanceAfterSave = async (currentItemId: string) => {
    if (!projectId || !runId) return
    const data = await api.getRun(projectId, runId)
    setDetail(data)
    setFromCache(false)
    void cacheRun(projectId, runId, data)
    const next = data.items.find(
      (i) =>
        i.item.status.toLowerCase() === 'untested' &&
        i.item.id !== currentItemId,
    )
    if (next) {
      await openItem(next.item.id)
    } else {
      setActive(null)
    }
  }

  const submitStatus = async (status: string) => {
    if (!projectId || !runId || !active) return
    const body = buildBody(status)
    if (!body) return
    setSaving(true)
    setNotice(null)
    const currentId = active.item.item.id
    try {
      const offline = typeof navigator !== 'undefined' && !navigator.onLine
      if (offline) {
        await enqueueStepResult({ projectId, runId, body })
        await bumpPendingCount()
        setNotice(t('runs.savedOffline'))
        // Optimistically mark local active item
        setDetail((prev) => {
          if (!prev) return prev
          return {
            ...prev,
            items: prev.items.map((row) =>
              row.item.id === currentId
                ? { ...row, item: { ...row.item, status } }
                : row,
            ),
          }
        })
        setActive(null)
        setError(null)
        return
      }
      await api.createResult(projectId, runId, body)
      await advanceAfterSave(currentId)
      setError(null)
    } catch (err) {
      // Network / 5xx mid-flight → queue for later. Permanent 4xx stays an error.
      if (!isRetryableOfflineError(err)) {
        setError(err instanceof Error ? err.message : String(err))
        return
      }
      try {
        await enqueueStepResult({ projectId, runId, body })
        await bumpPendingCount()
        setNotice(t('runs.queuedForSync'))
        setActive(null)
        setError(null)
      } catch {
        setError(err instanceof Error ? err.message : String(err))
      }
    } finally {
      setSaving(false)
    }
  }
  submitStatusRef.current = submitStatus

  // Keyboard result loop: P/F/B/S record + advance; j/k or arrows move (#528).
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (savingRef.current) return
      if (isEditableTarget(e.target)) return
      const prefs = loadResultShortcutPrefs()
      const status = matchResultShortcut(e, prefs)
      if (status) {
        if (!activeItemIdRef.current) return
        e.preventDefault()
        void submitStatusRef.current(status)
        return
      }
      const nav = matchResultNavShortcut(e)
      if (!nav) return
      const list = itemsRef.current
      if (list.length === 0) return
      e.preventDefault()
      const currentId = activeItemIdRef.current
      const idx = currentId
        ? list.findIndex((row) => row.item.id === currentId)
        : -1
      let nextIdx: number
      if (nav === 'next') {
        nextIdx = idx < 0 ? 0 : Math.min(list.length - 1, idx + 1)
      } else {
        nextIdx = idx < 0 ? 0 : Math.max(0, idx - 1)
      }
      const next = list[nextIdx]
      if (next && next.item.id !== currentId) {
        void openItemRef.current(next.item.id)
      }
    }
    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [])

  // Open the first incomplete case once so P/F/B/S work without a pointer click.
  useEffect(() => {
    if (!detail || !runId || loading) return
    if (autoSelectRunIdRef.current === runId) return
    if (active) {
      autoSelectRunIdRef.current = runId
      return
    }
    const firstUntested = detail.items.find(
      (row) => row.item.status.toLowerCase() === 'untested',
    )
    const first = firstUntested ?? detail.items[0]
    autoSelectRunIdRef.current = runId
    if (first) void openItemRef.current(first.item.id)
  }, [detail, runId, loading, active])

  const abandonRun = async () => {
    if (!projectId || !runId || !detail) return
    const ok = await confirmAsync({
      title: t('runs.abandon'),
      message: t('runs.abandonConfirm'),
      confirmLabel: t('runs.abandon'),
      variant: 'danger',
    })
    if (!ok) return
    setAbandoning(true)
    setNotice(null)
    try {
      const updated = await api.abandonRun(projectId, runId, {
        message: t('runs.abandonedFromUi'),
      })
      setDetail((prev) => (prev ? { ...prev, run: updated } : prev))
      setNotice(t('runs.abandoned'))
      setError(null)
      void cacheRun(projectId, runId, {
        ...detail,
        run: updated,
      })
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setAbandoning(false)
    }
  }

  const attachNote = async () => {
    if (!projectId || !active?.latest_result) return
    const text = window.btoa(unescape(encodeURIComponent(comment || 'note')))
    await api.createAttachment(projectId, {
      entity_type: 'result',
      entity_id: active.latest_result.result.id,
      filename: 'execution-note.txt',
      content_type: 'text/plain',
      content_base64: text,
    })
    setNotice(t('runs.noteAttached'))
  }

  const attachPhoto = async (file: File) => {
    if (!projectId || !active?.latest_result) {
      setError(t('runs.photoNeedResult'))
      return
    }
    setSaving(true)
    try {
      const content_base64 = await fileToBase64(file)
      await api.createAttachment(projectId, {
        entity_type: 'result',
        entity_id: active.latest_result.result.id,
        filename: file.name || 'capture.jpg',
        content_type: file.type || 'image/jpeg',
        content_base64,
      })
      setNotice(t('runs.photoAttached'))
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setSaving(false)
    }
  }

  if (!projectId) return <p className="muted">{t('cases.selectProject')}</p>
  if (loading) {
    return (
      <p className="muted" {...testIdProps(TestIds.runsLoading)}>
        {t('runs.loading')}
      </p>
    )
  }
  if (error && !detail) {
    return (
      <p className="error" {...testIdProps(TestIds.runDetailError)}>
        {error}
      </p>
    )
  }
  if (!detail) return <p className="muted">{t('runs.notFound')}</p>

  const {
    run,
    progress,
    items: allItems,
    effective_milestone: effectiveMilestone,
    milestone_conflict: milestoneConflict,
  } = detail
  const configOptions = Object.entries(configurationLabels).sort((a, b) =>
    a[1].localeCompare(b[1]),
  )
  const items = configurationFilter
    ? allItems.filter(
        (row) => row.item.configuration_id === configurationFilter,
      )
    : allItems
  itemsRef.current = items
  activeItemIdRef.current = active?.item.item.id ?? null
  const currentStep = active?.steps[mobileStep]
  const shortcutKeys = resolveResultShortcutKeys(loadResultShortcutPrefs())

  const STATUS_ACTION_IDS = {
    Passed: TestIds.executionPassButton,
    Failed: TestIds.executionFailButton,
    Blocked: TestIds.executionBlockButton,
    Skipped: TestIds.executionSkipButton,
  } as const

  return (
    <div
      className={`run-layout${active ? ' run-executing' : ''}`}
      {...testIdProps(TestIds.runDetailPanel)}
    >
      <div className="panel run-queue-panel">
        <p style={{ marginTop: 0 }}>
          <Link to="/runs" {...testIdProps(TestIds.runDetailBackLink)}>
            {t('runs.back')}
          </Link>
        </p>
        <h2 style={{ marginTop: 0 }}>{run.name}</h2>
        {run.display_id ? (
          <p className="muted" style={{ marginTop: 0 }}>
            <span
              {...testIdProps(TestIds.runDisplayId)}
              title={t('runs.displayId')}
            >
              {t('runs.displayId')}: {run.display_id}
            </span>
          </p>
        ) : null}
        {effectiveMilestone ? (
          <p
            className="muted"
            style={{ marginTop: 0 }}
            {...testIdProps(TestIds.runDetailEffectiveMilestone)}
          >
            {t('runs.milestone')}: {effectiveMilestone.name}{' '}
            <span className="badge">
              {effectiveMilestone.source === 'campaign'
                ? t('runs.milestoneSourceCampaign')
                : effectiveMilestone.source === 'plan'
                  ? t('runs.milestoneSourcePlan')
                  : t('runs.milestoneSourceRun')}
            </span>
            {milestoneConflict ? (
              <span
                className="badge"
                {...testIdProps(TestIds.runDetailMilestoneConflict)}
              >
                {t('runs.milestoneConflict')}
              </span>
            ) : null}
          </p>
        ) : null}
        <div className="meta-row">
          <StatusBadge status={run.status} testId="run-detail-status-badge" />
          {isLive && (
            <LiveRunUpdateControls
              paused={updatesPaused}
              pendingCount={pendingUpdateCount}
              onTogglePause={() => {
                if (updatesPaused) {
                  applyPendingUpdates()
                  setUpdatesPaused(false)
                } else {
                  setUpdatesPaused(true)
                }
              }}
              onApply={applyPendingUpdates}
              badgeTestId={TestIds.runDetailLiveBadge}
              pauseTestId={TestIds.runDetailPauseUpdates}
              applyTestId={TestIds.runDetailApplyUpdates}
            />
          )}
          <span {...testIdProps(TestIds.runDetailProgress)}>
            {t('runs.progress', {
              completed: progress.completed,
              total: progress.total,
              percent: progress.percent.toFixed(0),
            })}
          </span>
          <CiPipelineLink pipelineUrl={run.pipeline_url} jobUrl={run.job_url} />
          {fromCache && <span className="badge">{t('runs.cachedBadge')}</span>}
          {canAbandon && isAbandonableStatus(run.status) && (
            <button
              type="button"
              className="btn secondary"
              disabled={abandoning}
              onClick={() => void abandonRun()}
              {...testIdProps(TestIds.runDetailAbandonButton)}
            >
              {abandoning ? t('runs.abandoning') : t('runs.abandon')}
            </button>
          )}
        </div>
        <div
          className="progress-track"
          role="progressbar"
          aria-label={t('a11y.runProgress')}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={Math.round(progress.percent)}
        >
          <div
            className="progress-seg passed"
            style={{ flex: progress.passed || 0.0001 }}
            aria-hidden
          />
          <div
            className="progress-seg failed"
            style={{ flex: progress.failed || 0.0001 }}
            aria-hidden
          />
          <div
            className="progress-seg blocked"
            style={{ flex: progress.blocked || 0.0001 }}
            aria-hidden
          />
          <div
            className="progress-seg skipped"
            style={{ flex: progress.skipped || 0.0001 }}
            aria-hidden
          />
          <div
            className="progress-seg untested"
            style={{ flex: progress.untested || 0.0001 }}
            aria-hidden
          />
        </div>
        <div
          className="progress-legend"
          role="group"
          aria-label={t('a11y.progressLegend')}
        >
          {(
            [
              ['passed', progress.passed],
              ['failed', progress.failed],
              ['blocked', progress.blocked],
              ['skipped', progress.skipped],
              ['untested', progress.untested],
            ] as const
          ).map(([key, count]) => (
            <span key={key} className="progress-legend-item">
              <span className={`progress-legend-swatch ${key}`} aria-hidden />
              {t(`status.${key}`)} {count}
            </span>
          ))}
        </div>

        {error && (
          <p className="error" {...testIdProps(TestIds.runDetailError)}>
            {error}
          </p>
        )}
        {notice && <p className="notice">{notice}</p>}

        {configOptions.length > 0 && (
          <div className="form-row" style={{ marginBottom: '0.75rem' }}>
            <select
              className="filter-input"
              value={configurationFilter}
              onChange={(e) => setConfigurationFilter(e.target.value)}
              aria-label={t('runs.filterConfiguration')}
              {...testIdProps(TestIds.runDetailConfigFilter)}
            >
              <option value="">{t('runs.filterConfigurationAll')}</option>
              {configOptions.map(([id, label]) => (
                <option key={id} value={id}>
                  {label}
                </option>
              ))}
            </select>
          </div>
        )}

        <ul
          className="run-item-list"
          aria-label={t('a11y.runCases')}
          {...testIdProps(TestIds.runDetailCases)}
        >
          {items.map((row, index) => {
            const rowLabel = displayDatasetRow(
              row.item.dataset_row_id
                ? datasetRowLabels[row.item.dataset_row_id]
                : null,
            )
            const configLabel = row.item.configuration_id
              ? configurationLabels[row.item.configuration_id]
              : null
            return (
              <li
                key={row.item.id}
                {...listItemProps(TestIds.runDetailCaseRow, {
                  entityId: row.item.id,
                  entityKey: row.case_key,
                  index,
                })}
              >
                <button
                  type="button"
                  className={`run-item-btn${active?.item.item.id === row.item.id ? ' active' : ''}`}
                  aria-current={
                    active?.item.item.id === row.item.id ? 'true' : undefined
                  }
                  onClick={() => void openItem(row.item.id)}
                  {...listChildProps(TestIds.runDetailCaseRow, 'open')}
                >
                  <span className="badge">{row.case_key}</span>
                  <span className="run-item-title">{row.case_title}</span>
                  {rowLabel ? (
                    <span
                      className="muted"
                      {...testIdProps(TestIds.runDetailDatasetRow)}
                    >
                      {rowLabel}
                    </span>
                  ) : null}
                  {configLabel ? (
                    <span
                      className="muted"
                      {...testIdProps(TestIds.runDetailConfiguration)}
                    >
                      {configLabel}
                    </span>
                  ) : null}
                  <StatusBadge status={row.item.status} />
                </button>
              </li>
            )
          })}
        </ul>

        <div className="run-table-desktop">
          <table className="table">
            <thead>
              <tr>
                <th>{t('runs.colCase')}</th>
                <th>{t('runs.colDataset')}</th>
                <th>{t('runs.colConfiguration')}</th>
                <th>{t('cases.colPriority')}</th>
                <th>{t('runs.colAssignee')}</th>
                <th>{t('runs.colStatus')}</th>
              </tr>
            </thead>
            <tbody>
              {items.map((row, index) => {
                const rowLabel = displayDatasetRow(
                  row.item.dataset_row_id
                    ? datasetRowLabels[row.item.dataset_row_id]
                    : null,
                )
                const configLabel = row.item.configuration_id
                  ? configurationLabels[row.item.configuration_id]
                  : null
                return (
                  <tr
                    key={row.item.id}
                    className={
                      active?.item.item.id === row.item.id
                        ? 'row-active'
                        : undefined
                    }
                    onClick={() => void openItem(row.item.id)}
                    {...listItemProps(TestIds.runDetailCaseRow, {
                      entityId: row.item.id,
                      entityKey: row.case_key,
                      index,
                    })}
                  >
                    <td>
                      <span className="badge">{row.case_key}</span>{' '}
                      {row.case_title}
                    </td>
                    <td {...testIdProps(TestIds.runDetailDatasetRow)}>
                      {rowLabel || '—'}
                    </td>
                    <td {...testIdProps(TestIds.runDetailConfiguration)}>
                      {configLabel || '—'}
                    </td>
                    <td>
                      <span
                        className={`priority-label priority-${row.case_priority}`}
                        {...testIdProps(TestIds.runDetailCasePriority)}
                      >
                        <span
                          className={`priority-bar inline priority-${row.case_priority}`}
                          aria-hidden
                        />
                        {enumLabel(t, 'priority', row.case_priority)}
                      </span>
                    </td>
                    <td>{row.item.assignee || '—'}</td>
                    <td>
                      <StatusBadge status={row.item.status} />
                    </td>
                  </tr>
                )
              })}
            </tbody>
          </table>
        </div>
      </div>

      <div className="panel execution-panel">
        {!active ? (
          <div className="empty">{t('runs.selectCase')}</div>
        ) : (
          <>
            <div className="exec-header">
              <button
                type="button"
                className="btn secondary exec-back"
                onClick={() => setActive(null)}
                {...testIdProps(TestIds.executionBackToQueueButton)}
              >
                {t('runs.backToQueue')}
              </button>
              <h3 style={{ margin: 0 }}>
                <span className="badge">{active.item.case_key}</span>{' '}
                {active.item.case_title}
              </h3>
            </div>
            {(() => {
              const rowId = active.item.item.dataset_row_id
              const fromMap = rowId ? datasetRowLabels[rowId] : null
              const fromResult = active.latest_result?.result.dataset_values
              const label =
                displayDatasetRow(fromMap) ||
                summarizeDatasetValues(fromResult ?? undefined)
              if (!label) return null
              return (
                <p
                  className="muted"
                  style={{ marginTop: 0 }}
                  {...testIdProps(TestIds.executionDatasetRow)}
                >
                  {t('runs.datasetRow')}: {label}
                </p>
              )
            })()}
            {(() => {
              const cfgId = active.item.item.configuration_id
              const label = cfgId ? configurationLabels[cfgId] : null
              if (!label) return null
              return (
                <p
                  className="muted"
                  style={{ marginTop: 0 }}
                  {...testIdProps(TestIds.executionConfiguration)}
                >
                  {t('runs.configuration')}: {label}
                </p>
              )
            })()}
            <div className="form-row">
              <input
                className="filter-input"
                placeholder={t('a11y.placeholder.assignee')}
                value={assignee}
                onChange={(e) => setAssignee(e.target.value)}
                aria-label={t('a11y.assignee')}
                {...testIdProps(TestIds.executionAssigneeInput)}
              />
              <input
                className="search-input"
                placeholder={t('a11y.placeholder.comment')}
                value={comment}
                onChange={(e) => setComment(e.target.value)}
                aria-label={t('a11y.comment')}
                {...testIdProps(TestIds.executionCommentInput)}
              />
            </div>

            {/* Desktop: all steps */}
            <div className="steps steps-desktop">
              {active.steps.map((step, idx) => (
                <div className="step" key={step.id}>
                  <div className="step-num">{idx + 1}</div>
                  <div>
                    <div className="muted" style={{ fontSize: '0.78rem' }}>
                      {t('cases.stepAction')}
                    </div>
                    <div style={{ whiteSpace: 'pre-wrap' }}>{step.action}</div>
                  </div>
                  <div>
                    <div className="muted" style={{ fontSize: '0.78rem' }}>
                      {t('cases.stepExpected')}
                    </div>
                    <div style={{ whiteSpace: 'pre-wrap' }}>
                      {step.expected_result}
                    </div>
                    <select
                      className="filter-input"
                      style={{ marginTop: '0.35rem' }}
                      value={stepStatuses[idx] ?? 'Untested'}
                      aria-label={t('runs.stepStatus', { n: idx + 1 })}
                      onChange={(e) => {
                        const next = [...stepStatuses]
                        next[idx] = e.target.value
                        setStepStatuses(next)
                      }}
                      {...testIdProps(TestIds.executionStepStatusSelect)}
                    >
                      {STEP_STATUSES.map((s) => (
                        <option key={s} value={s}>
                          {statusLabel(t, s)}
                        </option>
                      ))}
                    </select>
                  </div>
                </div>
              ))}
            </div>

            {/* Mobile: one step at a time */}
            {currentStep && (
              <div className="mobile-step-card">
                <div className="mobile-step-meta muted">
                  {t('runs.stepOf', {
                    n: mobileStep + 1,
                    total: active.steps.length,
                  })}
                </div>
                <div className="mobile-step-block">
                  <div className="muted" style={{ fontSize: '0.78rem' }}>
                    {t('cases.stepAction')}
                  </div>
                  <div style={{ whiteSpace: 'pre-wrap' }}>
                    {currentStep.action}
                  </div>
                </div>
                <div className="mobile-step-block">
                  <div className="muted" style={{ fontSize: '0.78rem' }}>
                    {t('cases.stepExpected')}
                  </div>
                  <div style={{ whiteSpace: 'pre-wrap' }}>
                    {currentStep.expected_result}
                  </div>
                </div>
                <select
                  className="filter-input"
                  value={stepStatuses[mobileStep] ?? 'Untested'}
                  aria-label={t('runs.stepStatus', { n: mobileStep + 1 })}
                  onChange={(e) => {
                    const next = [...stepStatuses]
                    next[mobileStep] = e.target.value
                    setStepStatuses(next)
                  }}
                  {...testIdProps(TestIds.executionStepStatusSelect)}
                >
                  {STEP_STATUSES.map((s) => (
                    <option key={s} value={s}>
                      {statusLabel(t, s)}
                    </option>
                  ))}
                </select>
                <div className="mobile-step-nav">
                  <button
                    type="button"
                    className="btn secondary"
                    disabled={mobileStep === 0}
                    onClick={() => setMobileStep((s) => Math.max(0, s - 1))}
                    {...testIdProps(TestIds.executionPrevButton)}
                  >
                    {t('runs.prev')}
                  </button>
                  <button
                    type="button"
                    className="btn secondary"
                    disabled={mobileStep >= active.steps.length - 1}
                    onClick={() =>
                      setMobileStep((s) =>
                        Math.min(active.steps.length - 1, s + 1),
                      )
                    }
                    {...testIdProps(TestIds.executionNextButton)}
                  >
                    {t('common.next')}
                  </button>
                </div>
              </div>
            )}

            <div
              className="exec-actions exec-actions-thumb"
              role="group"
              aria-label={t('a11y.resultStatus')}
            >
              {(['Passed', 'Failed', 'Blocked', 'Skipped'] as const).map(
                (s) => {
                  const keyChar = shortcutKeys[s].toUpperCase()
                  return (
                    <StatusActionButton
                      key={s}
                      status={s}
                      className="thumb-btn"
                      disabled={saving}
                      title={t('runs.resultShortcutTitle', {
                        status: statusLabel(t, s),
                        key: keyChar,
                      })}
                      aria-keyshortcuts={keyChar}
                      onClick={() => void submitStatus(s)}
                      {...testIdProps(STATUS_ACTION_IDS[s])}
                    />
                  )
                },
              )}
            </div>

            {active.history && active.history.length > 0 && (
              <section
                className="result-timeline"
                aria-label={t('a11y.resultHistory')}
              >
                <h4 style={{ marginBottom: '0.35rem' }}>
                  {t('runs.resultHistory')}
                </h4>
                <ol className="timeline-list">
                  {active.history.map((h) => (
                    <li key={h.result.id}>
                      <StatusBadge status={h.result.status} />{' '}
                      <span className="muted">
                        {new Date(h.result.executed_at).toLocaleString()}
                        {h.executed_by_name ? ` · ${h.executed_by_name}` : ''}
                        {h.result.case_version != null
                          ? ` · v${h.result.case_version}`
                          : ''}
                        {h.result.message ? ` — ${h.result.message}` : ''}
                      </span>
                    </li>
                  ))}
                </ol>
              </section>
            )}

            <div className="attach-row">
              <FileDropZone
                accept="image/*"
                capture="environment"
                disabled={saving || !active.latest_result}
                aria-label={t('a11y.attachPhotoDropZone')}
                dropZoneTestId={TestIds.executionAttachDropZone}
                inputTestId={TestIds.executionCameraInput}
                inputRef={cameraInputRef}
                onFiles={(files) => {
                  const file = files[0]
                  if (file) void attachPhoto(file)
                }}
              >
                <button
                  type="button"
                  className="btn secondary"
                  disabled={saving || !active.latest_result}
                  onClick={(e) => {
                    e.preventDefault()
                    cameraInputRef.current?.click()
                  }}
                  {...testIdProps(TestIds.executionCameraButton)}
                >
                  {t('runs.cameraPhoto')}
                </button>
              </FileDropZone>
              {active.latest_result && (
                <button
                  type="button"
                  className="btn secondary"
                  onClick={() => void attachNote()}
                  {...testIdProps(TestIds.executionAttachNoteButton)}
                >
                  {t('runs.attachNote')}
                </button>
              )}
              {active.latest_result &&
              ['failed', 'blocked', 'error'].includes(
                active.latest_result.result.status.toLowerCase(),
              ) &&
              can('create_edit_cases') ? (
                <button
                  type="button"
                  className="btn secondary"
                  onClick={() => {
                    const result = active.latest_result!.result
                    setDefectPrefill({
                      title: `${active.item.case_key}: ${active.item.case_title}`,
                      steps_to_reproduce: result.message || '',
                      result_id: result.id,
                      case_id: result.case_id ?? active.item.item.case_id,
                      case_key: active.item.case_key,
                    })
                    setDefectDialogOpen(true)
                  }}
                  {...testIdProps(TestIds.executionFileDefectButton)}
                >
                  {t('defects.fileFromFailure')}
                </button>
              ) : null}
            </div>
          </>
        )}
      </div>
      {projectId ? (
        <FileDefectDialog
          projectId={projectId}
          open={defectDialogOpen}
          mode="create"
          prefill={defectPrefill}
          onClose={() => setDefectDialogOpen(false)}
          onSaved={() => {
            setNotice(t('defects.fileFromFailure'))
          }}
        />
      ) : null}
      {confirmDialog}
    </div>
  )
}
