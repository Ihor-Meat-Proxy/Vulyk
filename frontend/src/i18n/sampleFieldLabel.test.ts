import { describe, expect, it } from 'vitest'
import { sampleFieldLabel } from './sampleFieldLabel'

describe('sampleFieldLabel', () => {
  const t = (key: string) =>
    ({
      'sampleFields.automationPlanned': 'Automatisierung geplant',
      'sampleFields.browsers': 'Browser',
    })[key] ?? key

  it('localises known sample seed keys', () => {
    expect(sampleFieldLabel('automated', 'Automation planned', t)).toBe(
      'Automatisierung geplant',
    )
    expect(sampleFieldLabel('browsers', 'Browsers', t)).toBe('Browser')
  })

  it('passes through operator-defined field names', () => {
    expect(sampleFieldLabel('severity-risk', 'Severity', t)).toBe('Severity')
    expect(sampleFieldLabel(undefined, 'Custom', t)).toBe('Custom')
  })
})
