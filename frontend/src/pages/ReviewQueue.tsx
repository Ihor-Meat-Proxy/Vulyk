import { useCallback, useEffect, useMemo, useState } from 'react'
import { Link } from 'react-router-dom'
import {
  api,
  type LlmConfig,
  type ReviewQueueItem,
  type SimilarCaseNeighbor,
  type SimilarCasesResponse,
} from '../api'
import { DocsLink } from '../components/DocsLink'
import { LlmCloudDisclosure } from '../components/LlmCloudDisclosure'
import { PermissionEmptyState } from '../components/PermissionEmptyState'
import { useConfirmDialog } from '../hooks/useConfirmDialog'
import { useProjectPermissions } from '../hooks/useProjectPermissions'
import { useI18n } from '../i18n'
import { resolveLlmConfig } from '../llm/providers'
import { TestIds, listItemProps, testIdProps } from '../testing'

type Props = {
  projectId: string | null
}

const SOURCE_OPTIONS = ['', 'requirements', 'diff', 'chat', 'other'] as const

function llmBadge(item: ReviewQueueItem): string {
  const provider = item.generation.llm_provider?.trim() || '—'
  const model = item.generation.llm_model?.trim() || '—'
  return `${provider}/${model}`
}

function sourceLabel(
  source: string,
  t: (key: string, vars?: Record<string, string | number>) => string,
): string {
  switch (source) {
    case 'requirements':
      return t('review.sourceRequirements')
    case 'diff':
      return t('review.sourceDiff')
    case 'chat':
      return t('review.sourceChat')
    case 'other':
      return t('review.sourceOther')
    default:
      return source || t('review.sourceOther')
  }
}

