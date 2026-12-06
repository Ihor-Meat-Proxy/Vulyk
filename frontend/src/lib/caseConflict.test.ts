import { describe, expect, it } from 'vitest'
import {
  applyConflictChoices,
  conflictDiffs,
  type CaseConflictSnapshot,
} from './caseConflict'

function snap(
  overrides: Partial<CaseConflictSnapshot> = {},
): CaseConflictSnapshot {
  return {
    title: 'A',
    description: '',
    precondition: '',
    automationId: '',
    priority: 'medium',
    status: 'draft',
    tagInput: '',
    steps: [],
    fieldValues: {},
    ...overrides,
  }
}

describe('caseConflict', () => {
  it('lists only changed fields', () => {
    const diffs = conflictDiffs(
      snap({ title: 'Mine', description: 'local desc' }),
      snap({ title: 'Theirs', description: 'local desc', priority: 'high' }),
    )
    expect(diffs.map((d) => d.id).sort()).toEqual(['priority', 'title'])
  })

  it('merges field-by-field choices', () => {
    const local = snap({
      title: 'Mine',
      description: 'local',
      priority: 'low',
      fieldValues: { f1: 'L', f2: 'same' },
    })
    const server = snap({
      title: 'Theirs',
      description: 'server',
      priority: 'high',
      fieldValues: { f1: 'S', f2: 'same' },
    })
    const merged = applyConflictChoices(local, server, {
      title: 'local',
      description: 'server',
      priority: 'server',
      'cf:f1': 'local',
    })
    expect(merged.title).toBe('Mine')
    expect(merged.description).toBe('server')
    expect(merged.priority).toBe('high')
    expect(merged.fieldValues.f1).toBe('L')
  })
})
