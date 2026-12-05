import { describe, expect, it } from 'vitest'
import {
  buildLogLineUrl,
  formatLineHash,
  parseLineHash,
  splitLogLines,
} from './logTraceAnchors'

describe('logTraceAnchors', () => {
  it('parses #L and bare L hashes', () => {
    expect(parseLineHash('#L42')).toBe(42)
    expect(parseLineHash('L7')).toBe(7)
    expect(parseLineHash('#l3')).toBe(3)
    expect(parseLineHash('#L0')).toBeNull()
    expect(parseLineHash('#foo')).toBeNull()
  })

  it('formats stable line hashes', () => {
    expect(formatLineHash(12)).toBe('#L12')
  })

  it('splits CRLF and keeps empty lines', () => {
    expect(splitLogLines('a\r\nb\nc\n')).toEqual(['a', 'b', 'c', ''])
    expect(splitLogLines('')).toEqual([])
  })

  it('builds deep links with expand case id and log scope', () => {
    const url = buildLogLineUrl({
      href: 'http://app.example/reports/runs/r1?status=failed',
      line: 9,
      expandCaseId: 'case-uuid',
      logId: 'attempt-msg',
    })
    const u = new URL(url)
    expect(u.searchParams.get('expand')).toBe('case-uuid')
    expect(u.searchParams.get('log')).toBe('attempt-msg')
    expect(u.hash).toBe('#L9')
    expect(u.searchParams.get('status')).toBe('failed')
  })
})

