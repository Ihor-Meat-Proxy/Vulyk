import { useI18n } from '../i18n'
import { TestIds, testIdProps } from '../testing'

/** Keyboard-accessible loading state while a lazy route chunk loads. */
export function RouteFallback() {
  const { t } = useI18n()
  return (
    <p
      className="muted"
      role="status"
      aria-live="polite"
      tabIndex={0}
      style={{ margin: '1.5rem 1rem' }}
      {...testIdProps(TestIds.routeFallback)}
    >
      {t('common.loading')}
    </p>
  )
}
