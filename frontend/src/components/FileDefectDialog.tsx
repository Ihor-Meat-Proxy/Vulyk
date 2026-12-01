import { useEffect, useId, useState, type FormEvent } from 'react'
import {
  ApiError,
  api,
  type CreateDefectBody,
  type IntegrationPublic,
  type LinkDefectBody,
} from '../api'
import { Dialog } from './Dialog'
import { useI18n } from '../i18n'
import { TestIds, testIdProps } from '../testing'

export type FileDefectPrefill = {
  title?: string
  description?: string
  steps_to_reproduce?: string
  result_id?: string | null
  case_id?: string | null
  case_key?: string | null
}

type Props = {
  projectId: string
  open: boolean
  onClose: () => void
  onSaved: () => void
  /** Prefer create-via-ALM when integrations exist; link always available. */
  mode?: 'create' | 'link'
  prefill?: FileDefectPrefill
}

export function FileDefectDialog({
  projectId,
  open,
  onClose,
  onSaved,
  mode: initialMode = 'link',
  prefill,
}: Props) {
  const { t } = useI18n()
  const [mode, setMode] = useState<'create' | 'link'>(initialMode)
  const [integrations, setIntegrations] = useState<IntegrationPublic[]>([])
  const [integrationId, setIntegrationId] = useState('')
  const [title, setTitle] = useState('')
  const [description, setDescription] = useState('')
  const [steps, setSteps] = useState('')
  const [externalKey, setExternalKey] = useState('')
  const [externalUrl, setExternalUrl] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const titleId = useId()
  const descId = useId()
  const stepsId = useId()
  const integrationIdInput = useId()
  const keyId = useId()
  const urlId = useId()

  useEffect(() => {
    if (!open) return
    setMode(initialMode)
    setTitle(prefill?.title?.trim() || '')
    setDescription(prefill?.description?.trim() || '')
    setSteps(prefill?.steps_to_reproduce?.trim() || '')
    setExternalKey('')
    setExternalUrl('')
    setError(null)
    void (async () => {
      try {
        const rows = await api.listIntegrations(projectId)
        const enabled = rows.filter((r) => r.enabled)
        setIntegrations(enabled)
        setIntegrationId(enabled[0]?.id ?? '')
        if (initialMode === 'create' && enabled.length === 0) {
          setMode('link')
        }
      } catch {
        setIntegrations([])
        setMode('link')
      }
    })()
  }, [open, projectId, initialMode, prefill])

  const close = () => {
    if (busy) return
    onClose()
  }

  const onSubmit = async (e?: FormEvent) => {
    e?.preventDefault()
    const trimmed = title.trim()
    if (!trimmed) {
      setError(t('defects.titleRequired'))
      return
    }
    setBusy(true)
    setError(null)
    try {
      if (mode === 'create') {
        if (!integrationId) {
          setError(t('defects.integrationRequired'))
          setBusy(false)
          return
        }
        const body: CreateDefectBody = {
          integration_id: integrationId,
          title: trimmed,
          description: description.trim(),
          steps_to_reproduce: steps.trim(),
          result_id: prefill?.result_id ?? null,
          case_id: prefill?.case_id ?? null,
        }
        await api.createDefect(projectId, body)
      } else {
        const body: LinkDefectBody = {
          title: trimmed,
          external_key: externalKey.trim() || null,
          external_url: externalUrl.trim(),
          integration_id: integrationId || null,
          result_id: prefill?.result_id ?? null,
          case_id: prefill?.case_id ?? null,
        }
        await api.linkDefect(projectId, body)
      }
      onSaved()
      onClose()
    } catch (err) {
      if (err instanceof ApiError) {
        setError(err.message)
      } else {
        setError(err instanceof Error ? err.message : String(err))
      }
    } finally {
      setBusy(false)
    }
  }

  return (
    <Dialog
      open={open}
      onClose={close}
      title={
        prefill?.result_id
          ? t('defects.fileFromFailureTitle')
          : mode === 'create'
            ? t('defects.createTitle')
            : t('defects.linkTitle')
      }
      panelTestId={TestIds.defectsDialogPanel}
    >
      <form onSubmit={(e) => void onSubmit(e)}>
        <div className="form-row" style={{ gap: '0.75rem', flexWrap: 'wrap' }}>
          <label>
            <input
              type="radio"
              name="defect-mode"
              checked={mode === 'link'}
              onChange={() => setMode('link')}
              {...testIdProps(TestIds.defectsDialogModeLink)}
            />{' '}
            {t('defects.modeLink')}
          </label>
          <label>
            <input
              type="radio"
              name="defect-mode"
              checked={mode === 'create'}
              disabled={integrations.length === 0}
              onChange={() => setMode('create')}
              {...testIdProps(TestIds.defectsDialogModeCreate)}
            />{' '}
            {t('defects.modeCreate')}
          </label>
        </div>

        {prefill?.case_key ? (
          <p className="muted" {...testIdProps(TestIds.defectsDialogCaseKey)}>
            {t('defects.linkedCase')}: {prefill.case_key}
          </p>
        ) : null}

        <label htmlFor={titleId}>{t('defects.title')}</label>
        <input
          id={titleId}
          value={title}
          onChange={(e) => setTitle(e.target.value)}
          required
          {...testIdProps(TestIds.defectsDialogTitle)}
        />

        <label htmlFor={descId}>{t('defects.description')}</label>
        <textarea
          id={descId}
          value={description}
          onChange={(e) => setDescription(e.target.value)}
          rows={3}
          {...testIdProps(TestIds.defectsDialogDescription)}
        />

        {mode === 'create' ? (
          <>
            <label htmlFor={stepsId}>{t('defects.steps')}</label>
            <textarea
              id={stepsId}
              value={steps}
              onChange={(e) => setSteps(e.target.value)}
              rows={3}
              {...testIdProps(TestIds.defectsDialogSteps)}
            />
            <label htmlFor={integrationIdInput}>
              {t('defects.integration')}
            </label>
            <select
              id={integrationIdInput}
              value={integrationId}
              onChange={(e) => setIntegrationId(e.target.value)}
              {...testIdProps(TestIds.defectsDialogIntegration)}
            >
              {integrations.map((i) => (
                <option key={i.id} value={i.id}>
                  {i.name} ({i.kind})
                </option>
              ))}
            </select>
          </>
        ) : (
          <>
            <label htmlFor={keyId}>{t('defects.externalKey')}</label>
            <input
              id={keyId}
              value={externalKey}
              onChange={(e) => setExternalKey(e.target.value)}
              {...testIdProps(TestIds.defectsDialogExternalKey)}
            />
            <label htmlFor={urlId}>{t('defects.externalUrl')}</label>
            <input
              id={urlId}
              value={externalUrl}
              onChange={(e) => setExternalUrl(e.target.value)}
              {...testIdProps(TestIds.defectsDialogExternalUrl)}
            />
          </>
        )}

        {error ? (
          <p className="error" {...testIdProps(TestIds.defectsDialogError)}>
            {error}
          </p>
        ) : null}

        <div className="dialog-actions">
          <button
            type="button"
            className="btn secondary"
            disabled={busy}
            onClick={close}
            {...testIdProps(TestIds.defectsDialogCancel)}
          >
            {t('common.cancel')}
          </button>
          <button
            type="submit"
            className="btn"
            disabled={busy}
            {...testIdProps(TestIds.defectsDialogSubmit)}
          >
            {busy ? t('common.loading') : t('common.save')}
          </button>
        </div>
      </form>
    </Dialog>
  )
}
