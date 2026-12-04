/** localStorage: hide the “Save as shared step” prompt project-wide. */
export const SAVE_AS_SHARED_DISMISS_KEY = 'vulyk.saveAsSharedStep.dismissed'

export function isSaveAsSharedPrefDismissed(): boolean {
  try {
    return localStorage.getItem(SAVE_AS_SHARED_DISMISS_KEY) === '1'
  } catch {
    return false
  }
}

export function setSaveAsSharedPrefDismissed(): void {
  try {
    localStorage.setItem(SAVE_AS_SHARED_DISMISS_KEY, '1')
  } catch {
    /* private mode / quota */
  }
}

export function shouldShowSaveAsSharedPrompt(opts: {
  editing: boolean
  eligible: boolean
  linked: boolean
  isCall: boolean
  prefDismissed: boolean
  stepDismissed: boolean
  action: string
}): boolean {
  return (
    opts.editing &&
    opts.eligible &&
    !opts.linked &&
    !opts.isCall &&
    !opts.prefDismissed &&
    !opts.stepDismissed &&
    opts.action.trim().length > 0
  )
}

/** Derive a shared-step name from the action; `attempt` > 1 appends a suffix. */
export function sharedStepNameFromAction(
  action: string,
  attempt = 1,
): string {
  const base =
    action.trim().split(/\r?\n/)[0]?.trim().slice(0, 80) || 'Shared step'
  if (attempt <= 1) return base
  const suffix = ` (${attempt})`
  return `${base.slice(0, Math.max(1, 80 - suffix.length))}${suffix}`
}
