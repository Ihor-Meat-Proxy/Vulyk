/** @vitest-environment jsdom */
import { describe, expect, it } from 'vitest'
import { shouldOpenShortcutCheatSheet } from './shortcutCheatSheet'

describe('shouldOpenShortcutCheatSheet', () => {
  it('opens on ? outside fields', () => {
    const div = document.createElement('div')
    expect(
      shouldOpenShortcutCheatSheet({
        key: '?',
        metaKey: false,
        ctrlKey: false,
        altKey: false,
        repeat: false,
        target: div,
      }),
    ).toBe(true)
  })

  it('ignores ? inside inputs', () => {
    const input = document.createElement('input')
    expect(
      shouldOpenShortcutCheatSheet({
        key: '?',
        metaKey: false,
        ctrlKey: false,
        altKey: false,
        repeat: false,
        target: input,
      }),
    ).toBe(false)
  })

  it('ignores modifiers and repeats', () => {
    const div = document.createElement('div')
    expect(
      shouldOpenShortcutCheatSheet({
        key: '?',
        metaKey: true,
        ctrlKey: false,
        altKey: false,
        repeat: false,
        target: div,
      }),
    ).toBe(false)
    expect(
      shouldOpenShortcutCheatSheet({
        key: '?',
        metaKey: false,
        ctrlKey: false,
        altKey: false,
        repeat: true,
        target: div,
      }),
    ).toBe(false)
  })
})
