import {
  Fragment,
  useCallback,
  useEffect,
  useMemo,
  useState,
  type FormEvent,
} from 'react'
import {
  api,
  type AuditEvent,
  type ListAuditEventsParams,
  type UserPublic,
} from '../../api'
import { useI18n } from '../../i18n'
import { TestIds, listItemProps, testIdProps } from '../../testing'
import { formatTimestamp } from '../../timezone'

const PAGE_SIZE = 50

type Props = {
  users: UserPublic[]
  onError: (msg: string) => void
}

type FilterDraft = {
  action: string
  actor_user_id: string
  resource_type: string
  resource_id: string
  since: string
  until: string
}

const EMPTY_FILTERS: FilterDraft = {
  action: '',
  actor_user_id: '',
  resource_type: '',
  resource_id: '',
  since: '',
  until: '',
}

/** Convert `datetime-local` value to ISO-8601 for the API, or omit when empty. */
function localDateTimeToIso(value: string): string | undefined {
  const trimmed = value.trim()
  if (!trimmed) return undefined
  const date = new Date(trimmed)
  if (Number.isNaN(date.getTime())) return undefined
  return date.toISOString()
}

function draftToParams(
  draft: FilterDraft,
  offset: number,
): ListAuditEventsParams {
  return {
    action: draft.action.trim() || undefined,
    actor_user_id: draft.actor_user_id.trim() || undefined,
    resource_type: draft.resource_type.trim() || undefined,
    resource_id: draft.resource_id.trim() || undefined,
    since: localDateTimeToIso(draft.since),
    until: localDateTimeToIso(draft.until),
    limit: PAGE_SIZE,
    offset,
  }
}

function formatDetails(details: unknown): string {
  try {
    return JSON.stringify(details ?? null, null, 2)
  } catch {
    return String(details)
  }
}

