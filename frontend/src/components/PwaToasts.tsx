import { useEffect, useState } from 'react'
import { useNavigate } from 'react-router-dom'
import { ApiError } from '../api'
import { friendlyErrorMessage } from '../friendlyError'
import { casePath } from '../lib/caseUrls'
import { executionRunPath } from '../lib/runUrls'
import {
  getPwaState,
  subscribePwa,
  type PwaUpdateApi,
} from '../pwa/registerPwa'
import {
  dismissOfflineConflict,
  getSyncState,
  retryOfflineConflict,
  subscribeSync,
  syncOfflineQueue,
  type OfflineQueueConflict,
  type SyncState,
} from '../pwa/offlineSync'
import { useI18n } from '../i18n'
import { TestIds, testIdProps } from '../testing'

type BeforeInstallPromptEvent = Event & {
  prompt: () => Promise<void>
  userChoice: Promise<{ outcome: 'accepted' | 'dismissed' }>
}

const INSTALL_DISMISS_KEY = 'vulyk.pwa.installDismissed'

function conflictCaseLabel(
  conflict: OfflineQueueConflict,
  fallback: string,
): string {
  const key = conflict.caseKey?.trim()
  const title = conflict.caseTitle?.trim()
  if (key && title) return `${key}: ${title}`
  if (key) return key
  if (title) return title
  return fallback
}

function conflictReason(
  conflict: OfflineQueueConflict,
  t: (key: string, vars?: Record<string, string | number>) => string,
): string {
  return friendlyErrorMessage(
    new ApiError(conflict.message, conflict.status, conflict.code ?? undefined),
    t,
  )
}

