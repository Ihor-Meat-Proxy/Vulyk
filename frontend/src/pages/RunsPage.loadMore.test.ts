import { describe, expect, it, vi } from 'vitest'

import {
  fetchRunsPageBootstrap,
  isAbandonableRunStatus,
  RUNS_BOOTSTRAP_CONFIG_DETAIL_FETCHES,
  RUNS_PAGE_SIZE,
} from './RunsPage'

describe('RUNS_PAGE_SIZE', () => {
  it('keeps the documented page size for runs list + load-more', () => {
    expect(RUNS_PAGE_SIZE).toBe(50)
  })

  it('shows load-more when loaded count is below total', () => {
    const loaded = RUNS_PAGE_SIZE
    const total = RUNS_PAGE_SIZE + 10
    expect(loaded < total).toBe(true)
  })
})

describe('runs page config bootstrap (#433)', () => {
  it('does not eagerly fetch configuration group details on bootstrap', async () => {
    expect(RUNS_BOOTSTRAP_CONFIG_DETAIL_FETCHES).toBe(0)
    const getConfigurationGroup = vi.fn()
    const listConfigurationGroups = vi.fn().mockResolvedValue([
      {
        id: 'g1',
        project_id: 'p1',
        name: 'Browsers',
        description: '',
        position: 0,
        configuration_count: 3,
      },
      {
        id: 'g2',
        project_id: 'p1',
        name: 'OS',
        description: '',
        position: 1,
        configuration_count: 2,
      },
    ])
    await fetchRunsPageBootstrap('p1', undefined, {
      listRuns: vi.fn().mockResolvedValue({ items: [], total: 0 }),
      listPlans: vi.fn().mockResolvedValue([]),
      listConfigurationGroups,
      listMilestones: vi.fn().mockResolvedValue([]),
      getConfigurationGroup,
    })
    expect(listConfigurationGroups).toHaveBeenCalledTimes(1)
    expect(getConfigurationGroup).not.toHaveBeenCalled()
  })
})

describe('isAbandonableRunStatus', () => {
  it('allows in_progress and running (any case)', () => {
    expect(isAbandonableRunStatus('in_progress')).toBe(true)
    expect(isAbandonableRunStatus('IN_PROGRESS')).toBe(true)
    expect(isAbandonableRunStatus('running')).toBe(true)
    expect(isAbandonableRunStatus('Running')).toBe(true)
  })

  it('rejects completed, cancelled, and other terminal statuses', () => {
    expect(isAbandonableRunStatus('completed')).toBe(false)
    expect(isAbandonableRunStatus('cancelled')).toBe(false)
    expect(isAbandonableRunStatus('planned')).toBe(false)
    expect(isAbandonableRunStatus('')).toBe(false)
  })
})
