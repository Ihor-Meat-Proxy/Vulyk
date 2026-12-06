import { describe, expect, it } from 'vitest'
import { formatDocumentTitle, pageLabelForPath } from './documentTitle'

describe('formatDocumentTitle', () => {
  it('joins parts and always ends with Vulyk', () => {
    expect(formatDocumentTitle('Cases', 'Acme')).toBe('Cases · Acme · Vulyk')
  })

  it('includes entity key first when present', () => {
    expect(formatDocumentTitle('VQA-001', 'Cases', 'Acme')).toBe(
      'VQA-001 · Cases · Acme · Vulyk',
    )
  })

  it('skips empty parts and does not duplicate brand', () => {
    expect(formatDocumentTitle('Sign in', null, 'Vulyk')).toBe('Sign in · Vulyk')
    expect(formatDocumentTitle()).toBe('Vulyk')
  })
})

describe('pageLabelForPath', () => {
  const t = (key: string) => key

  it('maps primary routes to nav keys', () => {
    expect(pageLabelForPath('/reports', t)).toBe('nav.reports')
    expect(pageLabelForPath('/runs', t)).toBe('nav.runs')
    expect(pageLabelForPath('/', t)).toBe('nav.cases')
  })

  it('returns null for unknown paths', () => {
    expect(pageLabelForPath('/not-a-real-route', t)).toBeNull()
  })
})
