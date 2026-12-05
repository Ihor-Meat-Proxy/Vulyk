/** @vitest-environment jsdom */
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { VirtualList } from './VirtualList'

describe('VirtualList', () => {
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

  it('renders sticky header and only a window of rows', () => {
    const items = Array.from({ length: 100 }, (_, i) => `row-${i}`)
    act(() => {
      root.render(
        <VirtualList
          items={items}
          rowHeight={40}
          height={200}
          overscan={2}
          scrollTestId="virt-scroll"
          header={<div id="virt-head">Columns</div>}
          renderRow={(item) => <div className="virt-row">{item}</div>}
        />,
      )
    })

    expect(container.querySelector('#virt-head')).toBeTruthy()
    expect(container.querySelector('[data-testid="virt-scroll"]')).toBeTruthy()
    const rows = container.querySelectorAll('.virt-row')
    // 200/40 = 5 visible + overscan*2 ≈ well under 100
    expect(rows.length).toBeLessThan(30)
    expect(rows.length).toBeGreaterThan(0)
    expect(rows[0]?.textContent).toBe('row-0')
  })

  it('exposes aria-rowcount and focuses unmounted rows via keyboard', () => {
    const items = Array.from({ length: 100 }, (_, i) => `row-${i}`)
    act(() => {
      root.render(
        <VirtualList
          items={items}
          rowHeight={40}
          height={200}
          overscan={2}
          scrollTestId="virt-scroll-aria"
          aria-label="Cases"
          statusTestId="virt-row-status"
          rowStatusText={(index, total) => `Row ${index + 1} of ${total}`}
          renderRow={(item) => <div className="virt-row">{item}</div>}
        />,
      )
    })

    const scroll = container.querySelector(
      '[data-testid="virt-scroll-aria"]',
    ) as HTMLDivElement
    const grid = scroll.querySelector('[role="grid"]') as HTMLDivElement
    expect(grid).toBeTruthy()
    expect(grid.getAttribute('aria-rowcount')).toBe('100')
    // Live region must not be a child of role=grid (aria-required-children).
    expect(grid.querySelector('[aria-live]')).toBeNull()

    Object.defineProperty(scroll, 'clientHeight', {
      configurable: true,
      value: 200,
    })

    act(() => {
      grid.focus()
      grid.dispatchEvent(
        new KeyboardEvent('keydown', { key: 'End', bubbles: true }),
      )
    })

    const status = container.querySelector('[data-testid="virt-row-status"]')
    expect(status?.textContent).toBe('Row 100 of 100')

    const focused = container.querySelector('[data-focused="true"]')
    expect(focused?.getAttribute('aria-rowindex')).toBe('100')
    expect(focused?.querySelector('.virt-row')?.textContent).toBe('row-99')
  })
})