export function ReviewQueue({ projectId }: Props) {
  const { t } = useI18n()
  const { can } = useProjectPermissions(projectId)
  const canLlm = can('llm_assist')
  const canManageLlm = can('manage_llm_config')
  const canEdit = can('create_edit_cases')
  const canDelete = can('delete_cases')
  const { confirmAsync, confirmDialog } = useConfirmDialog()

  const [items, setItems] = useState<ReviewQueueItem[]>([])
  const [total, setTotal] = useState(0)
  const [sourceFilter, setSourceFilter] = useState('')
  const [selected, setSelected] = useState<Set<string>>(new Set())
  const [editingTitleId, setEditingTitleId] = useState<string | null>(null)
  const [titleDraft, setTitleDraft] = useState('')
  const [activeCaseId, setActiveCaseId] = useState<string | null>(null)
  const [similar, setSimilar] = useState<SimilarCasesResponse | null>(null)
  const [similarLoading, setSimilarLoading] = useState(false)
  const [loading, setLoading] = useState(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [notice, setNotice] = useState<string | null>(null)
  const [configs, setConfigs] = useState<LlmConfig[]>([])

  const refresh = useCallback(async () => {
    if (!projectId) {
      setItems([])
      setTotal(0)
      return
    }
    setLoading(true)
    try {
      const page = await api.listReviewQueue(projectId, {
        source: sourceFilter || undefined,
        limit: 100,
        offset: 0,
      })
      setItems(page.items)
      setTotal(page.total)
      setSelected((prev) => {
        const next = new Set<string>()
        for (const id of prev) {
          if (page.items.some((it) => it.case.id === id)) next.add(id)
        }
        return next
      })
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setLoading(false)
    }
  }, [projectId, sourceFilter])

  useEffect(() => {
    void refresh()
  }, [refresh])

  useEffect(() => {
    if (!projectId) {
      setConfigs([])
      return
    }
    void api
      .listLlmConfigs(projectId)
      .then(setConfigs)
      .catch(() => setConfigs([]))
  }, [projectId])

  const allSelected = useMemo(
    () => items.length > 0 && items.every((it) => selected.has(it.case.id)),
    [items, selected],
  )

  const toggleAll = () => {
    if (allSelected) {
      setSelected(new Set())
      return
    }
    setSelected(new Set(items.map((it) => it.case.id)))
  }

  const toggleOne = (id: string) => {
    setSelected((prev) => {
      const next = new Set(prev)
      if (next.has(id)) next.delete(id)
      else next.add(id)
      return next
    })
  }

  const loadSimilar = async (caseId: string) => {
    if (!projectId) return
    setActiveCaseId(caseId)
    setSimilar(null)
    setSimilarLoading(true)
    setError(null)
    try {
      setSimilar(await api.listSimilarCases(projectId, caseId))
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setSimilarLoading(false)
    }
  }

  const startTitleEdit = (item: ReviewQueueItem) => {
    if (!canEdit) return
    setEditingTitleId(item.case.id)
    setTitleDraft(item.case.title)
  }

  const saveTitleEdit = async (caseId: string) => {
    if (!projectId || !canEdit) return
    const trimmed = titleDraft.trim()
    const current = items.find((it) => it.case.id === caseId)
    setEditingTitleId(null)
    if (!current || !trimmed || trimmed === current.case.title) return
    setBusy(true)
    setError(null)
    try {
      await api.updateCase(projectId, caseId, { title: trimmed })
      setNotice(t('review.titleSaved'))
      await refresh()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const runBulk = async (action: 'accept' | 'reject') => {
    if (!projectId || selected.size === 0) return
    if (action === 'accept' && !canEdit) return
    if (action === 'reject' && !canDelete) return
    if (action === 'reject') {
      const ok = await confirmAsync({
        title: t('review.rejectTitle'),
        message: t('review.rejectConfirm', { count: String(selected.size) }),
        confirmLabel: t('review.reject'),
        variant: 'danger',
      })
      if (!ok) return
    }
    setBusy(true)
    setError(null)
    setNotice(null)
    try {
      const res = await api.bulkReviewQueue(projectId, {
        action,
        items: [...selected].map((case_id) => ({ case_id })),
      })
      setNotice(
        action === 'accept'
          ? t('review.acceptNotice', { count: String(res.affected) })
          : t('review.rejectNotice', { count: String(res.affected) }),
      )
      setSelected(new Set())
      if (activeCaseId && selected.has(activeCaseId)) {
        setActiveCaseId(null)
        setSimilar(null)
      }
      await refresh()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  if (!projectId) {
    return <p className="muted">{t('review.selectProject')}</p>
  }

  if (!canLlm) {
    return (
      <PermissionEmptyState
        message={t('review.noPermission')}
        permission="llm_assist"
        docsTo="/docs/ai"
        docsTestIdSuffix="review-queue"
      />
    )
  }

  const activeNeighbors: SimilarCaseNeighbor[] = similar?.neighbors ?? []
  const hasDuplicate = activeNeighbors.some((n) => n.duplicate_warning)
  const activeProvider = resolveLlmConfig(configs, projectId)?.provider ?? null

  return (
    <div className="panel" {...testIdProps(TestIds.reviewQueuePage)}>
      <div className="detail-header">
        <div>
          <h2>{t('review.title')}</h2>
          <p className="muted" style={{ marginTop: 0 }}>
            {t('review.subtitle')}{' '}
            <DocsLink to="/docs/ai" testIdSuffix="review-queue" />
          </p>
        </div>
        <label className="field" style={{ margin: 0, minWidth: '12rem' }}>
          <span>{t('review.sourceFilter')}</span>
          <select
            value={sourceFilter}
            onChange={(e) => setSourceFilter(e.target.value)}
            aria-label={t('review.sourceFilter')}
            {...testIdProps(TestIds.reviewQueueSourceFilter)}
          >
            {SOURCE_OPTIONS.map((opt) => (
              <option key={opt || 'all'} value={opt}>
                {opt ? sourceLabel(opt, t) : t('review.sourceAll')}
              </option>
            ))}
          </select>
        </label>
      </div>

      <LlmCloudDisclosure
        provider={activeProvider}
        showProvider={canManageLlm}
      />

      {error && (
        <p className="error" {...testIdProps(TestIds.reviewQueueError)}>
          {error}
        </p>
      )}
      {notice && (
        <p className="notice" {...testIdProps(TestIds.reviewQueueNotice)}>
          {notice}
        </p>
      )}

      {selected.size > 0 && (
        <div className="bulk-bar" {...testIdProps(TestIds.reviewQueueBulkBar)}>
          <span>
            {selected.size} {t('cases.selected')}
          </span>
          {canEdit ? (
            <button
              type="button"
              className="btn"
              disabled={busy}
              onClick={() => void runBulk('accept')}
              {...testIdProps(TestIds.reviewQueueAcceptButton)}
            >
              {t('review.accept')}
            </button>
          ) : null}
          {canDelete ? (
            <button
              type="button"
              className="btn secondary"
              disabled={busy}
              onClick={() => void runBulk('reject')}
              {...testIdProps(TestIds.reviewQueueRejectButton)}
            >
              {t('review.reject')}
            </button>
          ) : null}
        </div>
      )}

      {loading ? (
        <p className="muted" {...testIdProps(TestIds.reviewQueueLoading)}>
          {t('common.loading')}
        </p>
      ) : items.length === 0 ? (
        <p className="muted" {...testIdProps(TestIds.reviewQueueEmpty)}>
          {t('review.empty')}
        </p>
      ) : (
        <>
          <p className="muted">
            {t('review.count', {
              shown: String(items.length),
              total: String(total),
            })}
          </p>
          <div className="table-wrap">
            <table className="table" {...testIdProps(TestIds.reviewQueueList)}>
              <thead>
                <tr>
                  <th>
                    <input
                      type="checkbox"
                      checked={allSelected}
                      onChange={toggleAll}
                      aria-label={t('review.selectAll')}
                      {...testIdProps(TestIds.reviewQueueSelectAll)}
                    />
                  </th>
                  <th>{t('cases.colKey')}</th>
                  <th>{t('cases.colTitle')}</th>
                  <th>{t('review.colModel')}</th>
                  <th>{t('review.colSource')}</th>
                  <th />
                </tr>
              </thead>
              <tbody>
                {items.map((item, index) => {
                  const id = item.case.id
                  const editing = editingTitleId === id
                  return (
                    <tr
                      key={id}
                      {...listItemProps(TestIds.reviewQueueItem, {
                        entityId: id,
                        index,
                      })}
                    >
                      <td>
                        <input
                          type="checkbox"
                          checked={selected.has(id)}
                          onChange={() => toggleOne(id)}
                          aria-label={t('review.selectItem', {
                            key: item.case.key,
                          })}
                          {...listItemProps(TestIds.reviewQueueItemCheckbox, {
                            entityId: id,
                            index,
                          })}
                        />
                      </td>
                      <td>
                        <span className="badge">{item.case.key}</span>
                      </td>
                      <td>
                        {editing ? (
                          <input
                            className="title-input"
                            value={titleDraft}
                            onChange={(e) => setTitleDraft(e.target.value)}
                            onBlur={() => void saveTitleEdit(id)}
                            onKeyDown={(e) => {
                              if (e.key === 'Enter') {
                                e.preventDefault()
                                void saveTitleEdit(id)
                              }
                              if (e.key === 'Escape') {
                                setEditingTitleId(null)
                              }
                            }}
                            {...testIdProps(TestIds.reviewQueueItemTitleInput)}
                          />
                        ) : (
                          <button
                            type="button"
                            className="linkish"
                            onClick={() => startTitleEdit(item)}
                            disabled={!canEdit || busy}
                            {...listItemProps(TestIds.reviewQueueItemTitle, {
                              entityId: id,
                              index,
                            })}
                          >
                            {item.case.title}
                          </button>
                        )}
                      </td>
                      <td>
                        <span
                          className="badge"
                          {...listItemProps(TestIds.reviewQueueItemBadge, {
                            entityId: id,
                            index,
                          })}
                        >
                          {llmBadge(item)}
                        </span>
                      </td>
                      <td>{sourceLabel(item.generation.source, t)}</td>
                      <td>
                        <div className="req-form" style={{ margin: 0 }}>
                          <Link
                            to={`/cases/${id}`}
                            className="btn secondary"
                            {...listItemProps(TestIds.reviewQueueItemOpen, {
                              entityId: id,
                              index,
                            })}
                          >
                            {t('review.open')}
                          </Link>
                          <button
                            type="button"
                            className="btn secondary"
                            disabled={busy || similarLoading}
                            onClick={() => void loadSimilar(id)}
                            {...listItemProps(TestIds.reviewQueueItemSimilar, {
                              entityId: id,
                              index,
                            })}
                          >
                            {t('review.similar')}
                          </button>
                        </div>
                      </td>
                    </tr>
                  )
                })}
              </tbody>
            </table>
          </div>
        </>
      )}

      {activeCaseId && (
        <section
          className="admin-section"
          style={{ marginTop: '1.25rem' }}
          {...testIdProps(TestIds.reviewQueueSimilarPanel)}
        >
          <h3>{t('review.similarTitle')}</h3>
          {similarLoading ? (
            <p className="muted">{t('common.loading')}</p>
          ) : activeNeighbors.length === 0 ? (
            <p className="muted">{t('review.similarEmpty')}</p>
          ) : (
            <>
              {hasDuplicate && (
                <p
                  className="notice"
                  {...testIdProps(TestIds.reviewQueueDuplicateWarning)}
                >
                  {t('review.duplicateWarning')}
                </p>
              )}
              <ul style={{ listStyle: 'none', padding: 0, margin: 0 }}>
                {activeNeighbors.map((neighbor, index) => (
                  <li
                    key={neighbor.case.id}
                    style={{
                      marginBottom: '0.85rem',
                      paddingBottom: '0.85rem',
                      borderBottom: '1px solid var(--border, #ddd)',
                    }}
                    {...listItemProps(TestIds.reviewQueueSimilarItem, {
                      entityId: neighbor.case.id,
                      index,
                    })}
                  >
                    <div className="meta-row">
                      <Link
                        to={`/cases/${neighbor.case.id}`}
                        {...listItemProps(TestIds.reviewQueueSimilarLink, {
                          entityId: neighbor.case.id,
                          index,
                        })}
                      >
                        <span className="badge">{neighbor.case.key}</span>{' '}
                        {neighbor.case.title}
                      </Link>
                      <span className="muted">
                        {t('review.score', {
                          score: neighbor.score.toFixed(2),
                        })}
                      </span>
                      {neighbor.duplicate_warning ? (
                        <span className="badge">
                          {t('review.duplicateBadge')}
                        </span>
                      ) : null}
                    </div>
                    {neighbor.field_diffs.filter((d) => d.changed).length >
                      0 && (
                      <div
                        className="table-wrap"
                        style={{ marginTop: '0.5rem' }}
                      >
                        <table className="table">
                          <thead>
                            <tr>
                              <th>{t('review.diffField')}</th>
                              <th>{t('review.diffDraft')}</th>
                              <th>{t('review.diffExisting')}</th>
                            </tr>
                          </thead>
                          <tbody>
                            {neighbor.field_diffs
                              .filter((d) => d.changed)
                              .map((diff) => (
                                <tr
                                  key={`${neighbor.case.id}-${diff.field}`}
                                  {...testIdProps(TestIds.reviewQueueFieldDiff)}
                                >
                                  <td>{diff.field}</td>
                                  <td>
                                    <code>{diff.left || '—'}</code>
                                  </td>
                                  <td>
                                    <code>{diff.right || '—'}</code>
                                  </td>
                                </tr>
                              ))}
                          </tbody>
                        </table>
                      </div>
                    )}
                  </li>
                ))}
              </ul>
            </>
          )}
        </section>
      )}

      {confirmDialog}
    </div>
  )
}
