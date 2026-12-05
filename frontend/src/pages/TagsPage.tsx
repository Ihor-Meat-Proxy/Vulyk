import { useCallback, useEffect, useId, useState, type FormEvent } from 'react'
import { ApiError, api, type Tag } from '../api'
import { Dialog } from '../components/Dialog'
import { useConfirmDialog } from '../hooks/useConfirmDialog'
import { useProjectPermissions } from '../hooks/useProjectPermissions'
import { useI18n } from '../i18n'
import { TestIds, listItemProps, testIdProps } from '../testing'

type Props = {
  projectId: string | null
}

const DEFAULT_COLOR = '#0f6b4c'

export function TagsPage({ projectId }: Props) {
  const { t } = useI18n()
  const { can } = useProjectPermissions(projectId)
  const canManage = can('create_edit_cases')
  const { confirmAsync, confirmDialog } = useConfirmDialog()
  const [items, setItems] = useState<Tag[]>([])
  const [error, setError] = useState<string | null>(null)
  const [loading, setLoading] = useState(false)
  const [busy, setBusy] = useState(false)

  const [dialogOpen, setDialogOpen] = useState(false)
  const [editingId, setEditingId] = useState<string | null>(null)
  const [name, setName] = useState('')
  const [color, setColor] = useState(DEFAULT_COLOR)
  const [dialogError, setDialogError] = useState<string | null>(null)
  const nameInputId = useId()
  const colorInputId = useId()

  const refresh = useCallback(async () => {
    if (!projectId) {
      setItems([])
      return
    }
    setLoading(true)
    try {
      setItems(await api.listTags(projectId))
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
    setColor(DEFAULT_COLOR)
    setDialogError(null)
    setDialogOpen(true)
  }

  const openEdit = (tag: Tag) => {
    setEditingId(tag.id)
    setName(tag.name)
    setColor(tag.color || DEFAULT_COLOR)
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
      setDialogError(t('tags.nameRequired'))
      return
    }
    setBusy(true)
    setDialogError(null)
    try {
      if (editingId) {
        await api.updateTag(projectId, editingId, {
          name: trimmed,
          color: color.trim() || DEFAULT_COLOR,
        })
      } else {
        await api.createTag(projectId, {
          name: trimmed,
          color: color.trim() || DEFAULT_COLOR,
        })
      }
      setDialogOpen(false)
      await refresh()
    } catch (err) {
      if (err instanceof ApiError && err.status === 409) {
        setDialogError(t('tags.nameTaken'))
      } else {
        setDialogError(err instanceof Error ? err.message : String(err))
      }
    } finally {
      setBusy(false)
    }
  }

  const onDelete = async (item: Tag) => {
    if (!projectId || !canManage) return
    const ok = await confirmAsync({
      title: t('tags.deleteTitle'),
      message: t('tags.deleteConfirm', { name: item.name }),
      confirmLabel: t('common.delete'),
      variant: 'danger',
    })
    if (!ok) return
    setBusy(true)
    try {
      await api.deleteTag(projectId, item.id)
      setError(null)
      await refresh()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  if (!projectId) {
    return <p className="muted">{t('cases.selectProject')}</p>
  }

  return (
    <div className="panel" {...testIdProps(TestIds.tagsPage)}>
      <div className="detail-header">
        <h1 {...testIdProps(TestIds.pageHeading)}>{t('nav.tags')}</h1>
        {canManage && (
          <button
            type="button"
            className="btn"
            onClick={openCreate}
            disabled={busy}
            {...testIdProps(TestIds.tagsCreateButton)}
          >
            {t('tags.create')}
          </button>
        )}
      </div>
      <p className="muted" style={{ marginTop: 0 }}>
        {t('tags.help')}
      </p>

      {error && (
        <p className="error" {...testIdProps(TestIds.tagsError)}>
          {error}
        </p>
      )}

      {loading ? (
        <p className="muted" {...testIdProps(TestIds.tagsLoading)}>
          {t('common.loading')}
        </p>
      ) : items.length === 0 ? (
        <p className="muted" {...testIdProps(TestIds.tagsEmpty)}>
          {t('tags.empty')}
        </p>
      ) : (
        <table className="table" {...testIdProps(TestIds.tagsList)}>
          <thead>
            <tr>
              <th>{t('tags.colName')}</th>
              <th>{t('tags.colColor')}</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {items.map((item, index) => (
              <tr
                key={item.id}
                {...listItemProps(TestIds.tagRow, {
                  entityId: item.id,
                  index,
                })}
              >
                <td {...testIdProps(TestIds.tagRowName)}>{item.name}</td>
                <td>
                  <span
                    className="tag-chip"
                    style={{ borderColor: item.color }}
                    {...testIdProps(TestIds.tagRowColor)}
                  >
                    {item.color}
                  </span>
                </td>
                <td>
                  {canManage && (
                    <div className="req-form" style={{ margin: 0 }}>
                      <button
                        type="button"
                        className="btn secondary"
                        onClick={() => openEdit(item)}
                        disabled={busy}
                        {...testIdProps(TestIds.tagRowEdit)}
                      >
                        {t('common.edit')}
                      </button>
                      <button
                        type="button"
                        className="btn secondary"
                        onClick={() => void onDelete(item)}
                        disabled={busy}
                        {...testIdProps(TestIds.tagRowDelete)}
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
        title={editingId ? t('tags.editTitle') : t('tags.createTitle')}
        onClose={closeDialog}
        asForm
        onSubmit={() => void onSubmitDialog()}
        panelTestId={TestIds.tagsDialogPanel}
        footer={
          <>
            <button
              type="button"
              className="btn secondary"
              onClick={closeDialog}
              disabled={busy}
              {...testIdProps(TestIds.tagsDialogCancel)}
            >
              {t('common.cancel')}
            </button>
            <button
              type="submit"
              className="btn"
              disabled={busy || !name.trim()}
              {...testIdProps(TestIds.tagsDialogSubmit)}
            >
              {editingId ? t('common.save') : t('tags.create')}
            </button>
          </>
        }
      >
        <div className="field">
          <label htmlFor={nameInputId}>{t('tags.name')}</label>
          <input
            id={nameInputId}
            value={name}
            onChange={(e) => setName(e.target.value)}
            {...testIdProps(TestIds.tagsDialogName)}
          />
        </div>
        <div className="field">
          <label htmlFor={colorInputId}>{t('tags.color')}</label>
          <input
            id={colorInputId}
            type="color"
            value={/^#[0-9a-fA-F]{6}$/.test(color) ? color : DEFAULT_COLOR}
            onChange={(e) => setColor(e.target.value)}
            {...testIdProps(TestIds.tagsDialogColor)}
          />
        </div>
        {dialogError && (
          <p
            className="error"
            style={{ marginTop: '0.75rem' }}
            {...testIdProps(TestIds.tagsDialogError)}
          >
            {dialogError}
          </p>
        )}
      </Dialog>

      {confirmDialog}
    </div>
  )
}
