import type { ResultStatus } from './api'
import { isEditableTarget } from './platform'

/**
 * Browser mirror for character-key result shortcuts (WCAG SC 2.1.4).
 * Signed-in users also persist `character_key_shortcuts` via PATCH /auth/me.
 * #516 / #528: read via `readResultShortcutPrefs` / `shouldHandleResultShortcut`
 * before recording P/F/B/S (or remapped keys).
 */
export const RESULT_SHORTCUTS_STORAGE_KEY = 'vulyk.resultShortcuts'

/** Default single-character keys for run/execution result recording. */
export const DEFAULT_RESULT_SHORTCUT_MAP = {
  p: 'Passed',
  f: 'Failed',
  b: 'Blocked',
  s: 'Skipped',
} as const satisfies Record<string, ResultStatus>

export type ResultShortcutStatus =
  (typeof DEFAULT_RESULT_SHORTCUT_MAP)[keyof typeof DEFAULT_RESULT_SHORTCUT_MAP]

export type ResultShortcutPrefs = {
  /** When false, character keys must not record results. Default true. */
  enabled: boolean
  /**
   * Lowercase single-character key → status. Defaults P/F/B/S.
   * Remap UI can overwrite; buttons / cheat sheet ignore this map.
   */
  map: Record<string, ResultShortcutStatus>
}

export const DEFAULT_RESULT_SHORTCUT_PREFS: ResultShortcutPrefs = {
  enabled: true,
  map: { ...DEFAULT_RESULT_SHORTCUT_MAP },
}

function normalizeMap(raw: unknown): Record<string, ResultShortcutStatus> {
  const out: Record<string, ResultShortcutStatus> = {
    ...DEFAULT_RESULT_SHORTCUT_MAP,
  }
  if (!raw || typeof raw !== 'object') return out
  const allowed = new Set<ResultShortcutStatus>([
    'Passed',
    'Failed',
    'Blocked',
    'Skipped',
  ])
  // Invert status→key or accept key→status shapes.
  for (const [k, v] of Object.entries(raw as Record<string, unknown>)) {
    if (typeof v !== 'string') continue
    const key = k.trim().toLowerCase()
    const val = v.trim()
    if (key.length === 1 && allowed.has(val as ResultShortcutStatus)) {
      // Drop any other key pointing at the same status so remaps stay 1:1.
      for (const [existingKey, status] of Object.entries(out)) {
        if (status === val && existingKey !== key) delete out[existingKey]
      }
      out[key] = val as ResultShortcutStatus
      continue
    }
    // status → key form: { passed: "q" }
    const statusFromField = statusFieldToResult(key)
    if (statusFromField && val.length === 1 && /^[a-z0-9]$/i.test(val)) {
      const ch = val.toLowerCase()
      for (const [existingKey, status] of Object.entries(out)) {
        if (status === statusFromField && existingKey !== ch) {
          delete out[existingKey]
        }
      }
      out[ch] = statusFromField
    }
  }
  return out
}

function statusFieldToResult(field: string): ResultShortcutStatus | null {
  switch (field.toLowerCase()) {
    case 'passed':
    case 'pass':
      return 'Passed'
    case 'failed':
    case 'fail':
      return 'Failed'
    case 'blocked':
    case 'block':
      return 'Blocked'
    case 'skipped':
    case 'skip':
      return 'Skipped'
    default:
      return null
  }
}

export function normalizeResultShortcutPrefs(
  partial: Partial<ResultShortcutPrefs> & {
    character_key_shortcuts?: boolean
  },
): ResultShortcutPrefs {
  const enabled =
    partial.enabled ??
    partial.character_key_shortcuts ??
    DEFAULT_RESULT_SHORTCUT_PREFS.enabled
  return {
    enabled: Boolean(enabled),
    map: normalizeMap(partial.map),
  }
}

export function readResultShortcutPrefs(): ResultShortcutPrefs {
  try {
    const raw = localStorage.getItem(RESULT_SHORTCUTS_STORAGE_KEY)
    if (!raw)
      return {
        ...DEFAULT_RESULT_SHORTCUT_PREFS,
        map: { ...DEFAULT_RESULT_SHORTCUT_MAP },
      }
    const parsed = JSON.parse(raw) as Partial<ResultShortcutPrefs> & {
      character_key_shortcuts?: boolean
    }
    return normalizeResultShortcutPrefs(parsed)
  } catch {
    return {
      ...DEFAULT_RESULT_SHORTCUT_PREFS,
      map: { ...DEFAULT_RESULT_SHORTCUT_MAP },
    }
  }
}

export function writeResultShortcutPrefs(prefs: ResultShortcutPrefs): void {
  try {
    localStorage.setItem(
      RESULT_SHORTCUTS_STORAGE_KEY,
      JSON.stringify({
        enabled: prefs.enabled,
        map: prefs.map,
      }),
    )
  } catch {
    /* ignore quota / private mode */
  }
}

/** Merge server `character_key_shortcuts` with local map (remap is browser-local until a remap API lands). */
export function resultShortcutPrefsFromApi(
  characterKeyShortcuts: boolean | null | undefined,
  local: ResultShortcutPrefs = readResultShortcutPrefs(),
): ResultShortcutPrefs {
  return {
    enabled:
      characterKeyShortcuts === undefined || characterKeyShortcuts === null
        ? local.enabled
        : Boolean(characterKeyShortcuts),
    map: local.map,
  }
}

export function resultStatusForKey(
  key: string,
  prefs: ResultShortcutPrefs = readResultShortcutPrefs(),
): ResultShortcutStatus | null {
  if (!prefs.enabled) return null
  const ch = key.length === 1 ? key.toLowerCase() : ''
  if (!ch) return null
  return prefs.map[ch] ?? null
}

/**
 * Whether a keydown should record a result. Returns the status, or null to ignore.
 * Callers (#516/#528) must still no-op when this returns null.
 */
export function shouldHandleResultShortcut(
  e: Pick<
    KeyboardEvent,
    'key' | 'metaKey' | 'ctrlKey' | 'altKey' | 'shiftKey' | 'repeat'
  > & { target: EventTarget | null },
  prefs: ResultShortcutPrefs = readResultShortcutPrefs(),
): ResultShortcutStatus | null {
  if (!prefs.enabled) return null
  if (e.repeat) return null
  if (e.metaKey || e.ctrlKey || e.altKey || e.shiftKey) return null
  if (isEditableTarget(e.target)) return null
  return resultStatusForKey(e.key, prefs)
}
