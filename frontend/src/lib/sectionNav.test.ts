import { describe, expect, it } from 'vitest'
import { isCasesSectionPath, isRunsSectionPath } from './sectionNav'

describe('isCasesSectionPath', () => {
  it('matches Cases home and library routes', () => {
    expect(isCasesSectionPath('/')).toBe(true)
    expect(isCasesSectionPath('/shared-steps')).toBe(true)
    expect(isCasesSectionPath('/shared-steps/')).toBe(true)
    expect(isCasesSectionPath('/datasets')).toBe(true)
    expect(isCasesSectionPath('/datasets/')).toBe(true)
  })

  it('does not match case detail or unrelated routes', () => {
    expect(isCasesSectionPath('/cases/VQA-1')).toBe(false)
    expect(isCasesSectionPath('/runs')).toBe(false)
    expect(isCasesSectionPath('/configurations')).toBe(false)
    expect(isCasesSectionPath('/requirements')).toBe(false)
  })
})

describe('isRunsSectionPath', () => {
  it('matches Runs and Configurations', () => {
    expect(isRunsSectionPath('/runs')).toBe(true)
    expect(isRunsSectionPath('/runs/abc')).toBe(true)
    expect(isRunsSectionPath('/configurations')).toBe(true)
  })

  it('does not match Cases library routes', () => {
    expect(isRunsSectionPath('/')).toBe(false)
    expect(isRunsSectionPath('/datasets')).toBe(false)
  })
})
