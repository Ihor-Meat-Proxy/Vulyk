import { describe, expect, it } from 'vitest'
import { countSparklineStatuses } from './sparklineSummary'

describe('countSparklineStatuses', () => {
  it('counts passed, failed, and other', () => {
    expect(
      countSparklineStatuses([
        'passed',
        'Passed',
        'failed',
        'FAILED',
        'skipped',
        'blocked',
      ]),
    ).toEqual({ total: 6, passed: 2, failed: 2, other: 2 })
  })

  it('returns zeros for an empty list', () => {
    expect(countSparklineStatuses([])).toEqual({
      total: 0,
      passed: 0,
      failed: 0,
      other: 0,
    })
  })
})
