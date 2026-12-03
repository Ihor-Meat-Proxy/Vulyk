import { describe, expect, it } from 'vitest'
import { TestIds } from '../testing'
import { casesSectionNavItems } from './CasesSectionNav'

const t = (key: string) => key

describe('casesSectionNavItems', () => {
  it('always includes Cases home', () => {
    const items = casesSectionNavItems(t, false)
    expect(items).toEqual([
      {
        to: '/',
        label: 'nav.cases',
        testId: TestIds.sectionSubnavCases,
        end: true,
      },
    ])
  })

  it('adds Shared steps and Datasets when libraries are visible', () => {
    const items = casesSectionNavItems(t, true)
    expect(items.map((i) => i.to)).toEqual(['/', '/shared-steps', '/datasets'])
    expect(items[1]?.testId).toBe(TestIds.navLinkSharedSteps)
    expect(items[2]?.testId).toBe(TestIds.navLinkDatasets)
  })
})
