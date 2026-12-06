import { describe, expect, it } from 'vitest'
import {
  DEFAULT_RESULT_SHORTCUT_KEYS,
  loadResultShortcutPrefs,
  matchResultNavShortcut,
  matchResultShortcut,
  resolveResultShortcutKeys,
  resultShortcutKeyToStatus,
  saveResultShortcutPrefs,
  type ResultShortcutPrefs,
} from './resultShortcuts'

function memoryStorage(initial: Record<string, string> = {}) {
  const data = { ...initial }
  return {
    getItem: (k: string) => (k in data ? data[k] : null),
    setItem: (k: string, v: string) => {
      data[k] = v
    },
    data,
  }
}

describe('resolveResultShortcutKeys', () => {
  it('returns defaults', () => {
    expect(resolveResultShortcutKeys()).toEqual(DEFAULT_RESULT_SHORTCUT_KEYS)
  })

  it('applies remaps and ignores invalid chars', () => {
    const prefs: ResultShortcutPrefs = {
      enabled: true,
      keys: { Passed: 'Q', Failed: 'xx', Blocked: '1' },
    }
    expect(resolveResultShortcutKeys(prefs)).toEqual({
      Passed: 'q',
      Failed: 'f',
      Blocked: '1',
      Skipped: 's',
    })
  })
})

describe('matchResultShortcut', () => {
  it('maps P/F/B/S when enabled', () => {
    const prefs: ResultShortcutPrefs = { enabled: true }
    expect(
      matchResultShortcut(
        {
          key: 'p',
          metaKey: false,
          ctrlKey: false,
          altKey: false,
          repeat: false,
        },
        prefs,
      ),
    ).toBe('Passed')
    expect(
      matchResultShortcut(
        {
          key: 'F',
          metaKey: false,
          ctrlKey: false,
          altKey: false,
          repeat: false,
        },
        prefs,
      ),
    ).toBe('Failed')
    expect(
      matchResultShortcut(
        {
          key: 'b',
          metaKey: false,
          ctrlKey: false,
          altKey: false,
          repeat: false,
        },
        prefs,
      ),
    ).toBe('Blocked')
    expect(
      matchResultShortcut(
        {
          key: 's',
          metaKey: false,
          ctrlKey: false,
          altKey: false,
          repeat: false,
        },
        prefs,
      ),
    ).toBe('Skipped')
  })

  it('returns null when disabled or with modifiers', () => {
    const off: ResultShortcutPrefs = { enabled: false }
    expect(
      matchResultShortcut(
        {
          key: 'p',
          metaKey: false,
          ctrlKey: false,
          altKey: false,
          repeat: false,
        },
        off,
      ),
    ).toBeNull()
    const on: ResultShortcutPrefs = { enabled: true }
    expect(
      matchResultShortcut(
        {
          key: 'p',
          metaKey: true,
          ctrlKey: false,
          altKey: false,
          repeat: false,
        },
        on,
      ),
    ).toBeNull()
    expect(
      matchResultShortcut(
        {
          key: 'p',
          metaKey: false,
          ctrlKey: true,
          altKey: false,
          repeat: false,
        },
        on,
      ),
    ).toBeNull()
  })

  it('honours remapped keys', () => {
    const prefs: ResultShortcutPrefs = {
      enabled: true,
      keys: { Passed: 'q' },
    }
    expect(
      matchResultShortcut(
        {
          key: 'q',
          metaKey: false,
          ctrlKey: false,
          altKey: false,
          repeat: false,
        },
        prefs,
      ),
    ).toBe('Passed')
    expect(
      matchResultShortcut(
        {
          key: 'p',
          metaKey: false,
          ctrlKey: false,
          altKey: false,
          repeat: false,
        },
        prefs,
      ),
    ).toBeNull()
  })
})

describe('matchResultNavShortcut', () => {
  it('maps j/k and arrows', () => {
    const base = {
      metaKey: false,
      ctrlKey: false,
      altKey: false,
      repeat: false,
    }
    expect(matchResultNavShortcut({ ...base, key: 'j' })).toBe('next')
    expect(matchResultNavShortcut({ ...base, key: 'ArrowDown' })).toBe('next')
    expect(matchResultNavShortcut({ ...base, key: 'k' })).toBe('prev')
    expect(matchResultNavShortcut({ ...base, key: 'ArrowUp' })).toBe('prev')
    expect(matchResultNavShortcut({ ...base, key: 'p' })).toBeNull()
  })
})

describe('load/save ResultShortcutPrefs', () => {
  it('round-trips and defaults enabled', () => {
    const storage = memoryStorage()
    saveResultShortcutPrefs({ enabled: false, keys: { Passed: 'q' } }, storage)
    expect(loadResultShortcutPrefs(storage)).toEqual({
      enabled: false,
      keys: { Passed: 'q' },
    })
    expect(loadResultShortcutPrefs(memoryStorage())).toEqual({ enabled: true })
  })
})

describe('resultShortcutKeyToStatus', () => {
  it('inverts the map', () => {
    expect(resultShortcutKeyToStatus()).toEqual({
      p: 'Passed',
      f: 'Failed',
      b: 'Blocked',
      s: 'Skipped',
    })
  })
})
