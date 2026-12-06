import { useI18n } from '../i18n'
import { testIdProps } from '../testing'

type Props = {
  paused: boolean
  pendingCount: number
  onTogglePause: () => void
  onApply: () => void
  /** LIVE / Paused badge test id (reuse existing detail/execution ids). */
  badgeTestId: string
  pauseTestId: string
  applyTestId: string
}

/**
 * Pause/buffer controls for live run views (WCAG 2.2.2).
 * Badge text distinguishes live vs paused (not colour alone).
 */
export function LiveRunUpdateControls({
  paused,
  pendingCount,
  onTogglePause,
  onApply,
  badgeTestId,
  pauseTestId,
  applyTestId,
}: Props) {
  const { t } = useI18n()
  const badgeLabel = paused ? t('runs.paused') : t('runs.live')

  return (
    <>
      <span
        className={`badge run-live-badge${paused ? ' run-live-badge-paused' : ''}`}
        role="status"
        aria-label={
          paused ? t('runs.updatesPausedAria') : t('runs.updatesLiveAria')
        }
        data-live-state={paused ? 'paused' : 'live'}
        {...testIdProps(badgeTestId)}
      >
        {badgeLabel}
      </span>
      <button
        type="button"
        className="btn secondary run-live-pause-btn"
        aria-pressed={paused}
        onClick={onTogglePause}
        {...testIdProps(pauseTestId)}
      >
        {paused ? t('runs.resumeUpdates') : t('runs.pauseUpdates')}
      </button>
      {paused && pendingCount > 0 ? (
        <button
          type="button"
          className="btn run-live-apply-btn"
          onClick={onApply}
          {...testIdProps(applyTestId)}
        >
          {t('runs.applyNewResults', { count: pendingCount })}
        </button>
      ) : null}
    </>
  )
}
