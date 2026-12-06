import {
  Fragment,
  useCallback,
  useDeferredValue,
  useEffect,
  useMemo,
  useState,
} from 'react'
import { Link, useNavigate, useParams, useSearchParams } from 'react-router-dom'
import {
  api,
  type ResultAttemptDetail,
  type ResultAttemptStep,
  type RunCaseResultExpand,
  type RunCaseResultRow,
  type RunConfigurationView,
  type RunReportDetail as RunReportDetailType,
  type RunResultAttachment,
  type RunResultGroup,
  type RunResultsParams,
  type CaseResultsPage,
  type PassFailTrends,
  type CategoriesReport,
  type ClustersReport,
  type FlakyCase,
  type FlakyReport,
} from '../api'
import { StatusBadge } from '../components/StatusBadge'
import { LogTraceView } from '../components/LogTraceView'
import { RunReportTimeline } from '../components/RunReportTimeline'
import { RunReportCategories } from '../components/RunReportCategories'
import { useBackspaceNavigate } from '../hooks/useBackspaceNavigate'
import { useConfirmDialog } from '../hooks/useConfirmDialog'
import { useProjectPermissions } from '../hooks/useProjectPermissions'
import { useI18n } from '../i18n'
import { TestIds, listChildProps, listItemProps, testIdProps } from '../testing'
import { formatTimestamp } from '../timezone'

type Props = {
  projectId: string | null
  onEnsureProject?: (projectId: string) => void
}

const PAGE_SIZE = 50

function formatDuration(ms: number | null | undefined): string {
  if (ms == null || Number.isNaN(ms)) return '—'
  if (ms < 1000) return `${ms} ms`
  const s = ms / 1000
  if (s < 60) return `${s.toFixed(1)} s`
  const m = Math.floor(s / 60)
  const rem = Math.round(s % 60)
  return `${m}m ${rem}s`
}

function comparisonClass(c: string | null): string {
  if (!c) return ''
  return `comparison-pill comparison-${c}`
}

function legacyStepsAsAttemptSteps(
  expand: RunCaseResultExpand,
): ResultAttemptStep[] {
  return expand.steps.map((s, i) => ({
    id: `legacy-${s.position}`,
    attempt_id: '',
    parent_id: null,
    position: s.position ?? i,
    // Keep action + expected in the title so existing e2e text matches.
    name:
      [s.action, s.expected_result].filter(Boolean).join(' · ') ||
      `Step ${s.position}`,
    status: s.status,
    duration_ms: null,
    message: [s.actual_result, s.comment].filter(Boolean).join(' — '),
    trace: '',
    kind: 'step',
  }))
}

function finalAttemptSteps(expand: RunCaseResultExpand): {
  source: 'attempt' | 'legacy'
  steps: ResultAttemptStep[]
} {
  const attempts = expand.attempts ?? []
  if (attempts.length > 0) {
    const last = attempts.reduce<ResultAttemptDetail>(
      (best, cur) =>
        cur.attempt.attempt_index >= best.attempt.attempt_index ? cur : best,
      attempts[0],
    )
    // Default dual-write attempt often has no nested steps; fall back to
    // legacy result_steps so manual/API posts still show in the expand panel.
    if (last.steps.length > 0) {
      return { source: 'attempt', steps: last.steps }
    }
  }
  return { source: 'legacy', steps: legacyStepsAsAttemptSteps(expand) }
}

function stepsByKind(steps: ResultAttemptStep[]) {
  const setup = steps.filter((s) => s.kind === 'setup')
  const teardown = steps.filter((s) => s.kind === 'teardown')
  const body = steps.filter((s) => s.kind !== 'setup' && s.kind !== 'teardown')
  return { setup, body, teardown }
}

