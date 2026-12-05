import { useCallback, useEffect, useState } from 'react'
import { api } from '../api'
import { useAuth } from '../auth'
import {
  type ResultShortcutPrefs,
  readResultShortcutPrefs,
  resultShortcutPrefsFromApi,
  writeResultShortcutPrefs,
} from '../resultShortcuts'

/**
 * Character-key shortcut preference (enable/disable). Defaults on.
 * Persists to localStorage always; PATCH /auth/me when signed in.
 */
export function useResultShortcutPrefs() {
  const { user, refreshStatus } = useAuth()
  const [prefs, setPrefs] = useState<ResultShortcutPrefs>(() =>
    readResultShortcutPrefs(),
  )

  useEffect(() => {
    const next = resultShortcutPrefsFromApi(
      user?.preferences?.character_key_shortcuts,
      readResultShortcutPrefs(),
    )
    setPrefs(next)
    writeResultShortcutPrefs(next)
  }, [user?.id, user?.preferences?.character_key_shortcuts])

  const setEnabled = useCallback(
    async (enabled: boolean) => {
      const next: ResultShortcutPrefs = { ...prefs, enabled }
      setPrefs(next)
      writeResultShortcutPrefs(next)
      if (user) {
        try {
          await api.updateMe({
            preferences: { character_key_shortcuts: enabled },
          })
          await refreshStatus()
        } catch {
          /* keep local preference if PATCH fails */
        }
      }
    },
    [prefs, user, refreshStatus],
  )

  return { prefs, setEnabled }
}
