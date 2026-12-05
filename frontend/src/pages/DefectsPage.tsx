import { useCallback, useEffect, useState } from 'react'
import { api, type Defect } from '../api'
import {
  FileDefectDialog,
  type FileDefectPrefill,
} from '../components/FileDefectDialog'
import { useProjectPermissions } from '../hooks/useProjectPermissions'
import { useI18n } from '../i18n'
import { TestIds, listItemProps, testIdProps } from '../testing'

type Props = {
  projectId: string | null
}

export function DefectsPage({ projectId }: Props) {
  const { t } = useI18n()
  const { can } = useProjectPermissions(projectId)
  const canManage = can('create_edit_cases')
  const [items, setItems] = useState<Defect[]>([])
  const [error, setError] = useState<string | null>(null)
  const [loading, setLoading] = useState(false)
  const [statusFilter, setStatusFilter] = useState('')
  const [q, setQ] = useState('')
  const [dialogOpen, setDialogOpen] = useState(false)
  const [dialogMode, setDialogMode] = useState<'create' | 'link'>('link')
  const [prefill, setPrefill] = useState<FileDefectPrefill | undefined>()

  const refresh = useCallback(async () => {
    if (!projectId) {
      setItems([])
      return
    }
    setLoading(true)
    try {
      setItems(
        await api.listDefects(projectId, {
          status: statusFilter || undefined,
          q: q.trim() || undefined,
        }),
      )
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setLoading(false)
    }
  }, [projectId, statusFilter, q])

  useEffect(() => {
    void refresh()
  }, [refresh])

  const openLink = () => {
    setDialogMode('link')
    setPrefill(undefined)
    setDialogOpen(true)
  }

  const openCreate = () => {
    setDialogMode('create')
    setPrefill(undefined)
    setDialogOpen(true)
  }

  const setStatus = async (defect: Defect, status: string) => {
    if (!projectId || !canManage) return
    try {
      await api.updateDefect(projectId, defect.id, { status })
      await refresh()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  if (!projectId) {
    return (
      <div className="page" {...testIdProps(TestIds.defectsPage)}>
        <h1 {...testIdProps(TestIds.pageHeading)}>{t('defects.titlePage')}</h1>
        <p className="muted">{t('defects.selectProject')}</p>
      </div>
    )
  }

  return (
    <div className="page" {...testIdProps(TestIds.defectsPage)}>
      <header className="page-header">
        <div>
          <h1 {...testIdProps(TestIds.pageHeading)}>{t('defects.titlePage')}</h1>
          <p className="muted">{t('defects.help')}</p>
        </div>
        {canManage ? (
          <div className="btn-row">
            <button
              type="button"
              className="btn secondary"
              onClick={openLink}
              {...testIdProps(TestIds.defectsLinkButton)}
            >
              {t('defects.link')}
            </button>
            <button
              type="button"
              className="btn"
              onClick={openCreate}
              {...testIdProps(TestIds.defectsCreateButton)}
            >
              {t('defects.create')}
            </button>
          </div>
        ) : null}
      </header>

      <div className="toolbar" style={{ gap: '0.75rem', flexWrap: 'wrap' }}>
        <label>
          {t('defects.filterStatus')}{' '}
          <select
            value={statusFilter}
            onChange={(e) => setStatusFilter(e.target.value)}
            {...testIdProps(TestIds.defectsFilterStatus)}
          >
            <option value="">{t('defects.statusAll')}</option>
            <option value="open">{t('defects.statusOpen')}</option>
            <option value="closed">{t('defects.statusClosed')}</option>
          </select>
        </label>
        <label>
          {t('defects.filterSearch')}{' '}
          <input
            value={q}
            onChange={(e) => setQ(e.target.value)}
            {...testIdProps(TestIds.defectsFilterSearch)}
          />
        </label>
      </div>

      {error ? (
        <p className="error" {...testIdProps(TestIds.defectsError)}>
          {error}
        </p>
      ) : null}
      {loading ? (
        <p className="muted" {...testIdProps(TestIds.defectsLoading)}>
          {t('common.loading')}
        </p>
      ) : null}

      {!loading && items.length === 0 ? (
        <p className="muted" {...testIdProps(TestIds.defectsEmpty)}>
          {t('defects.empty')}
        </p>
      ) : (
        <div className="table-wrap">
          <table className="table" {...testIdProps(TestIds.defectsList)}>
            <thead>
              <tr>
                <th>{t('defects.colKey')}</th>
                <th>{t('defects.colTitle')}</th>
                <th>{t('defects.colCase')}</th>
                <th>{t('defects.colIntegration')}</th>
                <th>{t('defects.colStatus')}</th>
                <th>{t('defects.colActions')}</th>
              </tr>
            </thead>
            <tbody>
              {items.map((d, index) => (
                <tr
                  key={d.id}
                  {...listItemProps(TestIds.defectRow, {
                    entityId: d.id,
                    entityKey: d.external_key ?? undefined,
                    index,
                  })}
                >
                  <td {...testIdProps(TestIds.defectRowKey)}>
                    {d.external_url ? (
                      <a
                        href={d.external_url}
                        target="_blank"
                        rel="noreferrer"
                        {...testIdProps(TestIds.defectRowLink)}
                      >
                        {d.external_key || t('defects.openExternal')}
                      </a>
                    ) : (
                      (d.external_key ?? '—')
                    )}
                  </td>
                  <td {...testIdProps(TestIds.defectRowTitle)}>{d.title}</td>
                  <td {...testIdProps(TestIds.defectRowCase)}>
                    {d.case_key || '—'}
                  </td>
                  <td {...testIdProps(TestIds.defectRowIntegration)}>
                    {d.integration_name || '—'}
                  </td>
                  <td {...testIdProps(TestIds.defectRowStatus)}>{d.status}</td>
                  <td>
                    {canManage && d.status !== 'closed' ? (
                      <button
                        type="button"
                        className="btn secondary"
                        onClick={() => void setStatus(d, 'closed')}
                        {...testIdProps(TestIds.defectRowClose)}
                      >
                        {t('defects.close')}
                      </button>
                    ) : null}
                    {canManage && d.status === 'closed' ? (
                      <button
                        type="button"
                        className="btn secondary"
                        onClick={() => void setStatus(d, 'open')}
                        {...testIdProps(TestIds.defectRowReopen)}
                      >
                        {t('defects.reopen')}
                      </button>
                    ) : null}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      <FileDefectDialog
        projectId={projectId}
        open={dialogOpen}
        mode={dialogMode}
        prefill={prefill}
        onClose={() => setDialogOpen(false)}
        onSaved={() => void refresh()}
      />
    </div>
  )
}
