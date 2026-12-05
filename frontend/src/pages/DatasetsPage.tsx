import { useCallback, useEffect, useId, useState, type FormEvent } from 'react'
import {
  ApiError,
  api,
  type CreateDatasetParameter,
  type CreateDatasetRow,
  type DatasetDetail,
  type DatasetSummary,
} from '../api'
import { CasesSectionNav } from '../components/CasesSectionNav'
import { Dialog } from '../components/Dialog'
import { SectionBreadcrumbs } from '../components/SectionBreadcrumbs'
import { useConfirmDialog } from '../hooks/useConfirmDialog'
import { useProjectPermissions } from '../hooks/useProjectPermissions'
import { useI18n } from '../i18n'
import { TestIds, listItemProps, testIdProps } from '../testing'

type Props = {
  projectId: string | null
}

type ParamDraft = {
  key: string
  name: string
}

type RowDraft = {
  key: string
  label: string
  values: Record<string, string>
}

function draftKey(prefix: string): string {
  return typeof crypto !== 'undefined' &&
    typeof crypto.randomUUID === 'function'
    ? crypto.randomUUID()
    : `${prefix}-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`
}

function emptyParam(): ParamDraft {
  return { key: draftKey('param'), name: '' }
}

function emptyRow(paramNames: string[]): RowDraft {
  const values: Record<string, string> = {}
  for (const name of paramNames) values[name] = ''
  return { key: draftKey('row'), label: '', values }
}

function draftsFromDetail(detail: DatasetDetail): {
  params: ParamDraft[]
  rows: RowDraft[]
} {
  const params =
    detail.parameters.length === 0
      ? [emptyParam()]
      : detail.parameters.map((p) => ({ key: p.id, name: p.name }))
  const paramNames = params.map((p) => p.name.trim()).filter(Boolean)
  const rows =
    detail.rows.length === 0
      ? [emptyRow(paramNames)]
      : detail.rows.map((r) => {
          const values: Record<string, string> = {}
          for (const name of paramNames) {
            values[name] = r.values[name] ?? ''
          }
          return {
            key: r.id,
            label: r.label ?? '',
            values,
          }
        })
  return { params, rows }
}

function paramsForApi(params: ParamDraft[]): CreateDatasetParameter[] {
  return params
    .map((p) => ({ name: p.name.trim() }))
    .filter((p) => p.name.length > 0)
}

function rowsForApi(
  rows: RowDraft[],
  paramNames: string[],
): CreateDatasetRow[] {
  return rows.map((row) => {
    const values: Record<string, string> = {}
    for (const name of paramNames) {
      values[name] = row.values[name] ?? ''
    }
    const label = row.label.trim()
    return {
      label: label.length > 0 ? label : null,
      values,
    }
  })
}

