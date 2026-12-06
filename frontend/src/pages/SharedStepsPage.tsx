import { useCallback, useEffect, useId, useState, type FormEvent } from 'react'
import {
  ApiError,
  api,
  type CreateSharedStepLine,
  type SharedStepDetail,
  type SharedStepSummary,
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

type LineDraft = {
  key: string
  action: string
  expected_result: string
  data: string
}

function emptyLine(): LineDraft {
  return {
    key:
      typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function'
        ? crypto.randomUUID()
        : `line-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
    action: '',
    expected_result: '',
    data: '',
  }
}

function linesFromDetail(detail: SharedStepDetail): LineDraft[] {
  if (detail.lines.length === 0) return [emptyLine()]
  return detail.lines.map((l) => ({
    key: l.id,
    action: l.action,
    expected_result: l.expected_result,
    data: l.data,
  }))
}

function linesForApi(lines: LineDraft[]): CreateSharedStepLine[] {
  return lines.map(({ action, expected_result, data }) => ({
    action,
    expected_result,
    data,
  }))
}

export function SharedStepsPage({ projectId }: Props) {
  const { t } = useI18n()
  const { can } = useProjectPermissions(projectId)
  const canManage = can('create_edit_cases')
  const { confirmAsync, confirmDialog } = useConfirmDialog()
  const [items, setItems] = useState<SharedStepSummary[]>([])
  const [error, setError] = useState<string | null>(null)
  const [loading, setLoading] = useState(false)
  const [busy, setBusy] = useState(false)

  const [dialogOpen, setDialogOpen] = useState(false)
  const [editingId, setEditingId] = useState<string | null>(null)
  const [name, setName] = useState('')
  const [description, setDescription] = useState('')
  const [lines, setLines] = useState<LineDraft[]>([emptyLine()])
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
      setItems(await api.listSharedSteps(projectId))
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
    setLines([emptyLine()])
    setDialogError(null)
    setDialogOpen(true)
  }

  const openEdit = async (id: string) => {
    if (!projectId) return
    setBusy(true)
    setDialogError(null)
    try {
      const detail = await api.getSharedStep(projectId, id)
      setEditingId(detail.id)
      setName(detail.name)
      setDescription(detail.description)
      setLines(linesFromDetail(detail))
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

  const onSubmitDialog = async (e?: FormEvent) => {
    e?.preventDefault()
    if (!projectId || !canManage) return
    const trimmed = name.trim()
    if (!trimmed) {
      setDialogError(t('sharedSteps.nameRequired'))
      return
    }
    setBusy(true)
    setDialogError(null)
    try {
      const body = {
        name: trimmed,
        description: description.trim(),
        lines: linesForApi(lines),
      }
      if (editingId) {
        await api.updateSharedStep(projectId, editingId, body)
      } else {
        await api.createSharedStep(projectId, body)
      }
      setDialogOpen(false)
      await refresh()
    } catch (err) {
      if (err instanceof ApiError && err.status === 409) {
        setDialogError(t('sharedSteps.nameTaken'))
      } else {
        setDialogError(err instanceof Error ? err.message : String(err))
      }
    } finally {
      setBusy(false)
    }
  }

  const onDelete = async (item: SharedStepSummary) => {
    if (!projectId || !canManage) return
    const ok = await confirmAsync({
      title: t('sharedSteps.deleteTitle'),
      message: t('sharedSteps.deleteConfirm', { name: item.name }),
      confirmLabel: t('common.delete'),
      variant: 'danger',
    })
    if (!ok) return
    setBusy(true)
    try {
      await api.deleteSharedStep(projectId, item.id)
      setError(null)
      await refresh()
    } catch (err) {
      if (err instanceof ApiError && err.status === 409) {
        setError(t('sharedSteps.inUseDelete', { count: item.usage_count }))
      } else {
        setError(err instanceof Error ? err.message : String(err))
      }
    } finally {
      setBusy(false)
    }
  }

  if (!projectId) {
    return <p className="muted">{t('cases.selectProject')}</p>
  }

  const showLibraries = can('create_edit_cases') || can('view_project')

  return (
    <div className="panel" {...testIdProps(TestIds.sharedStepsPage)}>
      <SectionBreadcrumbs
        ariaLabel={t('cases.sectionBreadcrumbNav')}
        parentTo="/"
        parentLabel={t('nav.cases')}
        currentLabel={t('nav.sharedSteps')}
        navTestId={TestIds.casesSectionBreadcrumbs}
        parentTestId={TestIds.casesSectionBreadcrumbParent}
        currentTestId={TestIds.casesSectionBreadcrumbCurrent}
      />
      <CasesSectionNav showLibraries={showLibraries} />
      <div className="detail-header">
        <h1 {...testIdProps(TestIds.pageHeading)}>{t('nav.sharedSteps')}</h1>
        {canManage && (
          <button
            type="button"
            className="btn"
            onClick={openCreate}
            disabled={busy}
            {...testIdProps(TestIds.sharedStepsCreateButton)}
          >
            {t('sharedSteps.create')}
          </button>
        )}
      </div>
      <p className="muted" style={{ marginTop: 0 }}>
        {t('sharedSteps.help')}
      </p>

      {error && (
        <p className="error" {...testIdProps(TestIds.sharedStepsError)}>
          {error}
        </p>
      )}

      {loading ? (
        <p className="muted" {...testIdProps(TestIds.sharedStepsLoading)}>
          {t('common.loading')}
        </p>
      ) : items.length === 0 ? (
        <p className="muted" {...testIdProps(TestIds.sharedStepsEmpty)}>
          {t('sharedSteps.empty')}
        </p>
      ) : (
        <table className="table" {...testIdProps(TestIds.sharedStepsList)}>
          <thead>
            <tr>
              <th>{t('sharedSteps.colName')}</th>
              <th>{t('sharedSteps.colLines')}</th>
              <th>{t('sharedSteps.colUsage')}</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {items.map((item, index) => (
              <tr
                key={item.id}
                {...listItemProps(TestIds.sharedStepRow, {
                  entityId: item.id,
                  index,
                })}
              >
                <td {...testIdProps(TestIds.sharedStepRowName)}>{item.name}</td>
                <td {...testIdProps(TestIds.sharedStepRowLineCount)}>
                  {item.line_count}
                </td>
                <td {...testIdProps(TestIds.sharedStepRowUsage)}>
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
                        {...testIdProps(TestIds.sharedStepRowEdit)}
                      >
                        {t('common.edit')}
                      </button>
                      <button
                        type="button"
                        className="btn secondary"
                        onClick={() => void onDelete(item)}
                        disabled={busy}
                        {...testIdProps(TestIds.sharedStepRowDelete)}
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
        title={
          editingId ? t('sharedSteps.editTitle') : t('sharedSteps.createTitle')
        }
        onClose={closeDialog}
        asForm
        onSubmit={() => void onSubmitDialog()}
        panelTestId={TestIds.sharedStepsDialogPanel}
        footer={
          <>
            <button
              type="button"
              className="btn secondary"
              onClick={closeDialog}
              disabled={busy}
              {...testIdProps(TestIds.sharedStepsDialogCancel)}
            >
              {t('common.cancel')}
            </button>
            <button
              type="submit"
              className="btn"
              disabled={busy || !name.trim()}
              {...testIdProps(TestIds.sharedStepsDialogSubmit)}
            >
              {editingId ? t('common.save') : t('sharedSteps.create')}
            </button>
          </>
        }
      >
        <div className="field">
          <label htmlFor={nameInputId}>{t('sharedSteps.name')}</label>
          <input
            id={nameInputId}
            value={name}
            onChange={(e) => setName(e.target.value)}
            {...testIdProps(TestIds.sharedStepsDialogName)}
          />
        </div>
        <div className="field">
          <label htmlFor={descInputId}>{t('sharedSteps.description')}</label>
          <textarea
            id={descInputId}
            className="area"
            rows={2}
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            {...testIdProps(TestIds.sharedStepsDialogDescription)}
          />
        </div>
        <div className="detail-header" style={{ marginTop: '0.75rem' }}>
          <h3 style={{ margin: 0, fontSize: '1rem' }}>
            {t('sharedSteps.lines')}
          </h3>
          <button
            type="button"
            className="btn secondary"
            onClick={() => setLines((prev) => [...prev, emptyLine()])}
            {...testIdProps(TestIds.sharedStepsDialogAddLine)}
          >
            {t('sharedSteps.addLine')}
          </button>
        </div>
        <div className="steps" style={{ marginTop: '0.5rem' }}>
          {lines.map((line, idx) => (
            <div
              className="step"
              key={line.key}
              {...listItemProps(TestIds.sharedStepsDialogLine, {
                entityId: line.key,
                index: idx,
              })}
            >
              <div className="step-num">{idx + 1}</div>
              <div>
                <div className="muted" style={{ fontSize: '0.78rem' }}>
                  {t('cases.stepAction')}
                </div>
                <textarea
                  className="area"
                  rows={2}
                  value={line.action}
                  onChange={(e) => {
                    const next = [...lines]
                    next[idx] = { ...line, action: e.target.value }
                    setLines(next)
                  }}
                  {...testIdProps(TestIds.sharedStepsDialogLineAction)}
                />
              </div>
              <div>
                <div className="muted" style={{ fontSize: '0.78rem' }}>
                  {t('cases.stepExpected')}
                </div>
                <textarea
                  className="area"
                  rows={2}
                  value={line.expected_result}
                  onChange={(e) => {
                    const next = [...lines]
                    next[idx] = { ...line, expected_result: e.target.value }
                    setLines(next)
                  }}
                  {...testIdProps(TestIds.sharedStepsDialogLineExpected)}
                />
                {lines.length > 1 && (
                  <button
                    type="button"
                    className="btn secondary"
                    style={{ marginTop: '0.35rem' }}
                    onClick={() =>
                      setLines((prev) => prev.filter((_, i) => i !== idx))
                    }
                    {...testIdProps(TestIds.sharedStepsDialogLineRemove)}
                  >
                    {t('cases.removeStep')}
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
            {...testIdProps(TestIds.sharedStepsDialogError)}
          >
            {dialogError}
          </p>
        )}
      </Dialog>

      {confirmDialog}
    </div>
  )
}
