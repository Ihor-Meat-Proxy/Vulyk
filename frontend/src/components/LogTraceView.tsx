import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { useI18n } from '../i18n'
import { writeClipboard } from '../lib/clipboard'
import {
  buildLogLineUrl,
  formatLineHash,
  parseLineHash,
  splitLogLines,
} from '../lib/logTraceAnchors'
import { TestIds, listItemProps, testIdProps } from '../testing'
import { useToast } from './ToastProvider'

const DEFAULT_PREVIEW_LINES = 8

type Props = {
  text: string
  /** When set, copied / deep-link URLs keep `?expand=` so reload reopens the case. */
  expandCaseId?: string
  /** Distinguishes message vs trace on one page (`?log=`). */
  logId?: string
  previewLines?: number
  className?: string
}

function readTargetLine(): number | null {
  if (typeof window === 'undefined') return null
  return parseLineHash(window.location.hash)
}

function readLogParam(): string | null {
  if (typeof window === 'undefined') return null
  return new URLSearchParams(window.location.search).get('log')
}

export function LogTraceView({
  text,
  expandCaseId,
  logId,
  previewLines = DEFAULT_PREVIEW_LINES,
  className = '',
}: Props) {
  const { t } = useI18n()
  const { toast } = useToast()
  const lines = useMemo(() => splitLogLines(text), [text])
  const needsTruncate = lines.length > previewLines
  // Survive setSearchParams / project sync wiping location.hash before mount effects.
  const stickyTarget = useRef<number | null>(readTargetLine())

  const resolveTarget = useCallback((): number | null => {
    const live = readTargetLine()
    if (live != null) {
      stickyTarget.current = live
      return live
    }
    return stickyTarget.current
  }, [])

  const ownsHash = useCallback(() => {
    const target = resolveTarget()
    if (target == null || target > lines.length) return false
    const logParam = readLogParam()
    if (logParam != null) return logId != null && logParam === logId
    // Unscoped `#L` — only blocks without a logId claim it (execution page).
    return logId == null
  }, [lines.length, logId, resolveTarget])

  const [full, setFull] = useState(() => ownsHash())
  const [highlight, setHighlight] = useState<number | null>(() => {
    if (!ownsHash()) return null
    return resolveTarget()
  })

  const scrollToLine = useCallback((line: number) => {
    const el = document.getElementById(`L${line}`)
    el?.scrollIntoView({ behavior: 'smooth', block: 'center' })
  }, [])

  const applyHashTarget = useCallback(() => {
    if (!ownsHash()) {
      setHighlight(null)
      return
    }
    const target = resolveTarget()
    if (target == null) return
    // Restore hash if a search-param sync stripped it.
    if (readTargetLine() == null) {
      const url = new URL(window.location.href)
      url.hash = `L${target}`
      window.history.replaceState(null, '', url.toString())
    }
    setFull(true)
    setHighlight(target)
    requestAnimationFrame(() => scrollToLine(target))
  }, [ownsHash, resolveTarget, scrollToLine])

  useEffect(() => {
    applyHashTarget()
    const onHash = () => applyHashTarget()
    window.addEventListener('hashchange', onHash)
    return () => window.removeEventListener('hashchange', onHash)
  }, [applyHashTarget, lines.length])

  const openFull = useCallback(() => {
    setFull(true)
    // Truncated preview → full must keep an existing #L target.
    if (!ownsHash()) return
    const target = resolveTarget()
    if (target != null && target <= lines.length) {
      setHighlight(target)
      requestAnimationFrame(() => scrollToLine(target))
    }
  }, [lines.length, ownsHash, resolveTarget, scrollToLine])

  const copyLineLink = useCallback(
    async (line: number) => {
      const url = buildLogLineUrl({ line, expandCaseId, logId })
      try {
        await writeClipboard(url)
        const next = new URL(url)
        const qs = next.searchParams.toString()
        const path = `${next.pathname}${qs ? `?${qs}` : ''}${formatLineHash(line)}`
        window.history.replaceState(null, '', path)
        stickyTarget.current = line
        setFull(true)
        setHighlight(line)
        toast(t('logTrace.copiedLine', { line: String(line) }))
        requestAnimationFrame(() => scrollToLine(line))
      } catch {
        toast(t('cases.copyFailed'))
      }
    },
    [expandCaseId, logId, scrollToLine, t, toast],
  )

  if (!lines.length) return null

  const claimAnchors = full || !needsTruncate
  // Bare #L{n} ids only while this block owns the deep link (unique in document).
  // shortcut: multi-owner races after replaceState without popstate; click/hashchange re-sync.
  const exposeLineIds = claimAnchors && ownsHash()
  const visible = claimAnchors ? lines : lines.slice(0, previewLines)

  return (
    <div
      className={`log-trace-view${full ? ' is-full' : ' is-preview'}${className ? ` ${className}` : ''}`}
      data-log-id={logId || undefined}
      {...testIdProps(TestIds.logTraceView)}
    >
      <ol className="log-trace-lines" start={1}>
        {visible.map((line, idx) => {
          const n = idx + 1
          const isTarget = highlight === n && (exposeLineIds || ownsHash())
          return (
            <li
              key={n}
              id={exposeLineIds ? `L${n}` : undefined}
              className={`log-trace-line${isTarget ? ' is-target' : ''}`}
              {...listItemProps(TestIds.logTraceLine, {
                entityId: `${logId || 'log'}-L${n}`,
                entityKey: String(n),
                index: idx,
              })}
            >
              {claimAnchors && (
                <button
                  type="button"
                  className="log-trace-gutter linkish"
                  title={t('logTrace.copyLineLink', { line: String(n) })}
                  aria-label={t('logTrace.copyLineLink', { line: String(n) })}
                  onClick={() => void copyLineLink(n)}
                  {...testIdProps(TestIds.logTraceLineAnchor)}
                >
                  {n}
                </button>
              )}
              <span className="log-trace-text">{line.length ? line : ' '}</span>
            </li>
          )
        })}
      </ol>
      {needsTruncate && !full && (
        <div className="log-trace-actions">
          <button
            type="button"
            className="linkish"
            onClick={openFull}
            {...testIdProps(TestIds.logTraceOpenFull)}
          >
            {ownsHash() && highlight != null
              ? t('logTrace.openFullAtLine', { line: String(highlight) })
              : t('logTrace.openFull')}
          </button>
        </div>
      )}
      {needsTruncate && full && (
        <div className="log-trace-actions">
          <button
            type="button"
            className="linkish"
            onClick={() => setFull(false)}
            {...testIdProps(TestIds.logTraceCollapse)}
          >
            {t('logTrace.collapse')}
          </button>
        </div>
      )}
    </div>
  )
}
