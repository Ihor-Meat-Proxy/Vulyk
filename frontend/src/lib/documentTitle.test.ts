import { describe, expect, it } from 'vitest'
import {
  DOCUMENT_TITLE_APP,
  formatDocumentTitle,
  resolveRouteTitle,
} from './documentTitle'

describe('resolveRouteTitle', () => {
  it('maps primary list routes', () => {
    expect(resolveRouteTitle('/')).toEqual({ pageKey: 'nav.cases' })
    expect(resolveRouteTitle('/runs')).toEqual({ pageKey: 'nav.runs' })
    expect(resolveRouteTitle('/reports')).toEqual({ pageKey: 'nav.reports' })
    expect(resolveRouteTitle('/reports/coverage')).toEqual({
      pageKey: 'nav.reports',
    })
  })

  it('includes human entity keys and skips UUIDs', () => {
    expect(resolveRouteTitle('/cases/VQA-001')).toEqual({
      pageKey: 'nav.cases',
      entityKey: 'VQA-001',
    })
    expect(
      resolveRouteTitle('/runs/ACME-R-1-20260101T000000Z'),
    ).toEqual({
      pageKey: 'nav.runs',
      entityKey: 'ACME-R-1-20260101T000000Z',
    })
    expect(
      resolveRouteTitle('/cases/550e8400-e29b-41d4-a716-446655440000'),
    ).toEqual({ pageKey: 'nav.cases' })
  })

  it('maps auth and unknown paths', () => {
    expect(resolveRouteTitle('/login')).toEqual({ pageKey: 'login.title' })
    expect(resolveRouteTitle('/nope')).toEqual({ pageKey: 'notFound.title' })
  })
})

describe('formatDocumentTitle', () => {
  it('builds entity · page · project · Vulyk', () => {
    expect(
      formatDocumentTitle({
        entityKey: 'VQA-001',
        pageName: 'Cases',
        projectName: 'Acme',
      }),
    ).toBe(`VQA-001 · Cases · Acme · ${DOCUMENT_TITLE_APP}`)
  })

  it('omits missing project and entity', () => {
    expect(
      formatDocumentTitle({ pageName: 'Sign in' }),
    ).toBe(`Sign in · ${DOCUMENT_TITLE_APP}`)
    expect(
      formatDocumentTitle({ pageName: 'Cases', projectName: 'Acme' }),
    ).toBe(`Cases · Acme · ${DOCUMENT_TITLE_APP}`)
  })
})
