/**
 * Shared P/F/B/S result shortcuts for run execution (#516 / #528).
 * Prefs key is shared with the #518 disable/remap setting when present.
 */

export const RESULT_SHORTCUTS_STORAGE_KEY = 'vulyk.resultShortcuts'

export type ResultShortcutStatus =
  | 'Passed'
  | 'Failed'
  | 'Blocked'
  | 'Skipped'

/** Default single-key map (lowercase). */
export const DEFAULT_RESULT_SHORTCUT_KEYS: Record<
  ResultShortcutStatus,
  string
> = {
  Passed: 'p',
  Failed: 'f',
  Blocked: 'b',
  Skipped: 's',
}

export type ResultShortcutPrefs = {
  /** When false, character keys do not record results (WCAG SC 2.1.4). Default true. */
  enabled: boolean
  /** Optional remaps: status → single character (stored lowercase). */
  keys?: Partial<Record<ResultShortcutStatus, string>>
}

export const DEFAULT_RESULT_SHORTCUT_PREFS: ResultShortcutPrefs = {
  enabled: true,
}

function normalizeKeyChar(raw: string | undefined): string | null {
  if (!raw) return null
  const k = raw.trim().toLowerCase()
  if (k.length !== 1) return null
  if (!/[a-z0-9]/.test(k)) return null
  return k
}

/** Merge prefs with defaults; invalid remap chars fall back to defaults. */
export function resolveResultShortcutKeys(
  prefs: ResultShortcutPrefs = DEFAULT_RESULT_SHORTCUT_PREFS,
): Record<ResultShortcutStatus, string> {
  const out = { ...DEFAULT_RESULT_SHORTCUT_KEYS }
  if (!prefs.keys) return out
  for (const status of Object.keys(DEFAULT_RESULT_SHORTCUT_KEYS) as ResultShortcutStatus[]) {
    const normalized = normalizeKeyChar(prefs.keys[status])
    if (normalized) out[status] = normalized
  }
  return out
}

/** Invert status→key into key→status for event matching. */
export function resultShortcutKeyToStatus(
  prefs: ResultShortcutPrefs = DEFAULT_RESULT_SHORTCUT_PREFS,
): Record<string, ResultShortcutStatus> {
  const keys = resolveResultShortcutKeys(prefs)
  const map: Record<string, ResultShortcutStatus> = {}
  for (const status of Object.keys(keys) as ResultShortcutStatus[]) {
    map[keys[status]] = status
  }
  return map
}

export function loadResultShortcutPrefs(
  storage: Pick<Storage, 'getItem'> | null = typeof localStorage !== 'undefined'
    ? localStorage
    : null,
): ResultShortcutPrefs {
  if (!storage) return { ...DEFAULT_RESULT_SHORTCUT_PREFS }
  try {
    const raw = storage.getItem(RESULT_SHORTCUTS_STORAGE_KEY)
    if (!raw) return { ...DEFAULT_RESULT_SHORTCUT_PREFS }
    const parsed = JSON.parse(raw) as Partial<ResultShortcutPrefs>
    return {
      enabled: parsed.enabled !== false,
      keys: parsed.keys,
    }
  } catch {
    return { ...DEFAULT_RESULT_SHORTCUT_PREFS }
  }
}

export function saveResultShortcutPrefs(
  prefs: ResultShortcutPrefs,
  storage: Pick<Storage, 'setItem'> | null = typeof localStorage !== 'undefined'
    ? localStorage
    : null,
): void {
  if (!storage) return
  try {
    storage.setItem(RESULT_SHORTCUTS_STORAGE_KEY, JSON.stringify(prefs))
  } catch {
    /* private mode / quota */
  }
}

/**
 * Resolve a keydown to a result status, or null if it should be ignored.
 * Ignores modifiers, repeats, and when shortcuts are disabled.
 */
export function matchResultShortcut(
  e: Pick<
    KeyboardEvent,
    'key' | 'metaKey' | 'ctrlKey' | 'altKey' | 'repeat'
  >,
  prefs: ResultShortcutPrefs = loadResultShortcutPrefs(),
): ResultShortcutStatus | null {
  if (!prefs.enabled) return null
  if (e.repeat) return null
  if (e.metaKey || e.ctrlKey || e.altKey) return null
  const key = e.key.length === 1 ? e.key.toLowerCase() : ''
  if (!key) return null
  return resultShortcutKeyToStatus(prefs)[key] ?? null
}

/** j/k or arrow keys: move current case without recording a result. */
export function matchResultNavShortcut(
  e: Pick<
    KeyboardEvent,
    'key' | 'metaKey' | 'ctrlKey' | 'altKey' | 'repeat'
  >,
): 'next' | 'prev' | null {
  if (e.repeat) return null
  if (e.metaKey || e.ctrlKey || e.altKey) return null
  const key = e.key
  if (key === 'j' || key === 'J' || key === 'ArrowDown') return 'next'
  if (key === 'k' || key === 'K' || key === 'ArrowUp') return 'prev'
  return null
}
