import { TestIds, testIdProps } from '../testing'

type Variant = 'chat' | 'table' | 'list'

type Props = {
  variant: Variant
  label: string
  testId?: string
  rows?: number
}

/** Geometry-matched busy placeholder for AI Chat / Review / Generate. */
export function AiBusySkeleton({
  variant,
  label,
  testId,
  rows = variant === 'chat' ? 1 : 3,
}: Props) {
  const ids = testIdProps(testId ?? defaultTestId(variant))

  if (variant === 'chat') {
    return (
      <div
        className="chat-bubble assistant ai-busy-skeleton"
        role="status"
        {...ids}
      >
        <span className="sr-only">{label}</span>
        <div className="ai-skeleton-line" style={{ width: '28%' }} />
        <div className="ai-skeleton-line" style={{ width: '92%' }} />
        <div className="ai-skeleton-line" style={{ width: '74%' }} />
      </div>
    )
  }

  if (variant === 'table') {
    return (
      <div className="ai-busy-skeleton ai-busy-skeleton-table" role="status" {...ids}>
        <span className="sr-only">{label}</span>
        {Array.from({ length: rows }, (_, i) => (
          <div key={i} className="ai-skeleton-row">
            <div className="ai-skeleton-line" style={{ width: '1.25rem' }} />
            <div className="ai-skeleton-line" style={{ width: '4.5rem' }} />
            <div className="ai-skeleton-line" style={{ width: '42%' }} />
            <div className="ai-skeleton-line" style={{ width: '18%' }} />
            <div className="ai-skeleton-line" style={{ width: '14%' }} />
            <div className="ai-skeleton-line" style={{ width: '6rem' }} />
          </div>
        ))}
      </div>
    )
  }

  return (
    <div
      className="ai-busy-skeleton ai-busy-skeleton-list"
      role="status"
      aria-label={label}
      {...ids}
    >
      <span className="sr-only">{label}</span>
      <ul className="plain-list">
        {Array.from({ length: rows }, (_, i) => (
          <li key={i} className="ai-skeleton-row">
            <div className="ai-skeleton-line" style={{ width: '5rem' }} />
            <div className="ai-skeleton-line" style={{ width: '55%' }} />
          </li>
        ))}
      </ul>
    </div>
  )
}

function defaultTestId(variant: Variant): string {
  switch (variant) {
    case 'chat':
      return TestIds.chatLoading
    case 'table':
      return TestIds.reviewQueueLoading
    case 'list':
      return TestIds.generateLoading
  }
}
