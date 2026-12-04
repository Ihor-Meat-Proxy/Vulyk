import { describe, expect, it } from 'vitest'
import { TestIds } from '../testing'
import { runsSectionNavItems } from './RunsSectionNav'

const t = (key: string) => key

describe('runsSectionNavItems', () => {
  it('always includes Runs home', () => {
    expect(runsSectionNavItems(t, false)).toEqual([
      {
        to: '/runs',
        label: 'nav.runs',
        testId: TestIds.sectionSubnavRuns,
        end: true,
      },
    ])
  })

  it('adds Configurations when libraries are visible', () => {
    const items = runsSectionNavItems(t, true)
    expect(items.map((i) => i.to)).toEqual(['/runs', '/configurations'])
    expect(items[1]?.testId).toBe(TestIds.navLinkConfigurations)
  })
})
