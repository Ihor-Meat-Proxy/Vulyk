/** @vitest-environment jsdom */
import { describe, expect, it } from 'vitest'
import { shouldOpenCommandPalette } from './commandPalette'

describe('shouldOpenCommandPalette', () => {
  it('matches Cmd+K on Apple and Ctrl+K elsewhere', () => {
    expect(
      shouldOpenCommandPalette(
        {
          key: 'k',
          metaKey: true,
          ctrlKey: false,
          altKey: false,
          shiftKey: false,
          repeat: false,
        },
        true,
      ),
    ).toBe(true)
    expect(
      shouldOpenCommandPalette(
        {
          key: 'k',
          metaKey: false,
          ctrlKey: true,
          altKey: false,
          shiftKey: false,
          repeat: false,
        },
        false,
      ),
    ).toBe(true)
  })

  it('rejects the wrong modifier and Shift+K', () => {
    expect(
      shouldOpenCommandPalette(
        {
          key: 'k',
          metaKey: false,
          ctrlKey: true,
          altKey: false,
          shiftKey: false,
          repeat: false,
        },
        true,
      ),
    ).toBe(false)
    expect(
      shouldOpenCommandPalette(
        {
          key: 'k',
          metaKey: false,
          ctrlKey: true,
          altKey: false,
          shiftKey: true,
          repeat: false,
        },
        false,
      ),
    ).toBe(false)
  })
})
