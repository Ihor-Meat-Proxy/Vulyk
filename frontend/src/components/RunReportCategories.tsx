import { useMemo, useState } from 'react'
import { Link } from 'react-router-dom'
import {
  type CategoriesReport,
  type ClustersReport,
  type FailureCluster,
} from '../api'
import { useI18n } from '../i18n'
import { TestIds, testIdProps } from '../testing'
import { StatusBadge } from './StatusBadge'
import { formatTimestamp } from '../timezone'

type Props = {
  categories: CategoriesReport | null
  clusters: ClustersReport | null
  busy?: boolean
  onSelectCase?: (caseId: string) => void
}

function StatusBar({
  counts,
}: {
  counts: {
    passed: number
    failed: number
    broken: number
    skipped: number
    other: number
  }
}) {
  const total = Math.max(
    counts.passed +
      counts.failed +
      counts.broken +
      counts.skipped +
      counts.other,
    1,
  )
  const seg = (n: number, cls: string) =>
    n > 0 ? (
      <span
        className={`cat-bar-seg ${cls}`}
        style={{ width: `${(n / total) * 100}%` }}
      />
    ) : null
  return (
    <div className="cat-status-bar" aria-hidden>
      {seg(counts.passed, 'passed')}
      {seg(counts.failed, 'failed')}
      {seg(counts.broken, 'broken')}
      {seg(counts.skipped, 'skipped')}
      {seg(counts.other, 'other')}
    </div>
  )
}

export function RunReportCategories({
  categories,
  clusters,
  busy,
  onSelectCase,
}: Props) {
  const { t } = useI18n()
  const [filter, setFilter] = useState<string | null>(null)
  const [openCluster, setOpenCluster] = useState<FailureCluster | null>(null)

  const tree = useMemo(() => {
    const list = categories?.categories ?? []
    if (!filter) return list
    return list.filter((c) => c.name === filter)
  }, [categories, filter])

  const empty = !busy && !categories?.categories?.length

  return (
    <section
      className="panel run-report-categories"
      {...testIdProps(TestIds.runReportCategories)}
    >
      <div className="panel-header compact">
        <h3>{t('reports.categories')}</h3>
      </div>
      {busy && <p className="muted">{t('common.loading')}</p>}
      {empty && (
        <p className="muted" {...testIdProps(TestIds.runReportCategoriesEmpty)}>
          {t('reports.categoriesEmpty')}
        </p>
      )}
      {!empty && categories && (
        <>
          <div
            className="category-chips"
            role="group"
            aria-label={t('reports.categoriesFilter')}
            {...testIdProps(TestIds.runReportCategoriesFilter)}
          >
            <button
              type="button"
              className={`btn secondary${!filter ? ' active' : ''}`}
              onClick={() => setFilter(null)}
              {...testIdProps(TestIds.runReportCategoryChip)}
            >
              {t('reports.categoriesAll')} ({categories.categories.length})
            </button>
            {categories.categories.map((c) => (
              <button
                key={c.name}
                type="button"
                className={`btn secondary${filter === c.name ? ' active' : ''}`}
                onClick={() =>
                  setFilter((prev) => (prev === c.name ? null : c.name))
                }
                {...testIdProps(TestIds.runReportCategoryChip)}
              >
                {c.name} ({c.counts.total})
              </button>
            ))}
          </div>
          <ul className="category-tree">
            {tree.map((cat) => (
              <li
                key={cat.name}
                className="category-node"
                {...testIdProps(TestIds.runReportCategoryNode)}
              >
                <div className="category-node-head">
                  <strong>{cat.name}</strong>
                  <span className="muted">{cat.counts.total}</span>
                  <StatusBar counts={cat.counts} />
                </div>
                <ul className="category-messages">
                  {cat.messages.map((msg) => (
                    <li key={msg.signature}>
                      <div className="category-message-head">
                        <code title={msg.message}>
                          {msg.message.slice(0, 120) || '—'}
                        </code>
                        <StatusBar counts={msg.counts} />
                        <button
                          type="button"
                          className="linkish"
                          onClick={() => {
                            const hit =
                              clusters?.clusters.find(
                                (cl) => cl.signature === msg.signature,
                              ) ?? null
                            setOpenCluster(hit)
                          }}
                          {...testIdProps(TestIds.runReportCategoryClusterBtn)}
                        >
                          {t('reports.categoriesOpenCluster')}
                        </button>
                      </div>
                      <ul className="category-results">
                        {msg.results.map((r) => (
                          <li key={r.result_id}>
                            <StatusBadge status={r.status} />{' '}
                            {r.case_id && onSelectCase ? (
                              <button
                                type="button"
                                className="linkish"
                                onClick={() => onSelectCase(r.case_id!)}
                                {...testIdProps(
                                  TestIds.runReportCategoryResultLink,
                                )}
                              >
                                {r.case_id.slice(0, 8)}…
                              </button>
                            ) : (
                              <Link
                                to={`/reports/runs/${r.run_id}`}
                                {...testIdProps(
                                  TestIds.runReportCategoryResultLink,
                                )}
                              >
                                {r.run_id.slice(0, 8)}…
                              </Link>
                            )}
                            <span className="muted">
                              {' '}
                              · {formatTimestamp(r.executed_at)}
                            </span>
                          </li>
                        ))}
                      </ul>
                    </li>
                  ))}
                </ul>
              </li>
            ))}
          </ul>
        </>
      )}

      {openCluster && (
        <div
          className="category-cluster-panel"
          {...testIdProps(TestIds.runReportCategoryCluster)}
        >
          <div className="panel-header compact">
            <h4>{t('reports.categoriesCluster')}</h4>
            <button
              type="button"
              className="btn secondary"
              onClick={() => setOpenCluster(null)}
              {...testIdProps(TestIds.runReportCategoryClusterClose)}
            >
              {t('common.cancel')}
            </button>
          </div>
          <p className="muted">
            {openCluster.category} · {openCluster.size} ·{' '}
            <code>{openCluster.sample_message.slice(0, 160)}</code>
          </p>
          <ul className="category-results">
            {openCluster.recent.map((o) => (
              <li
                key={o.result_id}
                {...testIdProps(TestIds.runReportCategoryClusterItem)}
              >
                <StatusBadge status={o.status} /> {o.category}{' '}
                <Link
                  to={`/reports/runs/${o.run_id}`}
                  {...testIdProps(TestIds.runReportCategoryClusterRunLink)}
                >
                  {o.run_id.slice(0, 8)}…
                </Link>
                <span className="muted">
                  {' '}
                  · {formatTimestamp(o.executed_at)}
                </span>
                <div className="muted" title={o.message}>
                  {o.message.slice(0, 120)}
                </div>
              </li>
            ))}
          </ul>
        </div>
      )}
    </section>
  )
}