export function AuditPanel({ users, onError }: Props) {
  const { t } = useI18n()
  const [draft, setDraft] = useState<FilterDraft>(EMPTY_FILTERS)
  const [applied, setApplied] = useState<FilterDraft>(EMPTY_FILTERS)
  const [offset, setOffset] = useState(0)
  const [items, setItems] = useState<AuditEvent[] | null>(null)
  const [total, setTotal] = useState(0)
  const [busy, setBusy] = useState(false)
  const [expandedId, setExpandedId] = useState<string | null>(null)

  const usersById = useMemo(() => {
    const map = new Map<string, UserPublic>()
    for (const user of users) map.set(user.id, user)
    return map
  }, [users])

  const actorLabel = useCallback(
    (actorId: string | null) => {
      if (!actorId) return t('admin.auditSystem')
      const user = usersById.get(actorId)
      if (!user) return actorId
      return `${user.email} (${actorId.slice(0, 8)}…)`
    },
    [t, usersById],
  )

  const load = useCallback(
    async (filters: FilterDraft, pageOffset: number) => {
      setBusy(true)
      try {
        const page = await api.listAuditEvents(
          draftToParams(filters, pageOffset),
        )
        setItems(page.items)
        setTotal(page.total)
      } catch (err) {
        setItems([])
        setTotal(0)
        onError(err instanceof Error ? err.message : String(err))
      } finally {
        setBusy(false)
      }
    },
    [onError],
  )

  useEffect(() => {
    void load(applied, offset)
  }, [load, applied, offset])

  const onApply = (e: FormEvent) => {
    e.preventDefault()
    setExpandedId(null)
    setOffset(0)
    setApplied({ ...draft })
  }

  const onClear = () => {
    setDraft(EMPTY_FILTERS)
    setExpandedId(null)
    setOffset(0)
    setApplied(EMPTY_FILTERS)
  }

  const rows = items ?? []

  return (
    <div className="panel" {...testIdProps(TestIds.adminAuditPanel)}>
      <h3>{t('admin.audit')}</h3>
      <p className="muted">{t('admin.auditHelp')}</p>

      <form
        className="stack-form"
        onSubmit={onApply}
        {...testIdProps(TestIds.adminAuditFilters)}
      >
        <div className="form-row">
          <label className="field">
            <span>{t('admin.auditAction')}</span>
            <input
              className="filter-input"
              value={draft.action}
              onChange={(e) =>
                setDraft((prev) => ({ ...prev, action: e.target.value }))
              }
              {...testIdProps(TestIds.adminAuditFilterAction)}
            />
          </label>
          <label className="field">
            <span>{t('admin.auditActor')}</span>
            <select
              className="filter-input"
              value={draft.actor_user_id}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  actor_user_id: e.target.value,
                }))
              }
              {...testIdProps(TestIds.adminAuditFilterActor)}
            >
              <option value="">{t('admin.auditActorAny')}</option>
              {users.map((user) => (
                <option key={user.id} value={user.id}>
                  {user.email}
                </option>
              ))}
            </select>
          </label>
          <label className="field">
            <span>{t('admin.auditResourceType')}</span>
            <input
              className="filter-input"
              value={draft.resource_type}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  resource_type: e.target.value,
                }))
              }
              {...testIdProps(TestIds.adminAuditFilterResourceType)}
            />
          </label>
          <label className="field">
            <span>{t('admin.auditResourceId')}</span>
            <input
              className="filter-input"
              value={draft.resource_id}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  resource_id: e.target.value,
                }))
              }
              {...testIdProps(TestIds.adminAuditFilterResourceId)}
            />
          </label>
          <label className="field">
            <span>{t('admin.auditSince')}</span>
            <input
              type="datetime-local"
              className="filter-input"
              value={draft.since}
              onChange={(e) =>
                setDraft((prev) => ({ ...prev, since: e.target.value }))
              }
              {...testIdProps(TestIds.adminAuditFilterSince)}
            />
          </label>
          <label className="field">
            <span>{t('admin.auditUntil')}</span>
            <input
              type="datetime-local"
              className="filter-input"
              value={draft.until}
              onChange={(e) =>
                setDraft((prev) => ({ ...prev, until: e.target.value }))
              }
              {...testIdProps(TestIds.adminAuditFilterUntil)}
            />
          </label>
        </div>
        <div className="row-actions">
          <button
            type="submit"
            className="btn"
            disabled={busy}
            {...testIdProps(TestIds.adminAuditApplyFilters)}
          >
            {t('admin.auditApplyFilters')}
          </button>
          <button
            type="button"
            className="btn secondary"
            disabled={busy}
            onClick={onClear}
            {...testIdProps(TestIds.adminAuditClearFilters)}
          >
            {t('admin.auditClearFilters')}
          </button>
        </div>
      </form>

      {items === null ? (
        <p className="muted">{t('common.loading')}</p>
      ) : rows.length === 0 ? (
        <p className="muted" {...testIdProps(TestIds.adminAuditEmpty)}>
          {t('admin.auditEmpty')}
        </p>
      ) : (
        <>
          <div className="table-wrap">
            <table className="table" {...testIdProps(TestIds.adminAuditTable)}>
              <thead>
                <tr>
                  <th>{t('admin.auditTime')}</th>
                  <th>{t('admin.auditAction')}</th>
                  <th>{t('admin.auditActor')}</th>
                  <th>{t('admin.auditResourceType')}</th>
                  <th>{t('admin.auditResourceId')}</th>
                </tr>
              </thead>
              <tbody>
                {rows.map((event, index) => {
                  const expanded = expandedId === event.id
                  return (
                    <Fragment key={event.id}>
                      <tr
                        {...listItemProps(TestIds.adminAuditRow, {
                          entityId: event.id,
                          index,
                        })}
                      >
                        <td>
                          <button
                            type="button"
                            className="linkish"
                            onClick={() =>
                              setExpandedId(expanded ? null : event.id)
                            }
                            {...listItemProps(TestIds.adminAuditRowExpand, {
                              entityId: event.id,
                              index,
                            })}
                          >
                            {formatTimestamp(event.created_at)}
                          </button>
                        </td>
                        <td>
                          <code>{event.action}</code>
                        </td>
                        <td title={event.actor_user_id ?? undefined}>
                          {actorLabel(event.actor_user_id)}
                        </td>
                        <td>{event.resource_type ?? '—'}</td>
                        <td>
                          <code>{event.resource_id ?? '—'}</code>
                        </td>
                      </tr>
                      {expanded && (
                        <tr
                          {...listItemProps(TestIds.adminAuditRowDetail, {
                            entityId: event.id,
                            index,
                          })}
                        >
                          <td colSpan={5}>
                            <p className="muted">{t('admin.auditDetails')}</p>
                            <pre className="token-secret">
                              {formatDetails(event.details)}
                            </pre>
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
            {...testIdProps(TestIds.adminAuditPagination)}
          >
            <button
              type="button"
              className="btn secondary"
              disabled={offset <= 0 || busy}
              onClick={() => {
                setExpandedId(null)
                setOffset(Math.max(0, offset - PAGE_SIZE))
              }}
              {...testIdProps(TestIds.adminAuditPagePrev)}
            >
              {t('common.previous')}
            </button>
            <span
              className="muted"
              {...testIdProps(TestIds.adminAuditPageInfo)}
            >
              {total === 0
                ? '0'
                : `${offset + 1}–${Math.min(offset + PAGE_SIZE, total)} / ${total}`}
            </span>
            <button
              type="button"
              className="btn secondary"
              disabled={offset + PAGE_SIZE >= total || busy}
              onClick={() => {
                setExpandedId(null)
                setOffset(offset + PAGE_SIZE)
              }}
              {...testIdProps(TestIds.adminAuditPageNext)}
            >
              {t('common.next')}
            </button>
          </div>
        </>
      )}
    </div>
  )
}
