import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import {
  SAVE_AS_SHARED_DISMISS_KEY,
  isSaveAsSharedPrefDismissed,
  setSaveAsSharedPrefDismissed,
  sharedStepNameFromAction,
  shouldShowSaveAsSharedPrompt,
} from './saveAsSharedPreference'

function stubLocalStorage() {
  const store = new Map<string, string>()
  const g = globalThis as typeof globalThis & { localStorage: Storage }
  g.localStorage = {
    getItem: (k: string) => store.get(k) ?? null,
    setItem: (k: string, v: string) => {
      store.set(k, v)
    },
    removeItem: (k: string) => {
      store.delete(k)
    },
    clear: () => store.clear(),
    key: () => null,
    length: 0,
  }
}

describe('saveAsSharedPreference', () => {
  beforeEach(() => {
    stubLocalStorage()
  })

  afterEach(() => {
    localStorage.removeItem(SAVE_AS_SHARED_DISMISS_KEY)
  })

  it('reads and writes the dismiss preference', () => {
    expect(isSaveAsSharedPrefDismissed()).toBe(false)
    setSaveAsSharedPrefDismissed()
    expect(isSaveAsSharedPrefDismissed()).toBe(true)
  })

  it('shows only for eligible editable steps with action text', () => {
    const base = {
      editing: true,
      eligible: true,
      linked: false,
      isCall: false,
      prefDismissed: false,
      stepDismissed: false,
      action: 'Click login',
    }
    expect(shouldShowSaveAsSharedPrompt(base)).toBe(true)
    expect(shouldShowSaveAsSharedPrompt({ ...base, action: '  ' })).toBe(false)
    expect(shouldShowSaveAsSharedPrompt({ ...base, linked: true })).toBe(false)
    expect(shouldShowSaveAsSharedPrompt({ ...base, isCall: true })).toBe(false)
    expect(shouldShowSaveAsSharedPrompt({ ...base, eligible: false })).toBe(
      false,
    )
    expect(
      shouldShowSaveAsSharedPrompt({ ...base, prefDismissed: true }),
    ).toBe(false)
    expect(
      shouldShowSaveAsSharedPrompt({ ...base, stepDismissed: true }),
    ).toBe(false)
    expect(shouldShowSaveAsSharedPrompt({ ...base, editing: false })).toBe(
      false,
    )
  })

  it('derives names and suffixes on conflict attempts', () => {
    expect(sharedStepNameFromAction('  Open login\nmore  ')).toBe('Open login')
    expect(sharedStepNameFromAction('Open login', 2)).toBe('Open login (2)')
    expect(sharedStepNameFromAction('   ', 1)).toBe('Shared step')
  })
})
