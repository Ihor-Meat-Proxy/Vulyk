/** @vitest-environment jsdom */
import { afterEach, describe, expect, it } from 'vitest'
import {
  DEFAULT_RESULT_SHORTCUT_PREFS,
  RESULT_SHORTCUTS_STORAGE_KEY,
  normalizeResultShortcutPrefs,
  readResultShortcutPrefs,
  resultStatusForKey,
  resultShortcutPrefsFromApi,
  shouldHandleResultShortcut,
  writeResultShortcutPrefs,
} from './resultShortcuts'

afterEach(() => {
  localStorage.removeItem(RESULT_SHORTCUTS_STORAGE_KEY)
})

describe('resultShortcuts', () => {
  it('defaults to shortcuts enabled with P/F/B/S', () => {
    const prefs = readResultShortcutPrefs()
    expect(prefs.enabled).toBe(true)
    expect(resultStatusForKey('p', prefs)).toBe('Passed')
    expect(resultStatusForKey('F', prefs)).toBe('Failed')
    expect(resultStatusForKey('b', prefs)).toBe('Blocked')
    expect(resultStatusForKey('s', prefs)).toBe('Skipped')
  })

  it('persists enabled=false in localStorage', () => {
    writeResultShortcutPrefs({
      ...DEFAULT_RESULT_SHORTCUT_PREFS,
      enabled: false,
    })
    expect(readResultShortcutPrefs().enabled).toBe(false)
    expect(resultStatusForKey('p')).toBeNull()
  })

  it('merges API flag over local enabled', () => {
    writeResultShortcutPrefs({
      ...DEFAULT_RESULT_SHORTCUT_PREFS,
      enabled: true,
    })
    expect(resultShortcutPrefsFromApi(false).enabled).toBe(false)
    expect(resultShortcutPrefsFromApi(true).enabled).toBe(true)
  })

  it('honours remapped keys', () => {
    const prefs = normalizeResultShortcutPrefs({
      enabled: true,
      map: { q: 'Passed', f: 'Failed', b: 'Blocked', s: 'Skipped' },
    })
    expect(resultStatusForKey('q', prefs)).toBe('Passed')
    expect(resultStatusForKey('p', prefs)).toBeNull()
  })

  it('shouldHandleResultShortcut ignores typing and modifiers', () => {
    const prefs = DEFAULT_RESULT_SHORTCUT_PREFS
    const input = document.createElement('input')
    expect(
      shouldHandleResultShortcut(
        {
          key: 'p',
          metaKey: false,
          ctrlKey: false,
          altKey: false,
          shiftKey: false,
          repeat: false,
          target: input,
        },
        prefs,
      ),
    ).toBeNull()
    expect(
      shouldHandleResultShortcut(
        {
          key: 'p',
          metaKey: false,
          ctrlKey: true,
          altKey: false,
          shiftKey: false,
          repeat: false,
          target: document.body,
        },
        prefs,
      ),
    ).toBeNull()
    expect(
      shouldHandleResultShortcut(
        {
          key: 'p',
          metaKey: false,
          ctrlKey: false,
          altKey: false,
          shiftKey: false,
          repeat: false,
          target: document.body,
        },
        prefs,
      ),
    ).toBe('Passed')
  })

  it('shouldHandleResultShortcut is null when disabled', () => {
    expect(
      shouldHandleResultShortcut(
        {
          key: 'p',
          metaKey: false,
          ctrlKey: false,
          altKey: false,
          shiftKey: false,
          repeat: false,
          target: document.body,
        },
        { ...DEFAULT_RESULT_SHORTCUT_PREFS, enabled: false },
      ),
    ).toBeNull()
  })
})
