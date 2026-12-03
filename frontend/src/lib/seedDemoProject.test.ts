/** @vitest-environment jsdom */
import { afterEach, describe, expect, it, vi } from 'vitest'
import { seedDemoProject } from './seedDemoProject'

describe('seedDemoProject (SSO CSRF regression #423)', () => {
  const originalFetch = globalThis.fetch

  afterEach(() => {
    globalThis.fetch = originalFetch
    document.cookie = 'vulyk_csrf=; Max-Age=0; path=/'
    vi.restoreAllMocks()
  })

  it('sends X-Vulyk-Csrf on suite and case POSTs (cookie-only SSO session)', async () => {
    // Simulate post-SSO callback: CSRF cookie present, no bearer in localStorage.
    document.cookie = 'vulyk_csrf=sso-csrf-token; path=/'
    localStorage.clear()

    const seen: { url: string; csrf: string | null; method: string }[] = []
    globalThis.fetch = vi.fn(
      async (input: RequestInfo | URL, init?: RequestInit) => {
        const url = String(input)
        const headers = new Headers(init?.headers)
        seen.push({
          url,
          method: (init?.method ?? 'GET').toUpperCase(),
          csrf: headers.get('X-Vulyk-Csrf'),
        })

        if (url.endsWith('/api/v1/projects') && init?.method === 'POST') {
          return new Response(
            JSON.stringify({
              id: 'proj-1',
              key: 'DEMO',
              name: 'Demo',
              description: '',
              case_key_prefix: 'D',
              next_case_number: 1,
              created_at: '2024-01-01T00:00:00Z',
              updated_at: '2024-01-01T00:00:00Z',
            }),
            { status: 200, headers: { 'Content-Type': 'application/json' } },
          )
        }
        if (url.includes('/suites') && init?.method === 'POST') {
          return new Response(
            JSON.stringify({
              id: 'suite-1',
              project_id: 'proj-1',
              name: 'Smoke',
              parent_id: null,
              sort_order: 0,
            }),
            { status: 200, headers: { 'Content-Type': 'application/json' } },
          )
        }
        if (url.includes('/cases') && init?.method === 'POST') {
          return new Response(
            JSON.stringify({
              case: {
                id: 'case-1',
                project_id: 'proj-1',
                key: 'D-1',
                title: 'Login',
              },
              steps: [],
              tags: [],
              custom_fields: [],
            }),
            { status: 200, headers: { 'Content-Type': 'application/json' } },
          )
        }
        return new Response('not found', { status: 404 })
      },
    ) as typeof fetch

    await seedDemoProject({
      projectName: 'Demo project',
      projectDescription: 'desc',
      suiteName: 'Smoke',
      caseTitle: 'Login',
      caseDescription: 'case desc',
      stepAction: 'Open app',
      stepExpected: 'Loads',
    })

    const posts = seen.filter((s) => s.method === 'POST')
    expect(posts.length).toBe(3)
    // Pre-fix raw fetch skipped CSRF on suite/case; all three must carry it.
    for (const post of posts) {
      expect(post.csrf).toBe('sso-csrf-token')
    }
    expect(posts.some((p) => p.url.includes('/suites'))).toBe(true)
    expect(posts.some((p) => p.url.includes('/cases'))).toBe(true)
  })
})
