import { useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import {
  api,
  type AutomatedSuite,
  type AutomatedSuitesParams,
  type AutomationRepo,
} from '../api'
import { useAuth } from '../auth'
import { useConfirmDialog } from '../hooks/useConfirmDialog'
import { useI18n } from '../i18n'
import {
  TestIds,
  isSafeEntityKey,
  listItemProps,
  testIdProps,
} from '../testing'
import { formatTimestamp } from '../timezone'
import { CiPipelineLink, CiSourceBadge } from './CiRunBadges'
import { SampleBadge } from './SampleBadge'
import { StatusBadge } from './StatusBadge'

type Props = {
  projectId: string
  iterationId: string
  canDelete?: boolean
  canRerun?: boolean
  onOpenDetails: (suite: AutomatedSuite) => void
  refreshKey?: number
}

function formatDuration(ms: number | null): string {
  if (ms == null) return '—'
  if (ms < 1000) return `${ms}ms`
  const s = ms / 1000
  if (s < 60) return `${s.toFixed(1)}s`
  return `${Math.floor(s / 60)}m ${Math.round(s % 60)}s`
}

export function AutomatedSuitesTable({
  projectId,
  iterationId,
  canDelete,
  canRerun,
  onOpenDetails,
  refreshKey = 0,
}: Props) {
  const { t } = useI18n()
  const { confirmAsync, confirmDialog } = useConfirmDialog()
  const { user, status: authStatus } = useAuth()
  const [items, setItems] = useState<AutomatedSuite[]>([])
  const [total, setTotal] = useState(0)
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [q, setQ] = useState('')
  const [status, setStatus] = useState('')
  const [createdBy, setCreatedBy] = useState('')
  const [sort, setSort] = useState('created_at_desc')
  const [offset, setOffset] = useState(0)
  const limit = 25
  const [busyId, setBusyId] = useState<string | null>(null)
  const [linkedRepos, setLinkedRepos] = useState<AutomationRepo[]>([])
  const [runInCiRepoId, setRunInCiRepoId] = useState('')

  const fmt = (value: string | null | undefined) =>
    formatTimestamp(value, {
      timeZone: user?.timezone,
      instanceTimeZone: authStatus?.default_timezone,
      locale: user?.locale ?? authStatus?.default_locale,
    })

  const load = async (nextOffset = offset) => {
    setLoading(true)
    try {
      const params: AutomatedSuitesParams = {
        limit,
        offset: nextOffset,
        sort,
        q: q.trim() || undefined,
        status: status || undefined,
        created_by: createdBy.trim() || undefined,
      }
      const page = await api.listIterationSuites(projectId, iterationId, params)
      setItems(page.items)
      setTotal(page.total)
      setOffset(nextOffset)
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => {
    void load(0)
    // eslint-disable-next-line react-hooks/exhaustive-deps -- reload on filters / iteration
  }, [projectId, iterationId, sort, refreshKey])

  useEffect(() => {
    let cancelled = false
    void api
      .listAutomationReposForProject(projectId)
      .then((repos) => {
        if (cancelled) return
        setLinkedRepos(repos)
        const preferred =
          repos.find((r) => r.is_default)?.id ?? repos[0]?.id ?? ''
        setRunInCiRepoId(preferred)
      })
      .catch(() => {
        if (!cancelled) {
          setLinkedRepos([])
          setRunInCiRepoId('')
        }
      })
    return () => {
      cancelled = true
    }
  }, [projectId])

  const onDelete = async (suite: AutomatedSuite) => {
    if (!canDelete) return
    const ok = await confirmAsync({
      title: t('executions.delete'),
      message: t('executions.deleteConfirm'),
      confirmLabel: t('common.delete'),
      variant: 'danger',
    })
    if (!ok) return
    setBusyId(suite.id)
    try {
      await api.deleteSuiteRun(projectId, suite.id)
      await load(offset)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusyId(null)
    }
  }

  const onRerun = async (suite: AutomatedSuite) => {
    if (!canRerun) return
    setBusyId(suite.id)
    try {
      await api.rerunSuite(projectId, suite.id)
      await load(0)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusyId(null)
    }
  }

  const onRunInCi = async (suite: AutomatedSuite) => {
    if (!canRerun) return
    setBusyId(suite.id)
    try {
      await api.runInCi(projectId, {
        source_run_id: suite.id,
        run_name: `${suite.name || suite.suite_name || 'Suite'} (CI)`,
        ...(runInCiRepoId ? { repo_id: runInCiRepoId } : {}),
      })
      await load(0)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusyId(null)
    }
  }

  const reportHref = (suite: AutomatedSuite) => {
    const art = suite.artifacts as unknown
    if (Array.isArray(art)) {
      const report = art.find(
        (a) =>
          a &&
          typeof a === 'object' &&
          ('kind' in a
            ? (a as { kind?: string }).kind === 'report' ||
              (a as { kind?: string }).kind === 'html'
            : false) &&
          typeof (a as { url?: string }).url === 'string',
      ) as { url?: string } | undefined
      if (report?.url) return report.url
      const anyUrl = art.find(
        (a) =>
          a &&
          typeof a === 'object' &&
          typeof (a as { url?: string }).url === 'string',
      ) as { url?: string } | undefined
      return anyUrl?.url ?? null
    }
    if (art && typeof art === 'object') {
      const obj = art as Record<string, unknown>
      return (
        (typeof obj.html_report === 'string' && obj.html_report) ||
        (typeof obj.report_url === 'string' && obj.report_url) ||
        (typeof obj.url === 'string' && obj.url) ||
        null
      )
    }
    return null
  }

  return (
    <section
      className="panel"
      aria-label={t('executions.suites')}
      {...testIdProps(TestIds.automatedSuitesTable)}
    >
      <div className="panel-header">
        <h2>{t('executions.suites')}</h2>
        <p
          className="muted"
          style={{ margin: '0.25rem 0 0', fontSize: '0.85rem' }}
          {...testIdProps(TestIds.iterationRunsManualHint)}
        >
          {t('executions.runsManualHint')}
        </p>
      </div>

      <div className="form-row" style={{ marginBottom: '0.75rem' }}>
        <input
          className="search-input"
          placeholder={t('executions.search')}
          value={q}
          onChange={(e) => setQ(e.target.value)}
          aria-label={t('executions.search')}
          {...testIdProps(TestIds.automatedSuitesSearchInput)}
        />
        {linkedRepos.length > 1 ? (
          <label className="field" style={{ margin: 0 }}>
            <span className="sr-only">{t('executions.runInCiRepo')}</span>
            <select
              value={runInCiRepoId}
              onChange={(e) => setRunInCiRepoId(e.target.value)}
              aria-label={t('executions.runInCiRepo')}
              {...testIdProps(TestIds.automatedSuiteRunInCiRepoSelect)}
            >
              {linkedRepos.map((repo) => (
                <option key={repo.id} value={repo.id}>
                  {repo.name}
                  {repo.is_default
                    ? ` (${t('executions.runInCiRepoDefault')})`
                    : ''}
                </option>
              ))}
            </select>
          </label>
        ) : null}
        <select
          className="filter-input"
          value={status}
          onChange={(e) => setStatus(e.target.value)}
          aria-label={t('executions.filterStatus')}
          {...testIdProps(TestIds.automatedSuitesStatusFilter)}
        >
          <option value="">{t('cases.allStatuses')}</option>
          <option value="Ready">{t('status.ready')}</option>
          <option value="Running">{t('status.running')}</option>
          <option value="Passed">{t('status.passed')}</option>
          <option value="Failed">{t('status.failed')}</option>
          <option value="Blocked">{t('status.blocked')}</option>
          <option value="Skipped">{t('status.skipped')}</option>
          <option value="Untestable">{t('status.untestable')}</option>
        </select>
        <input
          className="filter-input"
          placeholder={t('executions.filterCreatedBy')}
          value={createdBy}
          onChange={(e) => setCreatedBy(e.target.value)}
          aria-label={t('executions.filterCreatedBy')}
          {...testIdProps(TestIds.automatedSuitesCreatedByInput)}
        />
        <select
          className="filter-input"
          value={sort}
          onChange={(e) => setSort(e.target.value)}
          aria-label={t('a11y.sort')}
          {...testIdProps(TestIds.automatedSuitesSortSelect)}
        >
          <option value="created_at_desc">{t('executions.sortNewest')}</option>
          <option value="created_at_asc">{t('executions.sortOldest')}</option>
          <option value="name_asc">{t('executions.sortNameAsc')}</option>
          <option value="name_desc">{t('executions.sortNameDesc')}</option>
          <option value="status_asc">{t('executions.colStatus')}</option>
        </select>
        <button
          type="button"
          className="btn secondary"
          disabled={loading}
          onClick={() => void load(0)}
          {...testIdProps(TestIds.automatedSuitesApplyButton)}
        >
          {t('executions.applyFilters')}
        </button>
      </div>

      {error ? (
        <p className="error" {...testIdProps(TestIds.automatedSuitesError)}>
          {error}
        </p>
      ) : null}
      {loading && items.length === 0 ? (
        <p className="muted" {...testIdProps(TestIds.automatedSuitesLoading)}>
          {t('common.loading')}
        </p>
      ) : items.length === 0 ? (
        <p className="muted" {...testIdProps(TestIds.automatedSuitesEmpty)}>
          {t('executions.noSuites')}
        </p>
      ) : (
        <>
          <div className="table-wrap">
            <table className="table">
              <thead>
                <tr>
                  <th>{t('executions.colName')}</th>
                  <th>{t('executions.colStatus')}</th>
                  <th>{t('executions.colCreatedBy')}</th>
                  <th>{t('executions.colCreated')}</th>
                  <th>{t('executions.colDuration')}</th>
                  <th>{t('executions.colCounts')}</th>
                  <th>{t('executions.colActions')}</th>
                </tr>
              </thead>
              <tbody>
                {items.map((suite, index) => {
                  const report = reportHref(suite)
                  return (
                    <tr
                      key={suite.id}
                      {...listItemProps(TestIds.automatedSuiteRow, {
                        entityId: suite.id,
                        // Suite display names often contain spaces — omit entityKey then
                        entityKey: isSafeEntityKey(suite.name)
                          ? suite.name
                          : undefined,
                        index,
                      })}
                    >
                      <td>
                        <Link
                          to={`/executions/runs/${encodeURIComponent(suite.slug || suite.display_id || suite.id)}`}
                          {...testIdProps(TestIds.automatedSuiteNameLink)}
                        >
                          {suite.suite_name || suite.name}
                        </Link>
                        {suite.display_id ? (
                          <div
                            className="muted"
                            {...testIdProps(TestIds.runRowDisplayId)}
                          >
                            {suite.display_id}
                          </div>
                        ) : null}
                        {suite.is_sample ? (
                          <>
                            {' '}
                            <SampleBadge testId="executions-suite-sample-badge" />
                          </>
                        ) : null}
                        <div
                          className="meta-row"
                          style={{ marginTop: '0.25rem' }}
                        >
                          <CiSourceBadge
                            source={suite.source}
                            ciProvider={suite.ci_provider}
                          />
                          <CiPipelineLink
                            pipelineUrl={suite.pipeline_url}
                            jobUrl={suite.job_url}
                          />
                        </div>
                      </td>
                      <td>
                        <StatusBadge
                          status={suite.status}
                          testId="executions-suite-status-badge"
                        />
                      </td>
                      <td>{suite.created_by_name || '—'}</td>
                      <td>{fmt(suite.created_at)}</td>
                      <td>{formatDuration(suite.duration_ms)}</td>
                      <td className="muted">
                        {suite.pass_count}/{suite.fail_count}/{suite.skip_count}
                        /{suite.blocked_count}
                      </td>
                      <td>
                        <div className="exec-row-actions">
                          <button
                            type="button"
                            className="btn secondary"
                            onClick={() => onOpenDetails(suite)}
                            {...testIdProps(
                              TestIds.automatedSuiteDetailsButton,
                            )}
                          >
                            {t('executions.details')}
                          </button>
                          {report ? (
                            <a
                              className="btn secondary"
                              href={report}
                              target="_blank"
                              rel="noreferrer"
                              {...testIdProps(
                                TestIds.automatedSuiteReportButton,
                              )}
                            >
                              {t('executions.report')}
                            </a>
                          ) : null}
                          {canRerun ? (
                            <>
                              <button
                                type="button"
                                className="btn secondary"
                                disabled={busyId === suite.id}
                                onClick={() => void onRerun(suite)}
                                {...testIdProps(
                                  TestIds.automatedSuiteRerunButton,
                                )}
                              >
                                {t('executions.rerun')}
                              </button>
                              <button
                                type="button"
                                className="btn secondary"
                                disabled={busyId === suite.id}
                                onClick={() => void onRunInCi(suite)}
                                {...testIdProps(
                                  TestIds.automatedSuiteRunInCiButton,
                                )}
                              >
                                {t('executions.runInCi')}
                              </button>
                            </>
                          ) : null}
                          {canDelete ? (
                            <button
                              type="button"
                              className="btn secondary"
                              disabled={busyId === suite.id}
                              onClick={() => void onDelete(suite)}
                              {...testIdProps(
                                TestIds.automatedSuiteDeleteButton,
                              )}
                            >
                              {t('executions.delete')}
                            </button>
                          ) : null}
                        </div>
                      </td>
                    </tr>
                  )
                })}
              </tbody>
            </table>
          </div>
          <div className="pager">
            <button
              type="button"
              className="btn secondary"
              disabled={offset <= 0 || loading}
              onClick={() => void load(Math.max(0, offset - limit))}
              {...testIdProps(TestIds.automatedSuitesPrevButton)}
            >
              ←
            </button>
            <span className="muted">
              {offset + 1}–{Math.min(offset + limit, total)} / {total}
            </span>
            <button
              type="button"
              className="btn secondary"
              disabled={loading || offset + limit >= total}
              onClick={() => void load(offset + limit)}
              {...testIdProps(TestIds.automatedSuitesNextButton)}
            >
              →
            </button>
          </div>
        </>
      )}
      {confirmDialog}
    </section>
  )
}
