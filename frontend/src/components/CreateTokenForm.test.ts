import { describe, expect, it } from 'vitest'
import { validateCreateTokenInput } from './CreateTokenForm'

describe('validateCreateTokenInput (#436)', () => {
  it('requires a project and at least one permission', () => {
    expect(
      validateCreateTokenInput({
        projectId: '',
        permissions: ['view_project'],
      }),
    ).toBe('project')
    expect(validateCreateTokenInput({ projectId: 'p1', permissions: [] })).toBe(
      'permissions',
    )
    expect(
      validateCreateTokenInput({
        projectId: 'p1',
        permissions: ['view_project', 'view_reports'],
      }),
    ).toBe('ok')
  })
})
