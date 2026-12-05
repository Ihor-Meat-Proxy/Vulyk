import { isEditableTarget } from '../platform'

/** localStorage: `'0'`/`'false'` disables P/F/B/S result shortcuts (default: enabled). */
export const RESULT_SHORTCUTS_ENABLED_KEY = 'vulyk.resultShortcuts.enabled'

/** Default single-key → result status. Exported for #518 remap / #528 execution loop. */
export const DEFAULT_RESULT_SHORTCUTS: Readonly<Record<string, string>> = {
  p: 'Passed',
  f: 'Failed',
  b: 'Blocked',
  s: 'Skipped',
}

/** Status → key label for button tooltips until the ? cheat sheet (#517) lands. */
export const RESULT_SHORTCUT_KEY_BY_STATUS: Readonly<Record<string, string>> = {
  Passed: 'P',
  Failed: 'F',
  Blocked: 'B',
  Skipped: 'S',
}

export function areResultShortcutsEnabled(
  storage: Pick<Storage, 'getItem'> | null = typeof localStorage !== 'undefined'
    ? localStorage
    : null,
): boolean {
  if (!storage) return true
  try {
    const raw = storage.getItem(RESULT_SHORTCUTS_ENABLED_KEY)
    if (raw == null) return true
    return raw !== '0' && raw.toLowerCase() !== 'false'
  } catch {
    return true
  }
}

export function resultStatusForShortcutKey(
  key: string,
  map: Readonly<Record<string, string>> = DEFAULT_RESULT_SHORTCUTS,
): string | null {
  if (key.length !== 1) return null
  return map[key.toLowerCase()] ?? null
}

/**
 * Resolve a P/F/B/S result shortcut, or null when it must not fire
 * (disabled pref, editable target, modifiers, repeat, saving).
 */
export function shouldHandleResultShortcut(
  e: Pick<
    KeyboardEvent,
    'key' | 'metaKey' | 'ctrlKey' | 'altKey' | 'shiftKey' | 'repeat'
  > & { target: EventTarget | null },
  opts: {
    saving?: boolean
    /** Override pref read (tests). Default: localStorage, enabled when unset. */
    enabled?: boolean
    map?: Readonly<Record<string, string>>
  } = {},
): string | null {
  const enabled =
    opts.enabled ?? areResultShortcutsEnabled()
  if (!enabled) return null
  if (opts.saving) return null
  if (e.repeat) return null
  if (e.metaKey || e.ctrlKey || e.altKey || e.shiftKey) return null
  if (isEditableTarget(e.target)) return null
  return resultStatusForShortcutKey(e.key, opts.map)
}
