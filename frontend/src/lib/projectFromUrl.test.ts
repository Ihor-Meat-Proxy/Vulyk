import { describe, expect, it } from 'vitest'
import { resolveProjectId } from './projectFromUrl'

const list = [
  { id: 'id-a', key: 'AAA' },
  { id: 'id-b', key: 'BBB' },
]

describe('resolveProjectId', () => {
  it('prefers URL key over localStorage', () => {
    expect(resolveProjectId(list, 'BBB', 'id-a')).toBe('id-b')
  })

  it('accepts URL project id', () => {
    expect(resolveProjectId(list, 'id-b', 'id-a')).toBe('id-b')
  })

  it('falls back to stored then first', () => {
    expect(resolveProjectId(list, null, 'id-a')).toBe('id-a')
    expect(resolveProjectId(list, 'missing', 'id-a')).toBe('id-a')
    expect(resolveProjectId(list, null, 'gone')).toBe('id-a')
    expect(resolveProjectId([], 'BBB', 'id-a')).toBe(null)
  })
})