export function DatasetsPage({ projectId }: Props) {
  const { t } = useI18n()
  const { can } = useProjectPermissions(projectId)
  const canManage = can('create_edit_cases')
  const { confirmAsync, confirmDialog } = useConfirmDialog()
  const [items, setItems] = useState<DatasetSummary[]>([])
  const [error, setError] = useState<string | null>(null)
  const [loading, setLoading] = useState(false)
  const [busy, setBusy] = useState(false)

  const [dialogOpen, setDialogOpen] = useState(false)
  const [editingId, setEditingId] = useState<string | null>(null)
  const [name, setName] = useState('')
  const [description, setDescription] = useState('')
  const [params, setParams] = useState<ParamDraft[]>([emptyParam()])
  const [rows, setRows] = useState<RowDraft[]>([emptyRow([])])
  const [dialogError, setDialogError] = useState<string | null>(null)
  const nameInputId = useId()
  const descInputId = useId()

  const refresh = useCallback(async () => {
    if (!projectId) {
      setItems([])
      return
    }
    setLoading(true)
    try {
      setItems(await api.listDatasets(projectId))
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setLoading(false)
    }
  }, [projectId])

  useEffect(() => {
    void refresh()
  }, [refresh])

  const openCreate = () => {
    setEditingId(null)
    setName('')
    setDescription('')
    setParams([emptyParam()])
    setRows([emptyRow([])])
    setDialogError(null)
    setDialogOpen(true)
  }

  const openEdit = async (id: string) => {
    if (!projectId) return
    setBusy(true)
    setDialogError(null)
    try {
      const detail = await api.getDataset(projectId, id)
      setEditingId(detail.id)
      setName(detail.name)
      setDescription(detail.description)
      const drafts = draftsFromDetail(detail)
      setParams(drafts.params)
      setRows(drafts.rows)
      setDialogOpen(true)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const closeDialog = () => {
    if (busy) return
    setDialogOpen(false)
    setDialogError(null)
  }

  const renameParam = (index: number, nextName: string) => {
    setParams((prev) => {
      const oldName = prev[index]?.name ?? ''
      const next = [...prev]
      next[index] = { ...next[index]!, name: nextName }
      if (oldName !== nextName) {
        setRows((prevRows) =>
          prevRows.map((row) => {
            const values = { ...row.values }
            if (oldName) {
              values[nextName] = values[oldName] ?? ''
              delete values[oldName]
            } else {
              values[nextName] = values[nextName] ?? ''
            }
            return { ...row, values }
          }),
        )
      }
      return next
    })
  }

  const removeParam = (index: number) => {
    setParams((prev) => {
      if (prev.length <= 1) return prev
      const removed = prev[index]?.name ?? ''
      const next = prev.filter((_, i) => i !== index)
      if (removed) {
        setRows((prevRows) =>
          prevRows.map((row) => {
            const values = { ...row.values }
            delete values[removed]
            return { ...row, values }
          }),
        )
      }
      return next
    })
  }

  const onSubmitDialog = async (e?: FormEvent) => {
    e?.preventDefault()
    if (!projectId || !canManage) return
    const trimmed = name.trim()
    if (!trimmed) {
      setDialogError(t('datasets.nameRequired'))
      return
    }
    const apiParams = paramsForApi(params)
    if (apiParams.length === 0) {
      setDialogError(t('datasets.paramRequired'))
      return
    }
    const paramNames = apiParams.map((p) => p.name)
    setBusy(true)
    setDialogError(null)
    try {
      const body = {
        name: trimmed,
        description: description.trim(),
        parameters: apiParams,
        rows: rowsForApi(rows, paramNames),
      }
      if (editingId) {
        await api.updateDataset(projectId, editingId, body)
      } else {
        await api.createDataset(projectId, body)
      }
      setDialogOpen(false)
      await refresh()
    } catch (err) {
      if (err instanceof ApiError && err.status === 409) {
        setDialogError(t('datasets.nameTaken'))
      } else {
        setDialogError(err instanceof Error ? err.message : String(err))
      }
    } finally {
      setBusy(false)
    }
  }

  const onDelete = async (item: DatasetSummary) => {
    if (!projectId || !canManage) return
    const ok = await confirmAsync({
      title: t('datasets.deleteTitle'),
      message: t('datasets.deleteConfirm', { name: item.name }),
      confirmLabel: t('common.delete'),
      variant: 'danger',
    })
    if (!ok) return
    setBusy(true)
    try {
      await api.deleteDataset(projectId, item.id)
      setError(null)
      await refresh()
    } catch (err) {
      if (err instanceof ApiError && err.status === 409) {
        setError(t('datasets.inUseDelete', { count: item.usage_count }))
      } else {
        setError(err instanceof Error ? err.message : String(err))
      }
    } finally {
      setBusy(false)
    }
  }

  const paramNames = params.map((p) => p.name.trim()).filter(Boolean)

  if (!projectId) {
    return <p className="muted">{t('cases.selectProject')}</p>
  }

  const showLibraries = can('create_edit_cases') || can('view_project')

  return (
    <div className="panel" {...testIdProps(TestIds.datasetsPage)}>
      <SectionBreadcrumbs
        ariaLabel={t('cases.sectionBreadcrumbNav')}
        parentTo="/"
        parentLabel={t('nav.cases')}
        currentLabel={t('nav.datasets')}
        navTestId={TestIds.casesSectionBreadcrumbs}
        parentTestId={TestIds.casesSectionBreadcrumbParent}
        currentTestId={TestIds.casesSectionBreadcrumbCurrent}
      />
      <CasesSectionNav showLibraries={showLibraries} />
      <div className="detail-header">
        <h1 {...testIdProps(TestIds.pageHeading)}>{t('nav.datasets')}</h1>
        {canManage && (
          <button
            type="button"
            className="btn"
            onClick={openCreate}
            disabled={busy}
            {...testIdProps(TestIds.datasetsCreateButton)}
          >
            {t('datasets.create')}
          </button>
        )}
      </div>
      <p className="muted" style={{ marginTop: 0 }}>
        {t('datasets.help')}
      </p>

      {error && (
        <p className="error" {...testIdProps(TestIds.datasetsError)}>
          {error}
        </p>
      )}

      {loading ? (
        <p className="muted" {...testIdProps(TestIds.datasetsLoading)}>
          {t('common.loading')}
        </p>
      ) : items.length === 0 ? (
        <p className="muted" {...testIdProps(TestIds.datasetsEmpty)}>
          {t('datasets.empty')}
        </p>
      ) : (
        <table className="table" {...testIdProps(TestIds.datasetsList)}>
          <thead>
            <tr>
              <th>{t('datasets.colName')}</th>
              <th>{t('datasets.colParams')}</th>
              <th>{t('datasets.colRows')}</th>
              <th>{t('datasets.colUsage')}</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {items.map((item, index) => (
              <tr
                key={item.id}
                {...listItemProps(TestIds.datasetRow, {
                  entityId: item.id,
                  index,
                })}
              >
                <td {...testIdProps(TestIds.datasetRowName)}>{item.name}</td>
                <td {...testIdProps(TestIds.datasetRowParamCount)}>
                  {item.parameter_count}
                </td>
                <td {...testIdProps(TestIds.datasetRowRowCount)}>
                  {item.row_count}
                </td>
                <td {...testIdProps(TestIds.datasetRowUsage)}>
                  {item.usage_count}
                </td>
                <td>
                  {canManage && (
                    <div className="req-form" style={{ margin: 0 }}>
                      <button
                        type="button"
                        className="btn secondary"
                        onClick={() => void openEdit(item.id)}
                        disabled={busy}
                        {...testIdProps(TestIds.datasetRowEdit)}
                      >
                        {t('common.edit')}
                      </button>
                      <button
                        type="button"
                        className="btn secondary"
                        onClick={() => void onDelete(item)}
                        disabled={busy}
                        {...testIdProps(TestIds.datasetRowDelete)}
                      >
                        {t('common.delete')}
                      </button>
                    </div>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}

      <Dialog
        open={dialogOpen}
        title={editingId ? t('datasets.editTitle') : t('datasets.createTitle')}
        onClose={closeDialog}
        asForm
        onSubmit={() => void onSubmitDialog()}
        panelTestId={TestIds.datasetsDialogPanel}
        footer={
          <>
            <button
              type="button"
              className="btn secondary"
              onClick={closeDialog}
              disabled={busy}
              {...testIdProps(TestIds.datasetsDialogCancel)}
            >
              {t('common.cancel')}
            </button>
            <button
              type="submit"
              className="btn"
              disabled={busy || !name.trim()}
              {...testIdProps(TestIds.datasetsDialogSubmit)}
            >
              {editingId ? t('common.save') : t('datasets.create')}
            </button>
          </>
        }
      >
        <div className="field">
          <label htmlFor={nameInputId}>{t('datasets.name')}</label>
          <input
            id={nameInputId}
            value={name}
            onChange={(e) => setName(e.target.value)}
            {...testIdProps(TestIds.datasetsDialogName)}
          />
        </div>
        <div className="field">
          <label htmlFor={descInputId}>{t('datasets.description')}</label>
          <textarea
            id={descInputId}
            className="area"
            rows={2}
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            {...testIdProps(TestIds.datasetsDialogDescription)}
          />
        </div>

        <div className="detail-header" style={{ marginTop: '0.75rem' }}>
          <h3 style={{ margin: 0, fontSize: '1rem' }}>
            {t('datasets.parameters')}
          </h3>
          <button
            type="button"
            className="btn secondary"
            onClick={() => setParams((prev) => [...prev, emptyParam()])}
            {...testIdProps(TestIds.datasetsDialogAddParam)}
          >
            {t('datasets.addParameter')}
          </button>
        </div>
        <div className="steps" style={{ marginTop: '0.5rem' }}>
          {params.map((param, idx) => (
            <div
              className="step"
              key={param.key}
              {...listItemProps(TestIds.datasetsDialogParam, {
                entityId: param.key,
                index: idx,
              })}
            >
              <div className="step-num">{idx + 1}</div>
              <div>
                <div className="muted" style={{ fontSize: '0.78rem' }}>
                  {t('datasets.paramName')}
                </div>
                <input
                  value={param.name}
                  onChange={(e) => renameParam(idx, e.target.value)}
                  {...testIdProps(TestIds.datasetsDialogParamName)}
                />
                {params.length > 1 && (
                  <button
                    type="button"
                    className="btn secondary"
                    style={{ marginTop: '0.35rem' }}
                    onClick={() => removeParam(idx)}
                    {...testIdProps(TestIds.datasetsDialogParamRemove)}
                  >
                    {t('common.delete')}
                  </button>
                )}
              </div>
            </div>
          ))}
        </div>

        <div className="detail-header" style={{ marginTop: '0.75rem' }}>
          <h3 style={{ margin: 0, fontSize: '1rem' }}>{t('datasets.rows')}</h3>
          <button
            type="button"
            className="btn secondary"
            onClick={() => setRows((prev) => [...prev, emptyRow(paramNames)])}
            {...testIdProps(TestIds.datasetsDialogAddRow)}
          >
            {t('datasets.addRow')}
          </button>
        </div>
        <div className="steps" style={{ marginTop: '0.5rem' }}>
          {rows.map((row, idx) => (
            <div
              className="step"
              key={row.key}
              {...listItemProps(TestIds.datasetsDialogRow, {
                entityId: row.key,
                index: idx,
              })}
            >
              <div className="step-num">{idx + 1}</div>
              <div style={{ display: 'grid', gap: '0.5rem', width: '100%' }}>
                <div>
                  <div className="muted" style={{ fontSize: '0.78rem' }}>
                    {t('datasets.rowLabelOptional')}
                  </div>
                  <input
                    value={row.label}
                    onChange={(e) => {
                      const next = [...rows]
                      next[idx] = { ...row, label: e.target.value }
                      setRows(next)
                    }}
                    {...testIdProps(TestIds.datasetsDialogRowLabel)}
                  />
                </div>
                {paramNames.map((paramName) => (
                  <div key={paramName}>
                    <div className="muted" style={{ fontSize: '0.78rem' }}>
                      {`{{${paramName}}}`}
                    </div>
                    <input
                      value={row.values[paramName] ?? ''}
                      onChange={(e) => {
                        const next = [...rows]
                        next[idx] = {
                          ...row,
                          values: {
                            ...row.values,
                            [paramName]: e.target.value,
                          },
                        }
                        setRows(next)
                      }}
                      {...testIdProps(TestIds.datasetsDialogRowValue)}
                      data-param={paramName}
                    />
                  </div>
                ))}
                {rows.length > 1 && (
                  <button
                    type="button"
                    className="btn secondary"
                    onClick={() =>
                      setRows((prev) => prev.filter((_, i) => i !== idx))
                    }
                    {...testIdProps(TestIds.datasetsDialogRowRemove)}
                  >
                    {t('common.delete')}
                  </button>
                )}
              </div>
            </div>
          ))}
        </div>

        {dialogError && (
          <p
            className="error"
            style={{ marginTop: '0.75rem' }}
            {...testIdProps(TestIds.datasetsDialogError)}
          >
            {dialogError}
          </p>
        )}
      </Dialog>

      {confirmDialog}
    </div>
  )
}
