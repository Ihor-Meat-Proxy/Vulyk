import { useCallback, useEffect, useState } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import {
  api,
  type FlakyReport,
  type PassFailTrends,
  type ProjectDashboard,
  type RequirementCoverageReport,
  type RunSummaryReport,
  type CategoriesReport,
} from '../api'
import { StatusBadge } from '../components/StatusBadge'
import { useProjectPermissions } from '../hooks/useProjectPermissions'
import { useI18n } from '../i18n'
import { TestIds, listChildProps, listItemProps, testIdProps } from '../testing'
import { formatTimestamp } from '../timezone'

type Props = {
  projectId: string | null
}

function pct(n: number) {
  return `${n.toFixed(1)}%`
}

function CountsBar({
  passed,
  failed,
  other,
  runId,
  onSegmentClick,
  segPassedId,
  segFailedId,
  segOtherId,
}: {
  passed: number
  failed: number
  other: number
  runId?: string | null
  onSegmentClick?: (
    status: 'passed' | 'failed' | 'other',
    runId: string,
  ) => void
  segPassedId: string
  segFailedId: string
  segOtherId: string
}) {
  const { t } = useI18n()
  const total = Math.max(passed + failed + other, 1)
  const clickable = Boolean(runId && onSegmentClick)

  const seg = (
    status: 'passed' | 'failed' | 'other',
    count: number,
    className: string,
    testId: string,
  ) => {
    const width = count === 0 ? '0%' : `${(count / total) * 100}%`
    if (!clickable || !runId || count === 0) {
      return (
        <span
          className={`trend-seg ${className}`}
          style={{ width }}
          {...(runId != null
            ? listItemProps(testId, { entityId: runId, index: 0 })
            : testIdProps(testId))}
        />
      )
    }
    return (
      <button
        type="button"
        className={`trend-seg ${className} clickable`}
        style={{ width }}
        aria-label={`${status} ${count}`}
        {...(runId != null
          ? listItemProps(testId, { entityId: runId, index: 0 })
          : testIdProps(testId))}
        onClick={() => onSegmentClick?.(status, runId)}
      />
    )
  }

  const barLabel = `${t('status.passed')} ${passed}, ${t('status.failed')} ${failed}, ${t('reports.other')} ${other}`

  return (
    <div>
      <div
        className="trend-bar"
        role={clickable ? 'group' : 'img'}
        aria-label={barLabel}
      >
        {seg('passed', passed, 'passed', segPassedId)}
        {seg('failed', failed, 'failed', segFailedId)}
        {seg('other', other, 'other', segOtherId)}
      </div>
      <div className="progress-legend">
        <span className="progress-legend-item">
          <span className="progress-legend-swatch passed" aria-hidden />
          {t('status.passed')} {passed}
        </span>
        <span className="progress-legend-item">
          <span className="progress-legend-swatch failed" aria-hidden />
          {t('status.failed')} {failed}
        </span>
        <span
          className="progress-legend-item"
          title={t('reports.otherHint')}
          {...testIdProps(TestIds.reportsOtherLegend)}
        >
          <span className="progress-legend-swatch skipped" aria-hidden />
          {t('reports.other')} {other}
        </span>
      </div>
    </div>
  )
}

