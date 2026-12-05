/** @vitest-environment jsdom */
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { TestIds } from '../testing'
import { RouteFallback } from './RouteFallback'

vi.mock('../i18n', () => ({
  useI18n: () => ({
    t: (key: string) => (key === 'common.loading' ? 'Loading…' : key),
  }),
}))

describe('RouteFallback', () => {
  let container: HTMLDivElement
  let root: Root

  beforeEach(() => {
    container = document.createElement('div')
    document.body.appendChild(container)
    root = createRoot(container)
  })

  afterEach(() => {
    act(() => {
      root.unmount()
    })
    container.remove()
  })

  it('exposes a focusable polite status for keyboard users', () => {
    act(() => {
      root.render(<RouteFallback />)
    })

    const el = container.querySelector(
      `[data-testid="${TestIds.routeFallback}"]`,
    ) as HTMLElement | null
    expect(el).toBeTruthy()
    expect(el?.getAttribute('role')).toBe('status')
    expect(el?.getAttribute('aria-live')).toBe('polite')
    expect(el?.tabIndex).toBe(0)
    expect(el?.textContent).toMatch(/Loading/i)
  })
})
