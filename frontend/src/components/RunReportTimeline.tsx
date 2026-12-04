import { useEffect, useMemo, useState } from 'react'
import { api, type RunTimelineBar, type RunTimelineReport } from '../api'
import { useI18n } from '../i18n'
import { TestIds, testIdProps } from '../testing'
import { StatusBadge } from './StatusBadge'
import { formatTimestamp } from '../timezone'

type Props = {
  projectId: string
  runId: string
  onSelectCase: (caseId: string) => void
}

function formatDuration(ms: number | null | undefined): string {
  if (ms == null || Number.isNaN(ms)) return '—'
  if (ms < 1000) return `${ms} ms`
  const s = ms / 1000
  if (s < 60) return `${s.toFixed(1)} s`
  const m = Math.floor(s / 60)
  const rem = Math.round(s % 60)
  return `${m}m ${rem}s`
}

function laneKey(bar: RunTimelineBar): string {
  const host = bar.host?.trim() || '—'
  const thread = bar.thread?.trim() || '—'
  return `${host} › ${thread}`
}

export function RunReportTimeline({ projectId, runId, onSelectCase }: Props) {
  const { t } = useI18n()
  const [data, setData] = useState<RunTimelineReport | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [minDuration, setMinDuration] = useState(0)
  const [busy, setBusy] = useState(false)

  useEffect(() => {
    let cancelled = false
    setBusy(true)
    void api
      .getRunTimeline(projectId, runId, {
        limit: 500,
        min_duration_ms: minDuration > 0 ? minDuration : undefined,
      })
      .then((res) => {
        if (!cancelled) {
          setData(res)
          setError(null)
        }
      })
      .catch((err) => {
        if (!cancelled) {
          setError(err instanceof Error ? err.message : String(err))
        }
      })
      .finally(() => {
        if (!cancelled) setBusy(false)
      })
    return () => {
      cancelled = true
    }
  }, [projectId, runId, minDuration])

  const range = useMemo(() => {
    const starts = (data?.bars ?? [])
      .map((b) => (b.started_at ? Date.parse(b.started_at) : NaN))
      .filter((n) => !Number.isNaN(n))
    if (!starts.length) return null
    const ends = (data?.bars ?? []).map((b) => {
      if (b.finished_at) return Date.parse(b.finished_at)
      if (b.started_at && b.duration_ms != null)
        return Date.parse(b.started_at) + b.duration_ms
      return Date.parse(b.started_at!)
    })
    const min = Math.min(...starts)
    const max = Math.max(...ends, min + 1)
    return { min, max, span: Math.max(max - min, 1) }
  }, [data])

  const lanes = useMemo(() => {
    const map = new Map<string, RunTimelineBar[]>()
    for (const bar of data?.bars ?? []) {
      const key = laneKey(bar)
      const list = map.get(key) ?? []
      list.push(bar)
      map.set(key, list)
    }
    return [...map.entries()]
  }, [data])

  return (
    <section
      className="panel run-report-timeline"
      {...testIdProps(TestIds.runReportTimeline)}
    >
      <div className="panel-header compact">
        <h3>{t('reports.timeline')}</h3>
        <label className="timeline-filter">
          <span className="muted">{t('reports.timelineMinDuration')}</span>
          <input
            type="number"
            min={0}
            step={100}
            value={minDuration || ''}
            placeholder="0"
            onChange={(e) =>
              setMinDuration(Math.max(0, Number(e.target.value) || 0))
            }
            {...testIdProps(TestIds.runReportTimelineFilter)}
          />
          <span className="muted">ms</span>
          {data && (
            <span className="muted">
              {t('reports.timelineSelected', {
                count: String(data.bars.length),
                total: String(data.total_attempts),
              })}
            </span>
          )}
        </label>
      </div>
      {busy && <p className="muted">{t('common.loading')}</p>}
      {error && <p className="error">{error}</p>}
      {data && !data.has_timings && (
        <p className="muted" {...testIdProps(TestIds.runReportTimelineEmpty)}>
          {t('reports.timelineNoTimings')}
        </p>
      )}
      {data && !data.bars.length && data.has_timings && (
        <p className="muted" {...testIdProps(TestIds.runReportTimelineEmpty)}>
          {t('reports.timelineEmpty')}
        </p>
      )}
      {data && data.bars.length > 0 && (
        <div className="timeline-scroll">
          {!data.has_timings ? (
            <ul className="timeline-fallback-list">
              {data.bars.map((bar) => (
                <li key={`${bar.result_id}-${bar.attempt_index}`}>
                  <button
                    type="button"
                    className="linkish"
                    onClick={() => onSelectCase(bar.case_id)}
                    {...testIdProps(TestIds.runReportTimelineBar)}
                    aria-label={`${bar.case_key} ${bar.status} attempt ${bar.attempt_index}`}
                  >
                    <StatusBadge status={bar.status} /> {bar.case_key} ·{' '}
                    {bar.case_title}
                    {bar.is_retry ? ` · ${t('reports.timelineRetry')}` : ''}
                    <span className="muted">
                      {' '}
                      ({formatDuration(bar.duration_ms)})
                    </span>
                  </button>
                </li>
              ))}
            </ul>
          ) : (
            lanes.map(([lane, bars]) => (
              <div className="timeline-lane" key={lane}>
                <div className="timeline-lane-label muted">{lane}</div>
                <div className="timeline-lane-track">
                  {bars.map((bar) => {
                    const start = bar.started_at
                      ? Date.parse(bar.started_at)
                      : range!.min
                    const end = bar.finished_at
                      ? Date.parse(bar.finished_at)
                      : start + (bar.duration_ms ?? 0)
                    const left = ((start - range!.min) / range!.span) * 100
                    const width = Math.max(
                      ((Math.max(end, start + 1) - start) / range!.span) * 100,
                      0.8,
                    )
                    return (
                      <button
                        key={`${bar.result_id}-${bar.attempt_index}`}
                        type="button"
                        className={`timeline-bar status-${bar.status.toLowerCase()}${bar.is_retry ? ' is-retry' : ''}`}
                        style={{ left: `${left}%`, width: `${width}%` }}
                        title={`${bar.case_key} · ${bar.status} · ${formatDuration(bar.duration_ms)}${bar.started_at ? ` · ${formatTimestamp(bar.started_at)}` : ''}`}
                        aria-label={`${bar.case_key} ${bar.status}${bar.is_retry ? ' retry' : ''} ${formatDuration(bar.duration_ms)}`}
                        onClick={() => onSelectCase(bar.case_id)}
                        {...testIdProps(TestIds.runReportTimelineBar)}
                      >
                        <StatusBadge status={bar.status} />
                        <span className="timeline-bar-label">
                          {bar.case_key}
                          {bar.is_retry ? ` #${bar.attempt_index}` : ''}
                        </span>
                      </button>
                    )
                  })}
                </div>
              </div>
            ))
          )}
        </div>
      )}
      {data && data.total_attempts > data.limit && (
        <p className="muted">
          {t('reports.timelineCapped', { limit: String(data.limit) })}
        </p>
      )}
    </section>
  )
}