export function Reports({ projectId }: Props) {
  const { t } = useI18n()
  const navigate = useNavigate()
  const { can } = useProjectPermissions(projectId)
  const canExport = can('export_reports')
  const [dash, setDash] = useState<ProjectDashboard | null>(null)
  const [trends, setTrends] = useState<PassFailTrends | null>(null)
  const [coverage, setCoverage] = useState<RequirementCoverageReport | null>(
    null,
  )
  const [flaky, setFlaky] = useState<FlakyReport | null>(null)
  const [flakyLookback, setFlakyLookback] = useState(20)
  const [flakyReason, setFlakyReason] = useState<string | null>(null)
  const [categories, setCategories] = useState<CategoriesReport | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)

  const openRun = useCallback(
    (runId: string, status?: string) => {
      const qs = status ? `?status=${encodeURIComponent(status)}` : ''
      navigate(`/reports/runs/${runId}${qs}`)
    },
    [navigate],
  )

  const onSegmentClick = useCallback(
    (bucket: 'passed' | 'failed' | 'other', runId: string) => {
      if (bucket === 'other') {
        openRun(runId)
        return
      }
      openRun(runId, bucket)
    },
    [openRun],
  )

  const refresh = useCallback(async () => {
    if (!projectId) {
      setDash(null)
      setTrends(null)
      setCoverage(null)
      setFlaky(null)
      setCategories(null)
      return
    }
    setBusy(true)
    try {
      const [d, tnd, c, f, cats] = await Promise.all([
        api.getDashboard(projectId),
        api.getTrends(projectId, 'run', 12),
        api.getCoverage(projectId),
        api.getFlaky(projectId, flakyLookback),
        api.getCategories(projectId, { lookback_runs: 20 }).catch(() => null),
      ])
      setDash(d)
      setTrends(tnd)
      setCoverage(c)
      setFlaky(f)
      setCategories(cats)
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }, [projectId, flakyLookback])

  useEffect(() => {
    void refresh()
  }, [refresh])

  if (!projectId) {
    return <p className="muted">{t('reports.selectProject')}</p>
  }

  const onExport = async (
    format: 'csv' | 'pdf',
    report = 'dashboard',
    runId?: string,
  ) => {
    try {
      await api.downloadReportExport(projectId, { format, report, runId })
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  return (
    <div className="reports-page" {...testIdProps(TestIds.reportsPage)}>
      <div className="panel-header">
        <div>
          <h2 {...testIdProps(TestIds.reportsTitle)}>{t('reports.title')}</h2>
          <p className="muted">{t('reports.subtitle')}</p>
        </div>
        <div className="topbar-actions">
          <button
            type="button"
            className="btn secondary"
            onClick={() => void refresh()}
            disabled={busy}
            {...testIdProps(TestIds.reportsRefreshButton)}
          >
            {t('reports.refresh')}
          </button>
          {canExport && (
            <button
              type="button"
              className="btn secondary"
              onClick={() => void onExport('csv')}
              {...testIdProps(TestIds.reportsExportButton)}
            >
              {t('reports.exportCsv')}
            </button>
          )}
          {canExport && (
            <button
              type="button"
              className="btn"
              onClick={() => void onExport('pdf')}
              {...testIdProps(TestIds.reportsExportPdfButton)}
            >
              {t('reports.exportPdf')}
            </button>
          )}
        </div>
      </div>

      {error && (
        <p className="error" {...testIdProps(TestIds.reportsError)}>
          {error}
        </p>
      )}

      {busy && !dash && (
        <p className="muted" {...testIdProps(TestIds.reportsLoading)}>
          {t('common.loading')}
        </p>
      )}

      {dash && (
        <section
          className="report-kpis"
          aria-label={t('reports.kpis')}
          {...testIdProps(TestIds.reportsKpis)}
        >
          <Link
            to="/"
            className="kpi kpi-link"
            {...testIdProps(TestIds.reportsKpiCases)}
          >
            <span className="kpi-label">{t('reports.kpiCases')}</span>
            <span className="kpi-value">{dash.total_cases}</span>
          </Link>
          <Link
            to="/runs"
            className="kpi kpi-link"
            {...testIdProps(TestIds.reportsKpiRuns)}
          >
            <span className="kpi-label">{t('reports.kpiRuns')}</span>
            <span className="kpi-value">{dash.total_runs}</span>
          </Link>
          <Link
            to="/reports/coverage"
            className="kpi kpi-link"
            {...testIdProps(TestIds.reportsKpiRequirements)}
          >
            <span className="kpi-label">{t('reports.kpiRequirements')}</span>
            <span className="kpi-value">{dash.total_requirements}</span>
          </Link>
          <Link
            to="/reports/coverage"
            className="kpi kpi-link"
            {...testIdProps(TestIds.reportsKpiCoverage)}
          >
            <span className="kpi-label">{t('reports.kpiCoverage')}</span>
            <span className="kpi-value">
              {pct(dash.coverage.coverage_percent)}
            </span>
          </Link>
        </section>
      )}

      <div className="reports-grid">
        <section className="panel" {...testIdProps(TestIds.reportsSummaries)}>
          <h3>{t('reports.recentSummaries')}</h3>
          {!dash?.recent_run_summaries.length && (
            <p className="muted" {...testIdProps(TestIds.reportsEmpty)}>
              {t('reports.noRuns')}
            </p>
          )}
          <ul className="report-list">
            {dash?.recent_run_summaries.map((s: RunSummaryReport, idx) => (
              <li key={s.run_id}>
                <div className="report-summary-card">
                  <Link
                    to={`/reports/runs/${s.run_id}`}
                    className="report-summary-link"
                    {...listItemProps(TestIds.reportsRunSummaryItem, {
                      entityId: s.run_id,
                      index: idx,
                    })}
                  >
                    <strong>{s.name}</strong>
                    <span className="muted">
                      {pct(s.pass_rate)} {t('reports.passRateShortHint')} ·{' '}
                      {s.counts.passed}P / {s.counts.failed}F
                      {s.counts.skipped > 0
                        ? ` · ${s.counts.skipped} ${t('status.skipped')}`
                        : ''}
                    </span>
                  </Link>
                  <CountsBar
                    passed={s.counts.passed}
                    failed={s.counts.failed + s.counts.error}
                    other={
                      s.counts.skipped + s.counts.blocked + s.counts.untested
                    }
                    runId={s.run_id}
                    onSegmentClick={onSegmentClick}
                    segPassedId={TestIds.reportsSummarySegPassed}
                    segFailedId={TestIds.reportsSummarySegFailed}
                    segOtherId={TestIds.reportsSummarySegOther}
                  />
                </div>
              </li>
            ))}
          </ul>
        </section>

        <section className="panel" {...testIdProps(TestIds.reportsTrends)}>
          <h3>{t('reports.trends')}</h3>
          {!trends?.points.length && (
            <p className="muted">{t('reports.noTrends')}</p>
          )}
          <ul className="trend-list">
            {trends?.points.map((p, idx) => (
              <li key={`${p.bucket}-${p.run_id ?? idx}`}>
                <div className="trend-row-card">
                  {p.run_id ? (
                    <Link
                      to={`/reports/runs/${p.run_id}`}
                      className="trend-row-link"
                      {...listItemProps(TestIds.reportsTrendItem, {
                        entityId: p.run_id,
                        index: idx,
                      })}
                    >
                      <div className="trend-row">
                        <span>{p.run_name ?? p.bucket}</span>
                        <span className="muted">{pct(p.pass_rate)}</span>
                      </div>
                    </Link>
                  ) : (
                    <div
                      className="trend-row-link is-static"
                      {...listItemProps(TestIds.reportsTrendItem, {
                        entityId: `bucket-${idx}`,
                        index: idx,
                      })}
                    >
                      <div className="trend-row">
                        <span>{p.run_name ?? p.bucket}</span>
                        <span className="muted">{pct(p.pass_rate)}</span>
                      </div>
                    </div>
                  )}
                  <CountsBar
                    passed={p.counts.passed}
                    failed={p.counts.failed + p.counts.error}
                    other={p.counts.skipped + p.counts.blocked}
                    runId={p.run_id}
                    onSegmentClick={onSegmentClick}
                    segPassedId={TestIds.reportsTrendSegPassed}
                    segFailedId={TestIds.reportsTrendSegFailed}
                    segOtherId={TestIds.reportsTrendSegOther}
                  />
                </div>
              </li>
            ))}
          </ul>
          {trends?.points.length ? (
            <table
              className="data-table"
              {...testIdProps(TestIds.reportsTrendsTable)}
            >
              <caption className="sr-only">{t('reports.trendsTable')}</caption>
              <thead>
                <tr>
                  <th scope="col">{t('reports.colRun')}</th>
                  <th scope="col">{t('reports.passRate')}</th>
                  <th scope="col">{t('status.passed')}</th>
                  <th scope="col">{t('status.failed')}</th>
                  <th scope="col">{t('reports.other')}</th>
                </tr>
              </thead>
              <tbody>
                {trends.points.map((p, idx) => (
                  <tr key={`trend-row-${p.bucket}-${p.run_id ?? idx}`}>
                    <th scope="row">{p.run_name ?? p.bucket}</th>
                    <td>{pct(p.pass_rate)}</td>
                    <td>{p.counts.passed}</td>
                    <td>{p.counts.failed + p.counts.error}</td>
                    <td>{p.counts.skipped + p.counts.blocked}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          ) : null}
          <button
            type="button"
            className="btn secondary"
            onClick={() => void onExport('csv', 'trends')}
            {...testIdProps(TestIds.reportsExportTrendsButton)}
          >
            {t('reports.exportTrendsCsv')}
          </button>
        </section>

        <section
          className="panel"
          {...testIdProps(TestIds.reportsCoveragePreview)}
        >
          <h3>{t('reports.coverageByRequirement')}</h3>
          {!coverage?.rows.length && (
            <p className="muted">{t('reports.noRequirements')}</p>
          )}
          <table className="data-table">
            <thead>
              <tr>
                <th>{t('reports.colRequirement')}</th>
                <th>{t('reports.colLinked')}</th>
                <th>{t('status.passed')}</th>
                <th>{t('status.failed')}</th>
                <th>{t('reports.passRate')}</th>
              </tr>
            </thead>
            <tbody>
              {coverage?.rows.map((r) => (
                <tr key={r.requirement_id}>
                  <td>
                    {r.external_key ? `${r.external_key} · ` : ''}
                    {r.title}
                  </td>
                  <td>{r.linked_cases}</td>
                  <td>{r.cases_passed}</td>
                  <td>{r.cases_failed}</td>
                  <td>{pct(r.pass_percent)}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <div className="topbar-actions">
            <Link
              to="/reports/coverage"
              className="btn secondary"
              {...testIdProps(TestIds.reportsCoverageDrilldown)}
            >
              {t('reports.openCoverage')}
            </Link>
            <button
              type="button"
              className="btn secondary"
              onClick={() => void onExport('csv', 'coverage')}
              {...testIdProps(TestIds.reportsExportCoverageButton)}
            >
              {t('reports.exportCoverageCsv')}
            </button>
          </div>
        </section>

        <section className="panel" {...testIdProps(TestIds.reportsCategories)}>
          <h3>{t('reports.categoriesSummary')}</h3>
          <p className="muted">{t('reports.categoriesSummaryHelp')}</p>
          {!categories?.top?.length && (
            <p className="muted">{t('reports.categoriesSummaryEmpty')}</p>
          )}
          <ul className="report-list">
            {(categories?.top ?? []).slice(0, 10).map((c, idx) => (
              <li
                key={c.name}
                {...listItemProps(TestIds.reportsCategoriesItem, {
                  entityId: String(idx),
                  index: idx,
                })}
              >
                <strong>{c.name}</strong>
                <span className="muted">
                  {c.counts.total} · {c.counts.failed}F / {c.counts.broken}B
                </span>
              </li>
            ))}
          </ul>
        </section>

        <section className="panel" {...testIdProps(TestIds.reportsFlaky)}>
          <div className="panel-header compact">
            <h3>{t('reports.flaky')}</h3>
            <label className="flaky-lookback">
              <span className="muted">{t('reports.flakyLookback')}</span>
              <select
                value={flakyLookback}
                onChange={(e) => setFlakyLookback(Number(e.target.value))}
                {...testIdProps(TestIds.reportsFlakyLookback)}
              >
                {[5, 10, 20, 50, 100].map((n) => (
                  <option key={n} value={n}>
                    {n}
                  </option>
                ))}
              </select>
            </label>
          </div>
          <p className="muted">
            {t('reports.flakyHelp', {
              count: String(flaky?.lookback_runs ?? flakyLookback),
            })}
            {flaky?.flake_rate != null
              ? ` · ${t('reports.flakyRate', { rate: (flaky.flake_rate * 100).toFixed(0) })}`
              : ''}
          </p>
          <div
            className="category-chips"
            role="group"
            aria-label={t('reports.flakyReasonFilter')}
            {...testIdProps(TestIds.reportsFlakyReasonFilter)}
          >
            <button
              type="button"
              className={`btn secondary${!flakyReason ? ' active' : ''}`}
              onClick={() => setFlakyReason(null)}
              {...testIdProps(TestIds.reportsFlakyReasonChip)}
            >
              {t('reports.flakyReasonAll')}
            </button>
            {(
              [
                'cross_run',
                'in_run_retry',
                'ingest_marker',
                'history_rule',
              ] as const
            ).map((r) => (
              <button
                key={r}
                type="button"
                className={`btn secondary${flakyReason === r ? ' active' : ''}`}
                title={t(`reports.flakyReasonHint.${r}`)}
                onClick={() =>
                  setFlakyReason((prev) => (prev === r ? null : r))
                }
                {...testIdProps(TestIds.reportsFlakyReasonChip)}
              >
                {t(`reports.flakyReason.${r}`)}
              </button>
            ))}
          </div>
          {!flaky?.cases.length && (
            <p className="muted" {...testIdProps(TestIds.reportsFlakyEmpty)}>
              {t('reports.noFlaky')}
            </p>
          )}
          <ul
            className="report-list flaky-list"
            {...testIdProps(TestIds.reportsFlakyList)}
          >
            {(flaky?.cases ?? [])
              .filter(
                (c) => !flakyReason || (c.reasons ?? []).includes(flakyReason),
              )
              .map((c, idx) => {
                const failRun =
                  (c.history ?? []).find((h) =>
                    ['Failed', 'Broken'].includes(h.status),
                  ) ?? null
                return (
                  <li
                    key={`${c.case_id}-${c.identity_key ?? idx}`}
                    {...listItemProps(TestIds.reportsFlakyItem, {
                      entityId: c.case_id,
                      entityKey: c.case_key,
                      index: idx,
                    })}
                  >
                    <strong>
                      <Link
                        to={`/cases/${encodeURIComponent(c.case_key)}`}
                        {...listChildProps(TestIds.reportsFlakyItem, 'link')}
                      >
                        {c.case_key}
                      </Link>{' '}
                      — {c.title}
                    </strong>
                    <span className="muted">
                      {t('reports.flakyScore', {
                        score: c.flake_score.toFixed(2),
                        stability: (1 - (c.instability_score ?? 0)).toFixed(2),
                      })}{' '}
                      · {c.passes}P / {c.failures}F
                      {(c.broken ?? 0) > 0 ? ` / ${c.broken}B` : ''} ·{' '}
                      {t('reports.flakyRunsSeen', {
                        count: String(c.runs_seen),
                      })}
                      {(c.retries ?? 0) > 0
                        ? ` · ${t('reports.flakyRetries', { count: String(c.retries) })}`
                        : ''}
                    </span>
                    <div
                      className="history-strip"
                      {...testIdProps(TestIds.reportsFlakyHistoryStrip)}
                    >
                      {(c.history?.length
                        ? c.history
                        : c.last_statuses.map((s) => ({ status: s }))
                      )
                        .slice(0, 8)
                        .map((h, i) => (
                          <StatusBadge
                            key={`${'run_id' in h && h.run_id ? h.run_id : h.status}-${i}`}
                            status={h.status}
                          />
                        ))}
                    </div>
                    <div className="muted flaky-meta">
                      {(c.reasons ?? []).map((r) => (
                        <span
                          key={r}
                          className="comparison-pill comparison-flaky"
                          title={t(`reports.flakyReasonHint.${r}`)}
                        >
                          {t(`reports.flakyReason.${r}`)}
                        </span>
                      ))}
                      {c.first_flaky_at && (
                        <span>
                          {' '}
                          · {t('reports.flakyFirst')}:{' '}
                          {formatTimestamp(c.first_flaky_at)}
                        </span>
                      )}
                      {c.last_flaky_at && (
                        <span>
                          {' '}
                          · {t('reports.flakyLast')}:{' '}
                          {formatTimestamp(c.last_flaky_at)}
                        </span>
                      )}
                      {failRun && (
                        <>
                          {' '}
                          ·{' '}
                          <Link
                            to={`/reports/runs/${failRun.run_id}`}
                            {...testIdProps(TestIds.reportsFlakyRunLink)}
                          >
                            {t('reports.flakyOpenFailRun')}
                          </Link>
                        </>
                      )}
                    </div>
                  </li>
                )
              })}
          </ul>
          <button
            type="button"
            className="btn secondary"
            onClick={() => void onExport('csv', 'flaky')}
            {...testIdProps(TestIds.reportsExportFlakyButton)}
          >
            {t('reports.exportFlakyCsv')}
          </button>
        </section>
      </div>
    </div>
  )
}
