import type { MouseEvent } from 'react'
import { useI18n } from '../i18n'
import { TestIds, testIdProps } from '../testing'

type Props = {
  busy?: boolean
  onAccept: () => void
  onDismiss: () => void
  onDontShowAgain: () => void
}

/** Keep focus in the step field so blur→re-render does not swallow the click. */
function keepFocus(e: MouseEvent) {
  e.preventDefault()
}

/** Subtle inline chip: save this draft step as a shared library block. */
export function SaveAsSharedStepPrompt({
  busy = false,
  onAccept,
  onDismiss,
  onDontShowAgain,
}: Props) {
  const { t } = useI18n()
  return (
    <div
      className="save-as-shared-prompt"
      role="group"
      aria-label={t('cases.saveAsSharedPromptLabel')}
      {...testIdProps(TestIds.caseDetailSaveAsSharedPrompt)}
    >
      <button
        type="button"
        className="linkish"
        disabled={busy}
        onMouseDown={keepFocus}
        onClick={onAccept}
        {...testIdProps(TestIds.caseDetailSaveAsSharedAccept)}
      >
        {t('cases.saveAsSharedStep')}
      </button>
      <button
        type="button"
        className="linkish"
        disabled={busy}
        onMouseDown={keepFocus}
        onClick={onDismiss}
        {...testIdProps(TestIds.caseDetailSaveAsSharedDismiss)}
      >
        {t('cases.saveAsSharedDismiss')}
      </button>
      <button
        type="button"
        className="linkish"
        disabled={busy}
        onMouseDown={keepFocus}
        onClick={onDontShowAgain}
        {...testIdProps(TestIds.caseDetailSaveAsSharedDontShowAgain)}
      >
        {t('cases.saveAsSharedDontShowAgain')}
      </button>
    </div>
  )
}
