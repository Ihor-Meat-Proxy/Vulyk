import { useCallback, useEffect, useId, useState, type FormEvent } from 'react'
import { ApiError, api, type Milestone, type MilestoneReport } from '../api'
import { Dialog } from '../components/Dialog'
import { useConfirmDialog } from '../hooks/useConfirmDialog'
import { useProjectPermissions } from '../hooks/useProjectPermissions'
import { useI18n } from '../i18n'
import { TestIds, listItemProps, testIdProps } from '../testing'

type Props = {
  projectId: string | null
}

export function MilestonesPage({ projectId }: Props) {
  const { t } = useI18n()
  const { can } = useProjectPermissions(projectId)
  const canManage = can('create_edit_cases')
  const { confirmAsync, confirmDialog } = useConfirmDialog()
  const [items, setItems] = useState<Milestone[]>([])
  const [error, setError] = useState<string | null>(null)
  const [loading, setLoading] = useState(false)
  const [busy, setBusy] = useState(false)
  const [report, setReport] = useState<MilestoneReport | null>(null)
  const [reportLoading, setReportLoading] = useState(false)

  const [dialogOpen, setDialogOpen] = useState(false)
  const [editingId, setEditingId] = useState<string | null>(null)
  const [name, setName] = useState('')
  const [description, setDescription] = useState('')
  const [kind, setKind] = useState<'milestone' | 'release'>('milestone')
  const [status, setStatus] = useState<'open' | 'closed'>('open')
  const [startDate, setStartDate] = useState('')
  const [endDate, setEndDate] = useState('')
  const [dialogError, setDialogError] = useState<string | null>(null)

  const nameInputId = useId()
  const descInputId = useId()
  const kindInputId = useId()
  const statusInputId = useId()
  const startInputId = useId()
  const endInputId = useId()

  const refresh = useCallback(async () => {
    if (!projectId) {
      setItems([])
      setReport(null)
      return
    }
    setLoading(true)
    try {
      setItems(await api.listMilestones(projectId))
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
    setKind('milestone')
    setStatus('open')
    setStartDate('')
    setEndDate('')
    setDialogError(null)
    setDialogOpen(true)
  }

  const openEdit = (item: Milestone) => {
    setEditingId(item.id)
    setName(item.name)
    setDescription(item.description)
    setKind(item.kind === 'release' ? 'release' : 'milestone')
    setStatus(item.status === 'closed' ? 'closed' : 'open')
    setStartDate(item.start_date ?? '')
    setEndDate(item.end_date ?? '')
    setDialogError(null)
    setDialogOpen(true)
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
      setDialogError(t('milestones.nameRequired'))
      return
    }
    setBusy(true)
    setDialogError(null)
    const body = {
      name: trimmed,
      description: description.trim(),
      kind,
      status,
      start_date: startDate || null,
      end_date: endDate || null,
    }
    try {
      if (editingId) {
        await api.updateMilestone(projectId, editingId, body)
      } else {
        await api.createMilestone(projectId, body)
      }
      setDialogOpen(false)
      await refresh()
      if (editingId && report?.milestone.id === editingId) {
        setReport(await api.getMilestoneReport(projectId, editingId))
      }
    } catch (err) {
      if (err instanceof ApiError && err.status === 409) {
        setDialogError(t('milestones.nameTaken'))
      } else {
        setDialogError(err instanceof Error ? err.message : String(err))
      }
    } finally {
      setBusy(false)
    }
  }

  const onDelete = async (item: Milestone) => {
    if (!projectId || !canManage) return
    const ok = await confirmAsync({
      title: t('milestones.deleteTitle'),
      message: t('milestones.deleteConfirm', { name: item.name }),
      confirmLabel: t('common.delete'),
      variant: 'danger',
    })
    if (!ok) return
    setBusy(true)
    try {
      await api.deleteMilestone(projectId, item.id)
      if (report?.milestone.id === item.id) setReport(null)
      setError(null)
      await refresh()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const showReport = async (item: Milestone) => {
    if (!projectId) return
    setReportLoading(true)
    try {
      setReport(await api.getMilestoneReport(projectId, item.id))
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setReportLoading(false)
    }
  }

  if (!projectId) {
    return <p className="muted">{t('cases.selectProject')}</p>
  }

  return (
    <div className="panel" {...testIdProps(TestIds.milestonesPage)}>
      <div className="detail-header">
        <h1 {...testIdProps(TestIds.pageHeading)}>{t('nav.milestones')}</h1>
        {canManage && (
          <button
            type="button"
            className="btn"
            onClick={openCreate}
            disabled={busy}
            {...testIdProps(TestIds.milestonesCreateButton)}
          >
            {t('milestones.create')}
          </button>
        )}
      </div>
      <p className="muted" style={{ marginTop: 0 }}>
        {t('milestones.help')}
      </p>

      {error && (
        <p className="error" {...testIdProps(TestIds.milestonesError)}>
          {error}
        </p>
      )}

      {loading ? (
        <p className="muted" {...testIdProps(TestIds.milestonesLoading)}>
          {t('common.loading')}
        </p>
      ) : items.length === 0 ? (
        <p className="muted" {...testIdProps(TestIds.milestonesEmpty)}>
          {t('milestones.empty')}
        </p>
      ) : (
        <table className="table" {...testIdProps(TestIds.milestonesList)}>
          <thead>
            <tr>
              <th>{t('milestones.colName')}</th>
              <th>{t('milestones.colKind')}</th>
              <th>{t('milestones.colStatus')}</th>
              <th>{t('milestones.colEnd')}</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {items.map((item, index) => (
              <tr
                key={item.id}
                {...listItemProps(TestIds.milestoneRow, {
                  entityId: item.id,
                  index,
                })}
              >
                <td {...testIdProps(TestIds.milestoneRowName)}>{item.name}</td>
                <td {...testIdProps(TestIds.milestoneRowKind)}>
                  {item.kind === 'release'
                    ? t('milestones.kindRelease')
                    : t('milestones.kindMilestone')}
                </td>
                <td {...testIdProps(TestIds.milestoneRowStatus)}>
                  {item.status === 'closed'
                    ? t('milestones.statusClosed')
                    : t('milestones.statusOpen')}
                </td>
                <td {...testIdProps(TestIds.milestoneRowEnd)}>
                  {item.end_date ?? '—'}
                </td>
                <td>
                  <div className="req-form" style={{ margin: 0 }}>
                    <button
                      type="button"
                      className="btn secondary"
                      onClick={() => void showReport(item)}
                      disabled={busy || reportLoading}
                      {...testIdProps(TestIds.milestoneRowReport)}
                    >
                      {t('milestones.report')}
                    </button>
                    {canManage && (
                      <>
                        <button
                          type="button"
                          className="btn secondary"
                          onClick={() => openEdit(item)}
                          disabled={busy}
                          {...testIdProps(TestIds.milestoneRowEdit)}
                        >
                          {t('common.edit')}
                        </button>
                        <button
                          type="button"
                          className="btn secondary"
                          onClick={() => void onDelete(item)}
                          disabled={busy}
                          {...testIdProps(TestIds.milestoneRowDelete)}
                        >
                          {t('common.delete')}
                        </button>
                      </>
                    )}
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}

      {report && (
        <section
          className="panel"
          style={{ marginTop: '1rem' }}
          {...testIdProps(TestIds.milestonesReportPanel)}
        >
          <h3 style={{ marginTop: 0 }}>
            {t('milestones.reportTitle', { name: report.milestone.name })}
          </h3>
          <ul className="history-list" style={{ marginBottom: 0 }}>
            <li {...testIdProps(TestIds.milestonesReportPlans)}>
              {t('milestones.reportPlans')}: {report.plan_count}
            </li>
            <li {...testIdProps(TestIds.milestonesReportCampaigns)}>
              {t('milestones.reportCampaigns')}: {report.campaign_count}
            </li>
            <li {...testIdProps(TestIds.milestonesReportRuns)}>
              {t('milestones.reportRuns')}: {report.run_count} (
              {t('milestones.reportRunsPassed')}: {report.runs_passed},{' '}
              {t('milestones.reportRunsFailed')}: {report.runs_failed})
            </li>
            <li {...testIdProps(TestIds.milestonesReportItems)}>
              {t('milestones.reportItems')}: {report.items_total} —{' '}
              {t('status.passed')}: {report.items_passed}, {t('status.failed')}:{' '}
              {report.items_failed}, {t('status.blocked')}:{' '}
              {report.items_blocked}, {t('status.skipped')}:{' '}
              {report.items_skipped}, {t('status.untested')}:{' '}
              {report.items_untested}
            </li>
          </ul>
        </section>
      )}

      <Dialog
        open={dialogOpen}
        title={
          editingId ? t('milestones.editTitle') : t('milestones.createTitle')
        }
        onClose={closeDialog}
        asForm
        onSubmit={() => void onSubmitDialog()}
        panelTestId={TestIds.milestonesDialogPanel}
        footer={
          <>
            <button
              type="button"
              className="btn secondary"
              onClick={closeDialog}
              disabled={busy}
              {...testIdProps(TestIds.milestonesDialogCancel)}
            >
              {t('common.cancel')}
            </button>
            <button
              type="submit"
              className="btn"
              disabled={busy || !name.trim()}
              {...testIdProps(TestIds.milestonesDialogSubmit)}
            >
              {editingId ? t('common.save') : t('milestones.create')}
            </button>
          </>
        }
      >
        <div className="field">
          <label htmlFor={nameInputId}>{t('milestones.name')}</label>
          <input
            id={nameInputId}
            value={name}
            onChange={(e) => setName(e.target.value)}
            {...testIdProps(TestIds.milestonesDialogName)}
          />
        </div>
        <div className="field">
          <label htmlFor={descInputId}>{t('milestones.description')}</label>
          <textarea
            id={descInputId}
            value={description}
            rows={2}
            onChange={(e) => setDescription(e.target.value)}
            {...testIdProps(TestIds.milestonesDialogDescription)}
          />
        </div>
        <div className="field">
          <label htmlFor={kindInputId}>{t('milestones.kind')}</label>
          <select
            id={kindInputId}
            value={kind}
            onChange={(e) =>
              setKind(e.target.value === 'release' ? 'release' : 'milestone')
            }
            {...testIdProps(TestIds.milestonesDialogKind)}
          >
            <option value="milestone">{t('milestones.kindMilestone')}</option>
            <option value="release">{t('milestones.kindRelease')}</option>
          </select>
        </div>
        <div className="field">
          <label htmlFor={statusInputId}>{t('milestones.status')}</label>
          <select
            id={statusInputId}
            value={status}
            onChange={(e) =>
              setStatus(e.target.value === 'closed' ? 'closed' : 'open')
            }
            {...testIdProps(TestIds.milestonesDialogStatus)}
          >
            <option value="open">{t('milestones.statusOpen')}</option>
            <option value="closed">{t('milestones.statusClosed')}</option>
          </select>
        </div>
        <div className="field">
          <label htmlFor={startInputId}>{t('milestones.startDate')}</label>
          <input
            id={startInputId}
            type="date"
            value={startDate}
            onChange={(e) => setStartDate(e.target.value)}
            {...testIdProps(TestIds.milestonesDialogStartDate)}
          />
        </div>
        <div className="field">
          <label htmlFor={endInputId}>{t('milestones.endDate')}</label>
          <input
            id={endInputId}
            type="date"
            value={endDate}
            onChange={(e) => setEndDate(e.target.value)}
            {...testIdProps(TestIds.milestonesDialogEndDate)}
          />
        </div>
        {dialogError && (
          <p
            className="error"
            style={{ marginTop: '0.75rem' }}
            {...testIdProps(TestIds.milestonesDialogError)}
          >
            {dialogError}
          </p>
        )}
      </Dialog>

      {confirmDialog}
    </div>
  )
}
