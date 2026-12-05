/** Parse GitHub-style `#L42` / `L42` line anchors. */
export function parseLineHash(hash: string): number | null {
  const m = hash.trim().match(/^#?L(\d+)$/i)
  if (!m) return null
  const n = Number(m[1])
  return Number.isFinite(n) && n >= 1 ? n : null
}

export function formatLineHash(line: number): string {
  return `#L${line}`
}

/** Split log/trace text into display lines (keeps empty lines). */
export function splitLogLines(text: string): string[] {
  if (!text) return []
  return text.replace(/\r\n/g, '\n').replace(/\r/g, '\n').split('\n')
}

export function buildLogLineUrl(opts: {
  href?: string
  line: number
  expandCaseId?: string | null
  /** Distinguishes message vs trace blocks on the same page (`?log=`). */
  logId?: string | null
}): string {
  const base =
    opts.href ??
    (typeof window !== 'undefined'
      ? window.location.href
      : 'http://localhost/')
  const u = new URL(base)
  if (opts.expandCaseId) u.searchParams.set('expand', opts.expandCaseId)
  if (opts.logId) u.searchParams.set('log', opts.logId)
  else u.searchParams.delete('log')
  u.hash = `L${opts.line}`
  return u.toString()
}
