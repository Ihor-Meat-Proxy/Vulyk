import { describe, expect, it } from 'vitest'
import { formatDocumentTitle } from './documentTitle'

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
    expect(formatDocumentTitle('Sign in', null, 'Vulyk')).toBe(
      'Sign in · Vulyk',
    )
    expect(formatDocumentTitle()).toBe('Vulyk')
  })
})
