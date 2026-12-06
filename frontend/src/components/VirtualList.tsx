import {
  useEffect,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
  type KeyboardEvent,
  type ReactNode,
} from 'react'

type Props<T> = {
  items: T[]
  rowHeight: number
  height: number
  overscan?: number
  renderRow: (item: T, index: number) => ReactNode
  className?: string
  /** Sticky column header rendered above the windowed rows. */
  header?: ReactNode
  /** Optional test id for the scrollport (sticky header stays inside). */
  scrollTestId?: string
  /** Accessible name for the virtualized grid. */
  'aria-label'?: string
  /** Status text for the focused row (e.g. “Row 12 of 414”). */
  rowStatusText?: (focusedIndex: number, total: number) => string
  /** Test id for the polite live-region status. */
  statusTestId?: string
}

/** Lightweight windowing for large case lists (no extra dependency). */
export function VirtualList<T>({
  items,
  rowHeight,
  height,
  overscan = 8,
  renderRow,
  className,
  header,
  scrollTestId,
  'aria-label': ariaLabel,
  rowStatusText,
  statusTestId,
}: Props<T>) {
  const ref = useRef<HTMLDivElement>(null)
  const rowRefs = useRef(new Map<number, HTMLDivElement>())
  const [scrollTop, setScrollTop] = useState(0)
  const [focusedIndex, setFocusedIndex] = useState<number | null>(null)

  useEffect(() => {
    const el = ref.current
    if (!el) return
    const onScroll = () => setScrollTop(el.scrollTop)
    el.addEventListener('scroll', onScroll, { passive: true })
    return () => el.removeEventListener('scroll', onScroll)
  }, [])

  const { start, end, offsetY } = useMemo(() => {
    const startIdx = Math.max(0, Math.floor(scrollTop / rowHeight) - overscan)
    const visible = Math.ceil(height / rowHeight) + overscan * 2
    const endIdx = Math.min(items.length, startIdx + visible)
    return {
      start: startIdx,
      end: endIdx,
      offsetY: startIdx * rowHeight,
    }
  }, [scrollTop, rowHeight, height, overscan, items.length])

  // Keep the active row inside the scrollport so arrowing can reach unmounted rows.
  useEffect(() => {
    if (focusedIndex == null) return
    const el = ref.current
    if (!el) return
    const top = focusedIndex * rowHeight
    const bottom = top + rowHeight
    let next = el.scrollTop
    if (top < next) next = top
    else if (bottom > next + height) next = bottom - height
    if (next !== el.scrollTop) {
      el.scrollTop = next
      // jsdom (and some browsers) may not emit scroll for programmatic moves.
      setScrollTop(next)
    }
  }, [focusedIndex, rowHeight, height])

  useEffect(() => {
    if (focusedIndex == null) return
    rowRefs.current.get(focusedIndex)?.focus()
  }, [focusedIndex, start, end])

  const slice = items.slice(start, end)

  // Keep row clicks hittable under the sticky header (Playwright scrollIntoView
  // would otherwise park the target under the header and miss the download).
  const rowStyle: CSSProperties = {
    height: rowHeight,
    scrollMarginTop: header ? '3rem' : undefined,
  }

  const moveFocus = (next: number) => {
    if (items.length === 0) return
    setFocusedIndex(Math.max(0, Math.min(items.length - 1, next)))
  }

  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    if (items.length === 0) return
    const current = focusedIndex ?? 0
    switch (e.key) {
      case 'ArrowDown':
        e.preventDefault()
        moveFocus(focusedIndex == null ? 0 : current + 1)
        break
      case 'ArrowUp':
        e.preventDefault()
        moveFocus(focusedIndex == null ? 0 : current - 1)
        break
      case 'Home':
        e.preventDefault()
        moveFocus(0)
        break
      case 'End':
        e.preventDefault()
        moveFocus(items.length - 1)
        break
      default:
        break
    }
  }

  const status =
    focusedIndex != null && rowStatusText
      ? rowStatusText(focusedIndex, items.length)
      : ''

  // Live region + sticky header stay outside role=grid so axe
  // aria-required-children stays happy (only row/rowgroup children).
  return (
    <div
      ref={ref}
      className={className}
      data-testid={scrollTestId}
      style={{ height, overflow: 'auto', position: 'relative' }}
    >
      {rowStatusText ? (
        <div className="sr-only" aria-live="polite" data-testid={statusTestId}>
          {status}
        </div>
      ) : null}
      {header ? (
        <div className="virtual-list-sticky-header">{header}</div>
      ) : null}
      <div
        role="grid"
        aria-rowcount={items.length}
        aria-label={ariaLabel}
        tabIndex={0}
        onKeyDown={onKeyDown}
      >
        <div style={{ height: items.length * rowHeight, position: 'relative' }}>
          <div style={{ transform: `translateY(${offsetY}px)` }}>
            {slice.map((item, i) => {
              const index = start + i
              // aria-rowindex is 1-based.
              const rowIndex = index + 1
              return (
                <div
                  key={index}
                  role="row"
                  aria-rowindex={rowIndex}
                  tabIndex={-1}
                  ref={(node) => {
                    if (node) rowRefs.current.set(index, node)
                    else rowRefs.current.delete(index)
                  }}
                  style={rowStyle}
                  data-focused={focusedIndex === index ? 'true' : undefined}
                >
                  <div role="gridcell" style={{ height: '100%' }}>
                    {renderRow(item, index)}
                  </div>
                </div>
              )
            })}
          </div>
        </div>
      </div>
    </div>
  )
}