export function PwaToasts() {
  const { t } = useI18n()
  const navigate = useNavigate()
  const [pwa, setPwa] = useState<PwaUpdateApi>(getPwaState)
  const [sync, setSync] = useState<SyncState>(getSyncState)
  const [installEvent, setInstallEvent] =
    useState<BeforeInstallPromptEvent | null>(null)
  const [installDismissed, setInstallDismissed] = useState(() => {
    try {
      return localStorage.getItem(INSTALL_DISMISS_KEY) === '1'
    } catch {
      return false
    }
  })
  const [offlineReadyAck, setOfflineReadyAck] = useState(false)

  useEffect(() => subscribePwa(setPwa), [])
  useEffect(() => subscribeSync(setSync), [])

  useEffect(() => {
    const onBip = (e: Event) => {
      e.preventDefault()
      setInstallEvent(e as BeforeInstallPromptEvent)
    }
    window.addEventListener('beforeinstallprompt', onBip)
    return () => window.removeEventListener('beforeinstallprompt', onBip)
  }, [])

  const showInstall = Boolean(installEvent) && !installDismissed
  const showUpdate = pwa.needRefresh
  const showOfflineReady = pwa.offlineReady && !offlineReadyAck
  const showOffline = !sync.online
  const showPending = sync.pending > 0
  const showConflicts = sync.conflicts.length > 0

  if (
    !showInstall &&
    !showUpdate &&
    !showOfflineReady &&
    !showOffline &&
    !showPending &&
    !showConflicts
  ) {
    return null
  }

  return (
    <div
      className="pwa-toasts"
      role="status"
      aria-live="polite"
      {...testIdProps(TestIds.pwaToasts)}
    >
      {showOffline && (
        <div
          className="pwa-toast pwa-toast-warn"
          {...testIdProps(TestIds.pwaToastOffline)}
        >
          <span>{t('pwa.offline')}</span>
        </div>
      )}
      {showPending && (
        <div className="pwa-toast" {...testIdProps(TestIds.pwaToastPending)}>
          <span>
            {t('pwa.queued', { count: sync.pending })}
            {sync.syncing
              ? ` ${t('pwa.syncing')}`
              : sync.online
                ? ''
                : ` ${t('pwa.waitingNetwork')}`}
          </span>
          {sync.online && !sync.syncing && (
            <button
              type="button"
              className="btn secondary"
              onClick={() => void syncOfflineQueue()}
              {...testIdProps(TestIds.pwaSyncNowButton)}
            >
              {t('pwa.syncNow')}
            </button>
          )}
        </div>
      )}
      {sync.conflicts.map((conflict) => {
        const caseLabel = conflictCaseLabel(
          conflict,
          t('pwa.queueConflictUnknownCase'),
        )
        const reason = conflictReason(conflict, t)
        const caseRef =
          conflict.caseKey?.trim() || conflict.caseId?.trim() || null
        const isConflict = conflict.status === 409
        return (
          <div
            key={conflict.id}
            className="pwa-toast pwa-toast-warn"
            {...testIdProps(TestIds.pwaToastConflict)}
          >
            <span>{t('pwa.queueConflict', { case: caseLabel, reason })}</span>
            <button
              type="button"
              className="btn secondary"
              onClick={() => void retryOfflineConflict(conflict.id)}
              {...testIdProps(TestIds.pwaConflictRetryButton)}
            >
              {t('pwa.retry')}
            </button>
            <button
              type="button"
              className="btn secondary"
              onClick={() => dismissOfflineConflict(conflict.id)}
              {...testIdProps(TestIds.pwaConflictDiscardButton)}
            >
              {t('pwa.discard')}
            </button>
            {caseRef && (
              <button
                type="button"
                className="btn secondary"
                onClick={() => navigate(casePath(caseRef))}
                {...testIdProps(TestIds.pwaConflictOpenCaseButton)}
              >
                {t('pwa.openCase')}
              </button>
            )}
            {isConflict && (
              <button
                type="button"
                className="btn"
                onClick={() =>
                  navigate(
                    executionRunPath(
                      { id: conflict.runId },
                      conflict.caseId?.trim() || caseRef || undefined,
                    ),
                  )
                }
                {...testIdProps(TestIds.pwaConflictResolveButton)}
              >
                {t('pwa.resolveConflict')}
              </button>
            )}
          </div>
        )
      })}
      {showUpdate && (
        <div
          className="pwa-toast pwa-toast-accent"
          {...testIdProps(TestIds.pwaToastUpdate)}
        >
          <span>{t('pwa.updateReady')}</span>
          <button
            type="button"
            className="btn"
            onClick={() => pwa.update()}
            {...testIdProps(TestIds.pwaUpdateButton)}
          >
            {t('pwa.update')}
          </button>
        </div>
      )}
      {showOfflineReady && (
        <div
          className="pwa-toast"
          {...testIdProps(TestIds.pwaToastOfflineReady)}
        >
          <span>{t('pwa.offlineReady')}</span>
          <button
            type="button"
            className="btn secondary"
            onClick={() => setOfflineReadyAck(true)}
            {...testIdProps(TestIds.pwaDismissButton)}
          >
            {t('pwa.dismiss')}
          </button>
        </div>
      )}
      {showInstall && (
        <div
          className="pwa-toast pwa-toast-accent"
          {...testIdProps(TestIds.pwaToastInstall)}
        >
          <span>{t('pwa.installPrompt')}</span>
          <button
            type="button"
            className="btn"
            onClick={() => {
              void (async () => {
                if (!installEvent) return
                await installEvent.prompt()
                await installEvent.userChoice
                setInstallEvent(null)
              })()
            }}
            {...testIdProps(TestIds.pwaInstallButton)}
          >
            {t('pwa.install')}
          </button>
          <button
            type="button"
            className="btn secondary"
            onClick={() => {
              try {
                localStorage.setItem(INSTALL_DISMISS_KEY, '1')
              } catch {
                /* ignore */
              }
              setInstallDismissed(true)
            }}
            {...testIdProps(TestIds.pwaInstallDismissButton)}
          >
            {t('pwa.notNow')}
          </button>
        </div>
      )}
    </div>
  )
}