export function RunReportDetail({ projectId, onEnsureProject }: Props) {
  const { runId } = useParams()
  const navigate = useNavigate()
  const [searchParams, setSearchParams] = useSearchParams()
  const { t } = useI18n()
  const { confirmAsync, confirmDialog } = useConfirmDialog()
  const { can } = useProjectPermissions(projectId)
  const canExport = can('export_reports')
  const canAbandon = can('delete_project')
  const canClassify = can('execute_runs')
  const [abandoning, setAbandoning] = useState(false)
  const [expandedSig, setExpandedSig] = useState<string | null>(null)
  const [classifyCategory, setClassifyCategory] = useState('Product defects')
  const [classifying, setClassifying] = useState(false)

  const statusFilter = searchParams.get('status') ?? ''
  const folderFilter = searchParams.get('folder') ?? ''
  const priorityFilter = searchParams.get('priority') ?? ''
  const assigneeFilter = searchParams.get('assignee') ?? ''
  const qFilter = searchParams.get('q') ?? ''
  const configurationFilter = searchParams.get('configuration_id') ?? ''
  const expandCaseId = searchParams.get('expand') ?? ''
  const flakyOnly = searchParams.get('flaky') === '1'
  const sort = searchParams.get('sort') ?? 'key_asc'
  const groupBy =
    (searchParams.get('group_by') as
      'folder' | 'status' | 'behaviour' | 'error_signature' | null) ?? null
  const offset = Number(searchParams.get('offset') ?? '0') || 0

  const deferredQ = useDeferredValue(qFilter)

  const [detail, setDetail] = useState<RunReportDetailType | null>(null)
  const [rows, setRows] = useState<RunCaseResultRow[]>([])
  const [total, setTotal] = useState(0)
  const [groups, setGroups] = useState<RunResultGroup[]>([])
  const [runConfigurations, setRunConfigurations] = useState<
    RunConfigurationView[]
  >([])
  const [expanded, setExpanded] = useState<
    Record<string, RunCaseResultExpand | 'loading' | 'error'>
  >({})
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const [expandTab, setExpandTab] = useState<
    Record<string, 'overview' | 'history' | 'retries'>
  >({})
  const [caseHistory, setCaseHistory] = useState<
    Record<string, CaseResultsPage | 'loading' | 'error'>
  >({})
  const [selectedAttempt, setSelectedAttempt] = useState<
    Record<string, number>
  >({})
  const [trends, setTrends] = useState<PassFailTrends | null>(null)
  const [categoriesReport, setCategoriesReport] =
    useState<CategoriesReport | null>(null)
  const [clustersReport, setClustersReport] = useState<ClustersReport | null>(
    null,
  )
  const [flakyReport, setFlakyReport] = useState<FlakyReport | null>(null)
  const [attachmentPreview, setAttachmentPreview] = useState<{
    id: string
    url: string
    contentType: string
    filename: string
    text?: string
  } | null>(null)

  const goBack = useCallback(() => {
    navigate('/reports')
  }, [navigate])
  useBackspaceNavigate(goBack)

  const patchParams = useCallback(
    (patch: Record<string, string | null>, resetOffset = true) => {
      setSearchParams((prev) => {
        const next = new URLSearchParams(prev)
        for (const [k, v] of Object.entries(patch)) {
          if (v == null || v === '') next.delete(k)
          else next.set(k, v)
        }
        if (resetOffset) next.delete('offset')
        return next
      })
    },
    [setSearchParams],
  )

  const listParams: RunResultsParams = useMemo(
    () => ({
      status: statusFilter || undefined,
      folder: folderFilter || undefined,
      priority: priorityFilter || undefined,
      assignee: assigneeFilter || undefined,
      q: deferredQ || undefined,
      sort,
      limit: PAGE_SIZE,
      offset,
    }),
    [
      statusFilter,
      folderFilter,
      priorityFilter,
      assigneeFilter,
      deferredQ,
      sort,
      offset,
    ],
  )

  const refresh = useCallback(async () => {
    if (!runId) return
    setBusy(true)
    try {
      const byId = await api.getRunById(runId)
      if (byId.project_id !== projectId) {
        onEnsureProject?.(byId.project_id)
        return
      }
      if (!projectId) return
      const d = await api.getRunReportDetail(projectId, runId)
      setDetail(d)
      const [cells, runDetail] = await Promise.all([
        api.listRunConfigurations(projectId, runId).catch(() => []),
        api.getRun(projectId, runId).catch(() => null),
      ])
      setRunConfigurations(cells)
      const map: Record<string, string> = {}
      for (const row of runDetail?.items ?? []) {
        if (row.item.configuration_id) {
          map[row.item.id] = row.item.configuration_id
        }
      }
      if (groupBy) {
        const g = await api.getRunResultGroups(projectId, runId, {
          group_by: groupBy,
          status: listParams.status,
          folder: listParams.folder,
          priority: listParams.priority,
          assignee: listParams.assignee,
          q: listParams.q,
        })
        setGroups(g.groups)
        setRows([])
        setTotal(0)
      } else {
        const page = await api.getRunCaseResults(projectId, runId, listParams)
        const liveFiltered =
          configurationFilter.length > 0
            ? page.items.filter((row) => {
                if (!row.run_item_id) return false
                return map[row.run_item_id] === configurationFilter
              })
            : page.items
        setRows(liveFiltered)
        setTotal(
          configurationFilter.length > 0 ? liveFiltered.length : page.total,
        )
        setGroups([])
      }
      const [tr, cats, cl, flaky] = await Promise.all([
        api.getTrends(projectId, 'run', 20).catch(() => null),
        api
          .getCategories(projectId, { run_id: runId, lookback_runs: 20 })
          .catch(() => null),
        api
          .getClusters(projectId, {
            run_id: runId,
            lookback_runs: 20,
            limit: 50,
          })
          .catch(() => null),
        api.getFlaky(projectId, 20, 100).catch(() => null),
      ])
      setTrends(tr)
      setCategoriesReport(cats)
      setClustersReport(cl)
      setFlakyReport(flaky)
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }, [
    projectId,
    runId,
    groupBy,
    listParams,
    configurationFilter,
    onEnsureProject,
  ])

  useEffect(() => {
    void refresh()
  }, [refresh])

  useEffect(() => {
    return () => {
      if (attachmentPreview?.url) URL.revokeObjectURL(attachmentPreview.url)
    }
  }, [attachmentPreview])

  const openAttachment = async (att: RunResultAttachment) => {
    if (!projectId) return
    try {
      if (attachmentPreview?.url) URL.revokeObjectURL(attachmentPreview.url)
      const blob = await api.getAttachmentBlob(projectId, att.id)
      const url = URL.createObjectURL(blob)
      const isTextish =
        att.content_type.includes('json') ||
        att.content_type.startsWith('text/') ||
        /\.(json|txt|log|md)$/i.test(att.filename)
      const text = isTextish ? await blob.text() : undefined
      let pretty = text
      if (
        text &&
        (att.content_type.includes('json') || /\.json$/i.test(att.filename))
      ) {
        try {
          pretty = JSON.stringify(JSON.parse(text), null, 2)
        } catch {
          pretty = text
        }
      }
      setAttachmentPreview({
        id: att.id,
        url,
        contentType: att.content_type,
        filename: att.filename,
        text: pretty,
      })
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const openCaseExpand = async (caseId: string) => {
    if (!projectId || !runId) return
    if (
      expanded[caseId] &&
      expanded[caseId] !== 'loading' &&
      expanded[caseId] !== 'error'
    ) {
      return
    }
    setExpanded((prev) => ({ ...prev, [caseId]: 'loading' }))
    try {
      const data = await api.getRunCaseExpand(projectId, runId, caseId)
      setExpanded((prev) => ({ ...prev, [caseId]: data }))
      setExpandTab((prev) => ({
        ...prev,
        [caseId]: prev[caseId] ?? 'overview',
      }))
    } catch {
      setExpanded((prev) => ({ ...prev, [caseId]: 'error' }))
    }
  }

  useEffect(() => {
    if (!expandCaseId || !projectId || !runId) return
    void openCaseExpand(expandCaseId)
    // Deep-link reopen only; openCaseExpand closes over latest expand cache.
    // eslint-disable-next-line react-hooks/exhaustive-deps -- expandCaseId / project / run only
  }, [expandCaseId, projectId, runId])

  const loadCaseHistory = async (caseId: string) => {
    if (!projectId) return
    if (caseHistory[caseId] && caseHistory[caseId] !== 'error') return
    setCaseHistory((prev) => ({ ...prev, [caseId]: 'loading' }))
    try {
      const page = await api.listCaseResults(projectId, caseId, { limit: 20 })
      setCaseHistory((prev) => ({ ...prev, [caseId]: page }))
    } catch {
      setCaseHistory((prev) => ({ ...prev, [caseId]: 'error' }))
    }
  }

  const toggleExpand = async (row: RunCaseResultRow) => {
    if (!projectId || !runId) return
    if (expanded[row.case_id]) {
      setExpanded((prev) => {
        const next = { ...prev }
        delete next[row.case_id]
        return next
      })
      return
    }
    await openCaseExpand(row.case_id)
  }

  const onExport = async (format: 'csv' | 'pdf') => {
    if (!projectId || !runId) return
    try {
      await api.downloadReportExport(projectId, {
        format,
        report: 'run_results',
        runId,
        status: statusFilter || undefined,
        folder: folderFilter || undefined,
        priority: priorityFilter || undefined,
        assignee: assigneeFilter || undefined,
        q: qFilter || undefined,
        sort,
      })
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const onAbandon = async () => {
    if (!projectId || !runId) return
    const ok = await confirmAsync({
      title: t('runs.abandon'),
      message: t('runs.abandonConfirm'),
      confirmLabel: t('runs.abandon'),
      variant: 'danger',
    })
    if (!ok) return
    setAbandoning(true)
    try {
      await api.abandonRun(projectId, runId, {
        message: t('runs.abandonedFromReport'),
      })
      await refresh()
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setAbandoning(false)
    }
  }

  const statusIsAbandonable = (s: string) => {
    const v = s.toLowerCase()
    return v === 'in_progress' || v === 'running'
  }

  const flakyByCaseId = useMemo(() => {
    const map = new Map<string, FlakyCase>()
    for (const c of flakyReport?.cases ?? []) {
      map.set(c.case_id, c)
    }
    return map
  }, [flakyReport])

  const flakyInRun = useMemo(() => {
    if (!runId || !flakyReport?.cases.length) return [] as FlakyCase[]
    const rowIds = new Set(rows.map((r) => r.case_id))
    return flakyReport.cases.filter(
      (c) =>
        rowIds.has(c.case_id) ||
        (c.history ?? []).some((h) => h.run_id === runId),
    )
  }, [flakyReport, runId, rows])

  // shortcut: filters the current results page only, add a server flaky= query when runs exceed PAGE_SIZE
  const visibleRows = useMemo(() => {
    if (!flakyOnly) return rows
    return rows.filter((r) => flakyByCaseId.has(r.case_id))
  }, [rows, flakyOnly, flakyByCaseId])

  if (!projectId) {
    return <p className="muted">{t('reports.selectProject')}</p>
  }

  return (
    <div
      className="reports-page run-report-page"
      {...testIdProps(TestIds.reportsRunPage)}
    >
      <nav
        className="breadcrumbs"
        aria-label={t('reports.breadcrumbs')}
        {...testIdProps(TestIds.reportsRunBreadcrumbs)}
      >
        <Link
          to="/reports"
          {...testIdProps(TestIds.reportsRunBreadcrumbReports)}
        >
          {t('reports.title')}
        </Link>
        <span aria-hidden>/</span>
        <span>{detail?.name ?? runId}</span>
      </nav>

      <div className="panel-header">
        <div>
          <h2 {...testIdProps(TestIds.reportsRunTitle)}>
            {detail?.name ?? t('reports.runDetail')}
          </h2>
          <p className="muted">{t('reports.runDetailSubtitle')}</p>
        </div>
        <div className="topbar-actions">
          <button
            type="button"
            className="btn secondary"
            onClick={goBack}
            {...testIdProps(TestIds.reportsRunBack)}
          >
            {t('reports.back')}
          </button>
          <button
            type="button"
            className="btn secondary"
            onClick={() => void refresh()}
            disabled={busy}
            {...testIdProps(TestIds.reportsRunRefresh)}
          >
            {t('reports.refresh')}
          </button>
          {canAbandon && detail && statusIsAbandonable(detail.status) && (
            <button
              type="button"
              className="btn secondary"
              disabled={abandoning}
              onClick={() => void onAbandon()}
              {...testIdProps(TestIds.reportsRunAbandonButton)}
            >
              {abandoning ? t('runs.abandoning') : t('runs.abandon')}
            </button>
          )}
          {canExport && (
            <button
              type="button"
              className="btn secondary"
              onClick={() => void onExport('csv')}
              {...testIdProps(TestIds.reportsRunExportCsv)}
            >
              {t('reports.exportCsv')}
            </button>
          )}
          {canExport && (
            <button
              type="button"
              className="btn"
              onClick={() => void onExport('pdf')}
              {...testIdProps(TestIds.reportsRunExportPdf)}
            >
              {t('reports.exportPdf')}
            </button>
          )}
        </div>
      </div>

      {error && (
        <p className="error" {...testIdProps(TestIds.reportsRunError)}>
          {error}
        </p>
      )}

      {detail && (
        <section
          className="run-report-header panel"
          {...testIdProps(TestIds.reportsRunHeader)}
        >
          <div {...testIdProps(TestIds.runReportOverview)}>
            <dl className="run-meta-grid">
              <div>
                <dt>{t('reports.source')}</dt>
                <dd {...testIdProps(TestIds.reportsRunSource)}>
                  {detail.source_kind === 'manual'
                    ? t('reports.sourceManual')
                    : detail.source_kind === 'ci'
                      ? t('reports.sourceCi')
                      : t('reports.sourceAutomated')}
                  <span className="muted"> ({detail.source})</span>
                </dd>
              </div>
              <div>
                <dt>{t('reports.status')}</dt>
                <dd>
                  <StatusBadge status={detail.status} />
                </dd>
              </div>
              <div>
                <dt>{t('reports.environment')}</dt>
                <dd {...testIdProps(TestIds.reportsRunEnvironment)}>
                  {detail.environment_label ?? '—'}
                </dd>
              </div>
              <div>
                <dt>{t('reports.branch')}</dt>
                <dd {...testIdProps(TestIds.reportsRunBranch)}>
                  {detail.branch ?? '—'}
                </dd>
              </div>
              <div>
                <dt>{t('reports.commit')}</dt>
                <dd {...testIdProps(TestIds.reportsRunCommit)}>
                  {detail.commit ? (
                    <code>{detail.commit.slice(0, 12)}</code>
                  ) : (
                    '—'
                  )}
                </dd>
              </div>
              <div>
                <dt>{t('reports.pipeline')}</dt>
                <dd>
                  {detail.pipeline_url ? (
                    <a
                      href={detail.pipeline_url}
                      target="_blank"
                      rel="noreferrer"
                      {...testIdProps(TestIds.reportsRunPipeline)}
                    >
                      {t('reports.pipelineLink')}
                    </a>
                  ) : (
                    '—'
                  )}
                </dd>
              </div>
              <div>
                <dt>{t('reports.started')}</dt>
                <dd>
                  {detail.started_at ? formatTimestamp(detail.started_at) : '—'}
                </dd>
              </div>
              <div>
                <dt>{t('reports.finished')}</dt>
                <dd>
                  {detail.finished_at
                    ? formatTimestamp(detail.finished_at)
                    : '—'}
                </dd>
              </div>
              <div>
                <dt>{t('reports.duration')}</dt>
                <dd {...testIdProps(TestIds.reportsRunDuration)}>
                  {formatDuration(detail.duration_ms)}
                </dd>
              </div>
              <div>
                <dt>{t('reports.ranBy')}</dt>
                <dd {...testIdProps(TestIds.reportsRunRanBy)}>
                  {detail.created_by_name ?? '—'}
                </dd>
              </div>
            </dl>

            <section
              className="report-kpis"
              aria-label={t('reports.kpis')}
              {...testIdProps(TestIds.reportsRunKpis)}
            >
              <div className="kpi">
                <span className="kpi-label">{t('reports.kpiTotal')}</span>
                <span className="kpi-value">{detail.counts.total}</span>
              </div>
              <div className="kpi">
                <span className="kpi-label">{t('status.passed')}</span>
                <span className="kpi-value">{detail.counts.passed}</span>
              </div>
              <div className="kpi">
                <span className="kpi-label">{t('status.failed')}</span>
                <span className="kpi-value">{detail.counts.failed}</span>
              </div>
              <div
                className="kpi"
                {...testIdProps(TestIds.reportsRunKpiSkipped)}
              >
                <span className="kpi-label">{t('status.skipped')}</span>
                <span className="kpi-value">{detail.counts.skipped}</span>
              </div>
              <div
                className="kpi"
                {...testIdProps(TestIds.reportsRunKpiPassRate)}
              >
                <span className="kpi-label">{t('reports.passRate')}</span>
                <span className="kpi-value">
                  {detail.pass_rate.toFixed(1)}%
                </span>
                <span
                  className="kpi-hint"
                  {...testIdProps(TestIds.reportsRunPassRateHint)}
                >
                  {t('reports.passRateHint')}
                </span>
              </div>
            </section>
          </div>
        </section>
      )}

      <section
        className="panel run-report-filters"
        {...testIdProps(TestIds.reportsRunFilters)}
      >
        <div className="filter-row">
          <label>
            <span className="sr-only">{t('reports.filterStatus')}</span>
            <select
              value={statusFilter}
              onChange={(e) => patchParams({ status: e.target.value || null })}
              {...testIdProps(TestIds.reportsRunFilterStatus)}
            >
              <option value="">{t('reports.filterStatusAll')}</option>
              <option value="passed">{t('status.passed')}</option>
              <option value="failed">{t('status.failed')}</option>
              <option value="blocked">{t('status.blocked')}</option>
              <option value="skipped">{t('status.skipped')}</option>
              <option value="untested">{t('status.untested')}</option>
              <option value="retest">{t('status.retest')}</option>
            </select>
          </label>
          <label>
            <span className="sr-only">{t('reports.filterFolder')}</span>
            <input
              type="search"
              placeholder={t('reports.filterFolder')}
              value={folderFilter}
              onChange={(e) => patchParams({ folder: e.target.value || null })}
              {...testIdProps(TestIds.reportsRunFilterFolder)}
            />
          </label>
          <label>
            <span className="sr-only">{t('reports.filterPriority')}</span>
            <select
              value={priorityFilter}
              onChange={(e) =>
                patchParams({ priority: e.target.value || null })
              }
              {...testIdProps(TestIds.reportsRunFilterPriority)}
            >
              <option value="">{t('reports.filterPriorityAll')}</option>
              <option value="critical">{t('priority.critical')}</option>
              <option value="high">{t('priority.high')}</option>
              <option value="medium">{t('priority.medium')}</option>
              <option value="low">{t('priority.low')}</option>
            </select>
          </label>
          <label>
            <span className="sr-only">{t('reports.filterAssignee')}</span>
            <input
              type="search"
              placeholder={t('reports.filterAssignee')}
              value={assigneeFilter}
              onChange={(e) =>
                patchParams({ assignee: e.target.value || null })
              }
              {...testIdProps(TestIds.reportsRunFilterAssignee)}
            />
          </label>
          <label>
            <span className="sr-only">{t('reports.filterSearch')}</span>
            <input
              type="search"
              placeholder={t('reports.filterSearch')}
              value={qFilter}
              onChange={(e) => patchParams({ q: e.target.value || null })}
              {...testIdProps(TestIds.reportsRunFilterSearch)}
            />
          </label>
          {runConfigurations.length > 0 && (
            <label>
              <span className="sr-only">
                {t('reports.filterConfiguration')}
              </span>
              <select
                value={configurationFilter}
                onChange={(e) =>
                  patchParams({
                    configuration_id: e.target.value || null,
                  })
                }
                {...testIdProps(TestIds.reportsRunFilterConfiguration)}
              >
                <option value="">{t('reports.filterConfigurationAll')}</option>
                {runConfigurations.map((cell) => (
                  <option key={cell.id} value={cell.id}>
                    {cell.label}
                  </option>
                ))}
              </select>
            </label>
          )}
          <label>
            <span className="sr-only">{t('reports.sort')}</span>
            <select
              value={sort}
              onChange={(e) => patchParams({ sort: e.target.value })}
              {...testIdProps(TestIds.reportsRunSort)}
            >
              <option value="key_asc">{t('reports.sortKeyAsc')}</option>
              <option value="key_desc">{t('reports.sortKeyDesc')}</option>
              <option value="title_asc">{t('reports.sortTitleAsc')}</option>
              <option value="status_asc">{t('reports.sortStatusAsc')}</option>
              <option value="duration_desc">
                {t('reports.sortDurationDesc')}
              </option>
              <option value="folder_asc">{t('reports.sortFolderAsc')}</option>
            </select>
          </label>
        </div>
        <div
          className="filter-row group-toggle"
          role="group"
          aria-label={t('reports.grouping')}
          {...testIdProps(TestIds.runReportGroupBy)}
        >
          <button
            type="button"
            className={`btn secondary${!groupBy ? ' active' : ''}`}
            onClick={() => patchParams({ group_by: null })}
            {...testIdProps(TestIds.reportsRunGroupNone)}
          >
            {t('reports.groupNone')}
          </button>
          <button
            type="button"
            className={`btn secondary${groupBy === 'folder' ? ' active' : ''}`}
            onClick={() => patchParams({ group_by: 'folder' })}
            {...testIdProps(TestIds.reportsRunGroupFolder)}
          >
            {t('reports.groupSuites')}
          </button>
          <button
            type="button"
            className={`btn secondary${groupBy === 'behaviour' ? ' active' : ''}`}
            onClick={() => patchParams({ group_by: 'behaviour' })}
            {...testIdProps(TestIds.reportsRunGroupBehaviour)}
          >
            {t('reports.groupBehaviour')}
          </button>
          <button
            type="button"
            className={`btn secondary${groupBy === 'status' ? ' active' : ''}`}
            onClick={() => patchParams({ group_by: 'status' })}
            {...testIdProps(TestIds.reportsRunGroupStatus)}
          >
            {t('reports.groupStatus')}
          </button>
          <button
            type="button"
            className={`btn secondary${groupBy === 'error_signature' ? ' active' : ''}`}
            onClick={() => patchParams({ group_by: 'error_signature' })}
            {...testIdProps(TestIds.reportsRunGroupErrorSignature)}
          >
            {t('reports.groupErrorSignature')}
          </button>
          <button
            type="button"
            className={`btn secondary${flakyOnly ? ' active' : ''}`}
            onClick={() =>
              patchParams({
                flaky: flakyOnly ? null : '1',
                group_by: null,
              })
            }
            {...testIdProps(TestIds.runReportFlakyFilter)}
          >
            {t('reports.runFlakyFilter')}
            {flakyInRun.length > 0 ? ` (${flakyInRun.length})` : ''}
          </button>
        </div>
      </section>

      <section
        className="panel run-report-flaky"
        {...testIdProps(TestIds.runReportFlaky)}
      >
        <div className="panel-header compact">
          <h3>{t('reports.runFlaky')}</h3>
          <Link
            to="/reports"
            {...testIdProps(TestIds.runReportFlakyReportsLink)}
          >
            {t('reports.runFlakyOpenReports')}
          </Link>
        </div>
        <p className="muted">{t('reports.runFlakyHelp')}</p>
        {flakyInRun.length === 0 ? (
          <p className="muted" {...testIdProps(TestIds.runReportFlakyEmpty)}>
            {t('reports.runFlakyEmpty')}
          </p>
        ) : (
          <ul
            className="report-list flaky-list"
            {...testIdProps(TestIds.runReportFlakyList)}
          >
            {flakyInRun.map((c, idx) => (
              <li
                key={`${c.case_id}-${c.identity_key ?? idx}`}
                {...listItemProps(TestIds.runReportFlakyItem, {
                  entityId: c.case_id,
                  entityKey: c.case_key,
                  index: idx,
                })}
              >
                <strong>
                  <Link
                    to={`/cases/${encodeURIComponent(c.case_key)}`}
                    {...listChildProps(TestIds.runReportFlakyItem, 'link')}
                  >
                    {c.case_key}
                  </Link>{' '}
                  — {c.title}
                </strong>
                <span className="muted">
                  {t('reports.flakyScore', {
                    score: c.flake_score.toFixed(2),
                    stability: (1 - (c.instability_score ?? 0)).toFixed(2),
                  })}
                </span>
                <div className="muted flaky-meta">
                  <Link
                    to={`/cases/${encodeURIComponent(c.case_key)}`}
                    {...testIdProps(TestIds.runReportFlakyHistoryLink)}
                  >
                    {t('reports.runFlakyOpenHistory')}
                  </Link>
                </div>
              </li>
            ))}
          </ul>
        )}
      </section>

      {runId && projectId && (
        <RunReportCategories
          categories={categoriesReport}
          clusters={clustersReport}
          busy={busy && !categoriesReport}
          onSelectCase={(caseId) => {
            patchParams({ group_by: null })
            void openCaseExpand(caseId)
          }}
        />
      )}

      {runId && projectId && (
        <RunReportTimeline
          projectId={projectId}
          runId={runId}
          onSelectCase={(caseId) => {
            patchParams({ group_by: null })
            void openCaseExpand(caseId)
          }}
        />
      )}

      {detail && (
        <section
          className="panel run-report-graphs"
          {...testIdProps(TestIds.runReportGraphs)}
        >
          <h3>{t('reports.graphs')}</h3>
          <div className="graphs-grid">
            <div>
              <h4>{t('reports.graphsStatus')}</h4>
              <ul className="graph-status-list">
                <li>
                  {t('status.passed')}: {detail.counts.passed}
                </li>
                <li>
                  {t('status.failed')}: {detail.counts.failed}
                </li>
                <li>
                  {t('status.skipped')}: {detail.counts.skipped}
                </li>
                <li>
                  {t('reports.kpiTotal')}: {detail.counts.total}
                </li>
              </ul>
            </div>
            <div>
              <h4>{t('reports.graphsSeverity')}</h4>
              <ul className="graph-status-list">
                {(['critical', 'high', 'medium', 'low'] as const).map((p) => {
                  const n = rows.filter((r) => r.priority === p).length
                  if (!n) return null
                  return (
                    <li key={p}>
                      {t(`priority.${p}`)}: {n}
                    </li>
                  )
                })}
                {!rows.some((r) =>
                  ['critical', 'high', 'medium', 'low'].includes(r.priority),
                ) && <li className="muted">{t('reports.noResults')}</li>}
              </ul>
            </div>
            <div>
              <h4>{t('reports.graphsDuration')}</h4>
              <ul className="graph-status-list">
                {(() => {
                  const buckets = [
                    { label: '<1s', max: 1000 },
                    { label: '1–5s', max: 5000 },
                    { label: '5–30s', max: 30000 },
                    { label: '≥30s', max: Infinity },
                  ]
                  const counts = buckets.map(() => 0)
                  for (const r of rows) {
                    const ms = r.duration_ms ?? 0
                    const idx = buckets.findIndex((b) => ms < b.max)
                    counts[idx === -1 ? counts.length - 1 : idx] += 1
                  }
                  if (!rows.length) {
                    return <li className="muted">{t('reports.noResults')}</li>
                  }
                  return buckets.map((b, i) => (
                    <li key={b.label}>
                      {b.label}: {counts[i]}
                    </li>
                  ))
                })()}
              </ul>
            </div>
            <div>
              <h4>{t('reports.graphsCategories')}</h4>
              {!categoriesReport?.top?.length && (
                <p className="muted">{t('reports.noResults')}</p>
              )}
              <ul className="graph-status-list">
                {(categoriesReport?.top ?? []).map((c) => (
                  <li key={c.name}>
                    {c.name}: {c.counts.total}
                  </li>
                ))}
              </ul>
            </div>
            <div>
              <h4>{t('reports.graphsTrend')}</h4>
              {!trends?.points?.length && (
                <p className="muted">{t('reports.noResults')}</p>
              )}
              <ul className="graph-status-list">
                {(trends?.points ?? []).slice(0, 20).map((p) => (
                  <li key={p.bucket + (p.run_id ?? '')}>
                    {p.run_name ?? p.bucket}: {p.pass_rate.toFixed(0)}%
                    {p.counts.failed > 0 ? ` · ${p.counts.failed}F` : ''}
                  </li>
                ))}
              </ul>
            </div>
          </div>
        </section>
      )}

      {groupBy ? (
        <section className="panel" {...testIdProps(TestIds.reportsRunGroups)}>
          <h3>{t('reports.groups')}</h3>
          {groupBy === 'behaviour' &&
            groups.length > 0 &&
            groups.every((g) => g.key === 'Unlabelled') && (
              <p
                className="muted"
                {...testIdProps(TestIds.runReportBehavioursEmpty)}
              >
                {t('reports.behavioursEmpty')}
              </p>
            )}
          {!groups.length && <p className="muted">{t('reports.noResults')}</p>}
          <ul className="report-list">
            {groups.map((g, idx) => (
              <li key={g.key}>
                <button
                  type="button"
                  className="group-row"
                  {...listItemProps(TestIds.reportsRunGroupRow, {
                    entityId: `${idx}`,
                    index: idx,
                  })}
                  onClick={() => {
                    if (groupBy === 'error_signature') {
                      setExpandedSig((prev) => (prev === g.key ? null : g.key))
                      return
                    }
                    if (groupBy === 'status') {
                      patchParams({ group_by: null, status: g.key })
                    } else if (groupBy === 'behaviour') {
                      // No dedicated behaviour filter yet — fall back to list.
                      patchParams({
                        group_by: null,
                        q: g.key === 'Unlabelled' ? null : g.key,
                      })
                    } else {
                      patchParams({ group_by: null, folder: g.key })
                    }
                  }}
                >
                  <strong>{g.label}</strong>
                  <span className="muted">
                    {g.counts.total} · {g.pass_rate.toFixed(1)}% ·{' '}
                    {g.counts.passed}P / {g.counts.failed}F
                  </span>
                </button>
                {groupBy === 'error_signature' && expandedSig === g.key && (
                  <div
                    className="group-members"
                    {...testIdProps(TestIds.reportsRunGroupMembers)}
                  >
                    <ul>
                      {(g.members ?? []).map((m, mIdx) => (
                        <li
                          key={m.result_id ?? m.case_id}
                          {...listItemProps(TestIds.reportsRunGroupMember, {
                            entityId: m.case_id,
                            index: mIdx,
                          })}
                        >
                          <button
                            type="button"
                            className="linkish"
                            onClick={() => void openCaseExpand(m.case_id)}
                            {...listChildProps(
                              TestIds.reportsRunGroupMember,
                              'link',
                            )}
                          >
                            {m.case_key}
                          </button>{' '}
                          <span className="muted">
                            {m.case_title} · {m.status}
                          </span>
                        </li>
                      ))}
                    </ul>
                    {canClassify && projectId && runId && (
                      <div className="group-classify-bar">
                        <select
                          className="filter-input"
                          aria-label={t('reports.classifyCategoryPlaceholder')}
                          value={classifyCategory}
                          onChange={(e) => setClassifyCategory(e.target.value)}
                          {...testIdProps(
                            TestIds.reportsRunGroupClassifyCategory,
                          )}
                        >
                          {(
                            categoriesReport?.categories.map((c) => c.name) ?? [
                              'Product defects',
                              'Test defects',
                              'Infrastructure',
                              'Timeout',
                              'Assertion',
                            ]
                          ).map((name) => (
                            <option key={name} value={name}>
                              {name}
                            </option>
                          ))}
                          {!categoriesReport?.categories.some(
                            (c) => c.name === classifyCategory,
                          ) && (
                            <option value={classifyCategory}>
                              {classifyCategory}
                            </option>
                          )}
                        </select>
                        <button
                          type="button"
                          className="btn"
                          disabled={classifying || !classifyCategory.trim()}
                          {...testIdProps(TestIds.reportsRunGroupClassify)}
                          onClick={() => {
                            void (async () => {
                              const category = classifyCategory.trim()
                              if (!category || !projectId || !runId) return
                              const ok = await confirmAsync({
                                title: t('reports.classifyBySignature'),
                                message: t(
                                  'reports.classifyBySignatureConfirm',
                                  {
                                    count: g.counts.total,
                                    category,
                                  },
                                ),
                                confirmLabel: t('common.confirm'),
                              })
                              if (!ok) return
                              setClassifying(true)
                              try {
                                await api.classifyBySignature(
                                  projectId,
                                  runId,
                                  {
                                    signature: g.signature ?? g.key,
                                    category,
                                  },
                                )
                                setError(null)
                                // Refresh categories + groups.
                                const [cats, clusters, nextGroups] =
                                  await Promise.all([
                                    api.getCategories(projectId, {
                                      run_id: runId,
                                      lookback_runs: 20,
                                    }),
                                    api.getClusters(projectId, {
                                      run_id: runId,
                                      lookback_runs: 20,
                                      limit: 50,
                                    }),
                                    api.getRunResultGroups(projectId, runId, {
                                      group_by: 'error_signature',
                                    }),
                                  ])
                                setCategoriesReport(cats)
                                setClustersReport(clusters)
                                setGroups(nextGroups.groups)
                              } catch (err) {
                                setError(
                                  err instanceof Error
                                    ? err.message
                                    : String(err),
                                )
                              } finally {
                                setClassifying(false)
                              }
                            })()
                          }}
                        >
                          {t('reports.classifyBySignature')}
                        </button>
                      </div>
                    )}
                  </div>
                )}
              </li>
            ))}
          </ul>
        </section>
      ) : (
        <section className="panel" {...testIdProps(TestIds.reportsRunResults)}>
          <div className="panel-header compact">
            <h3>
              {t('reports.caseResults')}{' '}
              <span className="muted">
                ({flakyOnly ? visibleRows.length : total})
              </span>
            </h3>
          </div>
          {!visibleRows.length && (
            <p className="muted">{t('reports.noResults')}</p>
          )}
          <div className="table-wrap">
            <table
              className="data-table run-results-table"
              {...testIdProps(TestIds.reportsRunResultsTable)}
            >
              <thead>
                <tr>
                  <th scope="col">{t('reports.colKey')}</th>
                  <th scope="col">{t('reports.colTitle')}</th>
                  <th scope="col">{t('reports.colFolder')}</th>
                  <th scope="col">{t('reports.colStatus')}</th>
                  <th scope="col">{t('reports.colExecutedBy')}</th>
                  <th scope="col">{t('reports.colDuration')}</th>
                  <th scope="col">{t('reports.colComment')}</th>
                  <th scope="col">{t('reports.colArtifacts')}</th>
                  <th scope="col">{t('reports.colDefects')}</th>
                  <th scope="col">{t('reports.colPrevious')}</th>
                </tr>
              </thead>
              <tbody>
                {visibleRows.map((row, rowIdx) => {
                  const exp = expanded[row.case_id]
                  const open = Boolean(exp)
                  const knownFlaky = flakyByCaseId.get(row.case_id)
                  return (
                    <Fragment key={row.case_id}>
                      <tr
                        {...listItemProps(TestIds.reportsRunRow, {
                          entityId: row.case_id,
                          entityKey: row.case_key,
                          index: rowIdx,
                        })}
                        className={open ? 'expanded' : undefined}
                      >
                        <td>
                          <button
                            type="button"
                            className="linkish expand-btn"
                            aria-expanded={open}
                            onClick={() => void toggleExpand(row)}
                            {...listItemProps(TestIds.reportsRunRowExpand, {
                              entityId: row.case_id,
                              entityKey: row.case_key,
                              index: rowIdx,
                            })}
                          >
                            {open ? '▾' : '▸'}
                          </button>{' '}
                          <Link
                            to={`/cases/${encodeURIComponent(row.case_key)}`}
                            {...listItemProps(TestIds.reportsRunRowKey, {
                              entityId: row.case_id,
                              entityKey: row.case_key,
                              index: rowIdx,
                            })}
                          >
                            {row.case_key}
                          </Link>
                        </td>
                        <td>{row.case_title}</td>
                        <td className="muted">{row.folder_path}</td>
                        <td>
                          <StatusBadge status={row.status} />
                          {knownFlaky && (
                            <span
                              className="comparison-pill comparison-flaky"
                              title={t('reports.flakyScore', {
                                score: knownFlaky.flake_score.toFixed(2),
                                stability: (
                                  1 - (knownFlaky.instability_score ?? 0)
                                ).toFixed(2),
                              })}
                              {...testIdProps(TestIds.runReportFlakyBadge)}
                            >
                              {t('reports.runFlakyBadge')}
                            </span>
                          )}
                        </td>
                        <td>{row.executed_by_name ?? row.assignee ?? '—'}</td>
                        <td>{formatDuration(row.duration_ms)}</td>
                        <td className="comment-cell">{row.comment || '—'}</td>
                        <td>
                          {row.attachment_count > 0
                            ? row.attachments
                                .map((a) => a.filename)
                                .join(', ') || String(row.attachment_count)
                            : '—'}
                        </td>
                        <td>
                          {row.defects.length
                            ? row.defects.map((d) => (
                                <a
                                  key={d.id}
                                  href={d.external_url || '#'}
                                  target="_blank"
                                  rel="noreferrer"
                                  {...listChildProps(
                                    TestIds.reportsRunRow,
                                    'defect',
                                  )}
                                >
                                  {d.external_key ?? d.title}
                                </a>
                              ))
                            : row.defect_count || '—'}
                        </td>
                        <td>
                          {row.previous_status ? (
                            <StatusBadge status={row.previous_status} />
                          ) : (
                            '—'
                          )}
                          {row.comparison && (
                            <span
                              className={comparisonClass(row.comparison)}
                              {...listItemProps(TestIds.reportsRunComparison, {
                                entityId: row.case_id,
                                entityKey: row.case_key,
                                index: rowIdx,
                              })}
                            >
                              {t(`reports.comparison.${row.comparison}`)}
                            </span>
                          )}
                        </td>
                      </tr>
                      {open && (
                        <tr
                          className="expand-row"
                          {...listItemProps(TestIds.reportsRunRowDetail, {
                            entityId: row.case_id,
                            entityKey: row.case_key,
                            index: rowIdx,
                          })}
                        >
                          <td colSpan={10}>
                            {exp === 'loading' && (
                              <p className="muted">{t('common.loading')}</p>
                            )}
                            {exp === 'error' && (
                              <p className="error">
                                {t('reports.expandError')}
                              </p>
                            )}
                            {exp && exp !== 'loading' && exp !== 'error' && (
                              <>
                                <div className="expand-tabs" role="tablist">
                                  <button
                                    type="button"
                                    role="tab"
                                    className={`btn secondary${(expandTab[row.case_id] ?? 'overview') === 'overview' ? ' active' : ''}`}
                                    onClick={() =>
                                      setExpandTab((p) => ({
                                        ...p,
                                        [row.case_id]: 'overview',
                                      }))
                                    }
                                    {...testIdProps(
                                      TestIds.runReportExpandTabOverview,
                                    )}
                                  >
                                    {t('reports.expandTabOverview')}
                                  </button>
                                  <button
                                    type="button"
                                    role="tab"
                                    className={`btn secondary${expandTab[row.case_id] === 'history' ? ' active' : ''}`}
                                    onClick={() => {
                                      setExpandTab((p) => ({
                                        ...p,
                                        [row.case_id]: 'history',
                                      }))
                                      void loadCaseHistory(row.case_id)
                                    }}
                                    {...testIdProps(
                                      TestIds.runReportExpandTabHistory,
                                    )}
                                  >
                                    {t('reports.expandTabHistory')}
                                  </button>
                                  <button
                                    type="button"
                                    role="tab"
                                    className={`btn secondary${expandTab[row.case_id] === 'retries' ? ' active' : ''}`}
                                    onClick={() =>
                                      setExpandTab((p) => ({
                                        ...p,
                                        [row.case_id]: 'retries',
                                      }))
                                    }
                                    {...testIdProps(
                                      TestIds.runReportExpandTabRetries,
                                    )}
                                  >
                                    {t('reports.expandTabRetries')}
                                  </button>
                                </div>
                                {(expandTab[row.case_id] ?? 'overview') ===
                                  'history' && (
                                  <div
                                    {...testIdProps(TestIds.runReportHistory)}
                                  >
                                    {caseHistory[row.case_id] === 'loading' && (
                                      <p className="muted">
                                        {t('common.loading')}
                                      </p>
                                    )}
                                    {caseHistory[row.case_id] === 'error' && (
                                      <p className="error">
                                        {t('reports.expandError')}
                                      </p>
                                    )}
                                    {caseHistory[row.case_id] &&
                                      caseHistory[row.case_id] !== 'loading' &&
                                      caseHistory[row.case_id] !== 'error' &&
                                      (() => {
                                        const hist = caseHistory[
                                          row.case_id
                                        ] as CaseResultsPage
                                        const strip = hist.items
                                          .slice(0, 5)
                                          .map((i) => i.result.status)
                                        return (
                                          <>
                                            <p>
                                              {t('reports.historySuccessRate', {
                                                rate: hist.summary.pass_rate.toFixed(
                                                  1,
                                                ),
                                                passed: hist.summary.passed,
                                                total:
                                                  hist.summary.total_results,
                                              })}
                                            </p>
                                            <div
                                              className="history-strip"
                                              {...testIdProps(
                                                TestIds.runReportHistoryStrip,
                                              )}
                                            >
                                              {strip.map((s, i) => (
                                                <StatusBadge
                                                  key={`${s}-${i}`}
                                                  status={s}
                                                />
                                              ))}
                                            </div>
                                            {!hist.items.length && (
                                              <p className="muted">
                                                {t('reports.historyEmpty')}
                                              </p>
                                            )}
                                            <ul className="comment-history">
                                              {hist.items.map((item) => (
                                                <li key={item.result.id}>
                                                  <StatusBadge
                                                    status={item.result.status}
                                                  />{' '}
                                                  <Link
                                                    to={`/reports/runs/${item.result.run_id}`}
                                                    {...testIdProps(
                                                      TestIds.runReportHistoryLink,
                                                    )}
                                                  >
                                                    {item.run_name ??
                                                      item.result.run_id}
                                                  </Link>
                                                  <span className="muted">
                                                    {' '}
                                                    ·{' '}
                                                    {formatTimestamp(
                                                      item.result.executed_at,
                                                    )}
                                                    {item.result.duration_ms !=
                                                    null
                                                      ? ` · ${formatDuration(item.result.duration_ms)}`
                                                      : ''}
                                                  </span>
                                                  {item.result.message && (
                                                    <div
                                                      className="muted"
                                                      title={
                                                        item.result.message
                                                      }
                                                    >
                                                      {item.result.message.slice(
                                                        0,
                                                        120,
                                                      )}
                                                    </div>
                                                  )}
                                                </li>
                                              ))}
                                            </ul>
                                          </>
                                        )
                                      })()}
                                  </div>
                                )}
                                {(expandTab[row.case_id] ?? 'overview') ===
                                  'retries' && (
                                  <div
                                    {...testIdProps(TestIds.runReportRetries)}
                                  >
                                    {(() => {
                                      const attempts = [
                                        ...(exp.attempts ?? []),
                                      ].sort(
                                        (a, b) =>
                                          a.attempt.attempt_index -
                                          b.attempt.attempt_index,
                                      )
                                      const earlier =
                                        attempts.length > 1
                                          ? attempts.slice(0, -1)
                                          : []
                                      if (!earlier.length) {
                                        return (
                                          <p className="muted">
                                            {t('reports.retriesEmpty')}
                                          </p>
                                        )
                                      }
                                      const sel =
                                        selectedAttempt[row.case_id] ??
                                        earlier[0].attempt.attempt_index
                                      const active =
                                        attempts.find(
                                          (a) =>
                                            a.attempt.attempt_index === sel,
                                        ) ?? earlier[0]
                                      return (
                                        <>
                                          <ul className="retry-list">
                                            {earlier.map((a) => (
                                              <li key={a.attempt.id}>
                                                <button
                                                  type="button"
                                                  className={`linkish${sel === a.attempt.attempt_index ? ' active' : ''}`}
                                                  onClick={() =>
                                                    setSelectedAttempt((p) => ({
                                                      ...p,
                                                      [row.case_id]:
                                                        a.attempt.attempt_index,
                                                    }))
                                                  }
                                                  {...testIdProps(
                                                    TestIds.runReportRetryItem,
                                                  )}
                                                >
                                                  <StatusBadge
                                                    status={a.attempt.status}
                                                  />{' '}
                                                  #{a.attempt.attempt_index}
                                                  {a.attempt.started_at
                                                    ? ` · ${formatTimestamp(a.attempt.started_at)}`
                                                    : ''}
                                                  {a.attempt.message
                                                    ? ` — ${a.attempt.message.slice(0, 80)}`
                                                    : ''}
                                                </button>
                                              </li>
                                            ))}
                                          </ul>
                                          <div className="step-section">
                                            <h5>
                                              {t('reports.steps')} #
                                              {active.attempt.attempt_index}
                                            </h5>
                                            <ol className="step-list">
                                              {active.steps.map((s) => (
                                                <li key={s.id}>
                                                  <StatusBadge
                                                    status={s.status}
                                                  />{' '}
                                                  <strong>{s.name}</strong>
                                                  {s.message ? (
                                                    <div className="step-message">
                                                      <LogTraceView
                                                        text={s.message}
                                                        expandCaseId={
                                                          row.case_id
                                                        }
                                                        logId={`retry-${s.id}-msg`}
                                                      />
                                                    </div>
                                                  ) : null}
                                                  {s.trace ? (
                                                    <div className="step-trace">
                                                      <div className="muted">
                                                        {t('logTrace.trace')}
                                                      </div>
                                                      <LogTraceView
                                                        text={s.trace}
                                                        expandCaseId={
                                                          row.case_id
                                                        }
                                                        logId={`retry-${s.id}-trace`}
                                                      />
                                                    </div>
                                                  ) : null}
                                                </li>
                                              ))}
                                            </ol>
                                          </div>
                                        </>
                                      )
                                    })()}
                                  </div>
                                )}
                                {(expandTab[row.case_id] ?? 'overview') ===
                                  'overview' && (
                                  <div className="expand-panels">
                                    {(() => {
                                      const rid = exp.result_id
                                      if (!rid || !categoriesReport) return null
                                      let catName: string | null = null
                                      for (const c of categoriesReport.categories) {
                                        for (const m of c.messages) {
                                          if (
                                            m.results.some(
                                              (r) => r.result_id === rid,
                                            )
                                          ) {
                                            catName = c.name
                                            break
                                          }
                                        }
                                        if (catName) break
                                      }
                                      if (!catName) return null
                                      return (
                                        <p
                                          className="expand-category"
                                          {...testIdProps(
                                            TestIds.runReportExpandCategory,
                                          )}
                                        >
                                          {t('reports.categoryLabel')}:{' '}
                                          <strong>{catName}</strong>
                                        </p>
                                      )
                                    })()}
                                    <div
                                      {...testIdProps(TestIds.runReportSteps)}
                                    >
                                      <h4>{t('reports.steps')}</h4>
                                      {(() => {
                                        const { steps } = finalAttemptSteps(exp)
                                        const attempts = exp.attempts ?? []
                                        const lastAttempt =
                                          attempts.length > 0
                                            ? attempts.reduce(
                                                (best, cur) =>
                                                  cur.attempt.attempt_index >=
                                                  best.attempt.attempt_index
                                                    ? cur
                                                    : best,
                                                attempts[0],
                                              )
                                            : null
                                        const { setup, body, teardown } =
                                          stepsByKind(steps)
                                        const renderSteps = (
                                          title: string,
                                          list: ResultAttemptStep[],
                                        ) =>
                                          list.length > 0 ? (
                                            <div className="step-section">
                                              <h5>{title}</h5>
                                              <ol className="step-list">
                                                {list.map((s) => (
                                                  <li
                                                    key={
                                                      s.id ||
                                                      `${s.position}-${s.name}`
                                                    }
                                                  >
                                                    <StatusBadge
                                                      status={s.status}
                                                    />{' '}
                                                    <strong>{s.name}</strong>
                                                    {s.duration_ms != null && (
                                                      <span className="muted">
                                                        {' '}
                                                        (
                                                        {formatDuration(
                                                          s.duration_ms,
                                                        )}
                                                        )
                                                      </span>
                                                    )}
                                                    {s.message ? (
                                                      <div className="step-message">
                                                        <LogTraceView
                                                          text={s.message}
                                                          expandCaseId={
                                                            row.case_id
                                                          }
                                                          logId={`step-${s.id || s.position}-msg`}
                                                        />
                                                      </div>
                                                    ) : null}
                                                    {s.trace ? (
                                                      <div className="step-trace">
                                                        <div className="muted">
                                                          {t('logTrace.trace')}
                                                        </div>
                                                        <LogTraceView
                                                          text={s.trace}
                                                          expandCaseId={
                                                            row.case_id
                                                          }
                                                          logId={`step-${s.id || s.position}-trace`}
                                                        />
                                                      </div>
                                                    ) : null}
                                                  </li>
                                                ))}
                                              </ol>
                                            </div>
                                          ) : null
                                        return (
                                          <>
                                            {lastAttempt?.attempt.message ? (
                                              <div className="step-section">
                                                <h5>{t('logTrace.message')}</h5>
                                                <LogTraceView
                                                  text={
                                                    lastAttempt.attempt.message
                                                  }
                                                  expandCaseId={row.case_id}
                                                  logId="attempt-msg"
                                                />
                                              </div>
                                            ) : null}
                                            {lastAttempt?.attempt.trace ? (
                                              <div className="step-section">
                                                <h5>{t('logTrace.trace')}</h5>
                                                <LogTraceView
                                                  text={
                                                    lastAttempt.attempt.trace
                                                  }
                                                  expandCaseId={row.case_id}
                                                  logId="attempt-trace"
                                                />
                                              </div>
                                            ) : null}
                                            {renderSteps(
                                              t('reports.stepSetup'),
                                              setup,
                                            )}
                                            {renderSteps(
                                              t('reports.stepBody'),
                                              body,
                                            )}
                                            {renderSteps(
                                              t('reports.stepTeardown'),
                                              teardown,
                                            )}
                                            {!steps.length &&
                                              !lastAttempt?.attempt.message &&
                                              !lastAttempt?.attempt.trace && (
                                                <p className="muted">
                                                  {t('reports.noSteps')}
                                                </p>
                                              )}
                                          </>
                                        )
                                      })()}
                                    </div>
                                    {row.attachments.length > 0 && (
                                      <div>
                                        <h4>{t('reports.attachments')}</h4>
                                        <ul className="attachment-list">
                                          {row.attachments.map((att) => (
                                            <li key={att.id}>
                                              <button
                                                type="button"
                                                className="linkish"
                                                onClick={() =>
                                                  void openAttachment(att)
                                                }
                                                {...testIdProps(
                                                  TestIds.runReportAttachment,
                                                )}
                                              >
                                                {att.filename}
                                                {att.kind
                                                  ? ` (${att.kind})`
                                                  : ''}
                                              </button>
                                              <span className="muted">
                                                {' '}
                                                ·{' '}
                                                {Math.round(
                                                  att.size_bytes / 1024,
                                                )}{' '}
                                                KB
                                              </span>
                                            </li>
                                          ))}
                                        </ul>
                                        {attachmentPreview &&
                                          row.attachments.some(
                                            (a) =>
                                              a.id === attachmentPreview.id,
                                          ) && (
                                            <div
                                              className="attachment-preview"
                                              {...testIdProps(
                                                TestIds.runReportAttachmentPreview,
                                              )}
                                            >
                                              {attachmentPreview.contentType.startsWith(
                                                'image/',
                                              ) ? (
                                                <img
                                                  src={attachmentPreview.url}
                                                  alt={
                                                    attachmentPreview.filename
                                                  }
                                                />
                                              ) : attachmentPreview.text !=
                                                null ? (
                                                <pre className="attachment-json">
                                                  {attachmentPreview.text}
                                                </pre>
                                              ) : (
                                                <a
                                                  href={attachmentPreview.url}
                                                  download={
                                                    attachmentPreview.filename
                                                  }
                                                  {...testIdProps(
                                                    TestIds.runReportAttachmentDownload,
                                                  )}
                                                >
                                                  {t(
                                                    'reports.downloadAttachment',
                                                  )}
                                                </a>
                                              )}
                                            </div>
                                          )}
                                      </div>
                                    )}
                                    <div>
                                      <h4>{t('reports.commentHistory')}</h4>
                                      {!exp.comment_history.length && (
                                        <p className="muted">
                                          {t('reports.noComments')}
                                        </p>
                                      )}
                                      <ul className="comment-history">
                                        {exp.comment_history.map((c, idx) => (
                                          <li key={`${c.result_id}-${idx}`}>
                                            <span className="muted">
                                              {formatTimestamp(c.executed_at)}
                                              {c.executed_by_name
                                                ? ` · ${c.executed_by_name}`
                                                : ''}
                                            </span>
                                            {c.status && (
                                              <StatusBadge status={c.status} />
                                            )}
                                            <div>{c.message || '—'}</div>
                                          </li>
                                        ))}
                                      </ul>
                                    </div>
                                  </div>
                                )}
                              </>
                            )}
                          </td>
                        </tr>
                      )}
                    </Fragment>
                  )
                })}
              </tbody>
            </table>
          </div>
          <div
            className="pagination-row"
            {...testIdProps(TestIds.reportsRunPagination)}
          >
            <button
              type="button"
              className="btn secondary"
              disabled={offset <= 0 || busy}
              onClick={() =>
                patchParams(
                  { offset: String(Math.max(0, offset - PAGE_SIZE)) },
                  false,
                )
              }
              {...testIdProps(TestIds.reportsRunPagePrev)}
            >
              {t('reports.prevPage')}
            </button>
            <span className="muted">
              {total === 0
                ? '0'
                : `${offset + 1}–${Math.min(offset + PAGE_SIZE, total)} / ${total}`}
            </span>
            <button
              type="button"
              className="btn secondary"
              disabled={offset + PAGE_SIZE >= total || busy}
              onClick={() =>
                patchParams({ offset: String(offset + PAGE_SIZE) }, false)
              }
              {...testIdProps(TestIds.reportsRunPageNext)}
            >
              {t('reports.nextPage')}
            </button>
          </div>
        </section>
      )}
      {confirmDialog}
    </div>
  )
}
