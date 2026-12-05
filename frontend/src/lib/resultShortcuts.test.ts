/** @vitest-environment jsdom */
import { afterEach, describe, expect, it } from 'vitest'
import {
  RESULT_SHORTCUTS_ENABLED_KEY,
  areResultShortcutsEnabled,
  resultStatusForShortcutKey,
  shouldHandleResultShortcut,
} from './resultShortcuts'

afterEach(() => {
  localStorage.removeItem(RESULT_SHORTCUTS_ENABLED_KEY)
})

describe('resultStatusForShortcutKey', () => {
  it('maps p/f/b/s case-insensitively', () => {
    expect(resultStatusForShortcutKey('p')).toBe('Passed')
    expect(resultStatusForShortcutKey('F')).toBe('Failed')
    expect(resultStatusForShortcutKey('b')).toBe('Blocked')
    expect(resultStatusForShortcutKey('S')).toBe('Skipped')
    expect(resultStatusForShortcutKey('x')).toBeNull()
    expect(resultStatusForShortcutKey('Enter')).toBeNull()
  })
})

describe('areResultShortcutsEnabled', () => {
  it('defaults to enabled', () => {
    expect(areResultShortcutsEnabled()).toBe(true)
  })

  it('honors localStorage disable', () => {
    localStorage.setItem(RESULT_SHORTCUTS_ENABLED_KEY, '0')
    expect(areResultShortcutsEnabled()).toBe(false)
    localStorage.setItem(RESULT_SHORTCUTS_ENABLED_KEY, 'false')
    expect(areResultShortcutsEnabled()).toBe(false)
  })
})

describe('shouldHandleResultShortcut', () => {
  function base(
    overrides: Partial<
      Parameters<typeof shouldHandleResultShortcut>[0]
    > = {},
  ) {
    return {
      key: 'p',
      metaKey: false,
      ctrlKey: false,
      altKey: false,
      shiftKey: false,
      repeat: false,
      target: document.createElement('div'),
      ...overrides,
    }
  }

  it('returns status outside editable fields', () => {
    expect(shouldHandleResultShortcut(base(), { enabled: true })).toBe(
      'Passed',
    )
  })

  it('ignores inputs and textareas', () => {
    const input = document.createElement('input')
    const textarea = document.createElement('textarea')
    expect(
      shouldHandleResultShortcut(base({ target: input }), { enabled: true }),
    ).toBeNull()
    expect(
      shouldHandleResultShortcut(base({ target: textarea }), {
        enabled: true,
      }),
    ).toBeNull()
  })

  it('ignores when disabled, saving, modifiers, or repeat', () => {
    expect(shouldHandleResultShortcut(base(), { enabled: false })).toBeNull()
    expect(shouldHandleResultShortcut(base(), { saving: true })).toBeNull()
    expect(
      shouldHandleResultShortcut(base({ ctrlKey: true }), { enabled: true }),
    ).toBeNull()
    expect(
      shouldHandleResultShortcut(base({ repeat: true }), { enabled: true }),
    ).toBeNull()
  })
})
