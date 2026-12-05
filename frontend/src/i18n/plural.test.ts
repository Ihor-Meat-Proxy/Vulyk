import { describe, expect, it } from 'vitest'
import { localeDictionaries } from './index'
import { formatMessage, selectPluralCategory } from './plural'
import { intlLocale, type Locale } from './types'

function t(
  locale: Locale,
  key: string,
  vars?: Record<string, string | number>,
) {
  const dict = localeDictionaries[locale]
  const en = localeDictionaries.en
  return formatMessage(
    (k) => dict[k] ?? en[k],
    (k) => k in dict || k in en,
    intlLocale(locale),
    key,
    vars,
  )
}

describe('Intl.PluralRules categories', () => {
  it('uk uses one/few/many for classic Slavic counts', () => {
    expect(selectPluralCategory('uk-UA', 0)).toBe('many')
    expect(selectPluralCategory('uk-UA', 1)).toBe('one')
    expect(selectPluralCategory('uk-UA', 2)).toBe('few')
    expect(selectPluralCategory('uk-UA', 5)).toBe('many')
    expect(selectPluralCategory('uk-UA', 21)).toBe('one')
  })

  it('en uses one vs other', () => {
    expect(selectPluralCategory('en-US', 0)).toBe('other')
    expect(selectPluralCategory('en-US', 1)).toBe('one')
    expect(selectPluralCategory('en-US', 2)).toBe('other')
    expect(selectPluralCategory('en-US', 5)).toBe('other')
    expect(selectPluralCategory('en-US', 21)).toBe('other')
  })

  it('fr uses one vs other (including 0 as one)', () => {
    expect(selectPluralCategory('fr-FR', 0)).toBe('one')
    expect(selectPluralCategory('fr-FR', 1)).toBe('one')
    expect(selectPluralCategory('fr-FR', 2)).toBe('other')
    expect(selectPluralCategory('fr-FR', 5)).toBe('other')
    expect(selectPluralCategory('fr-FR', 21)).toBe('other')
  })
})

describe('plural-aware count messages', () => {
  const counts = [0, 1, 2, 5, 21] as const

  it('uk cases.count word forms', () => {
    const expected: Record<(typeof counts)[number], string> = {
      0: 'кейсів',
      1: 'кейс',
      2: 'кейси',
      5: 'кейсів',
      21: 'кейс',
    }
    for (const n of counts) {
      expect(t('uk', 'cases.count', { count: n })).toBe(expected[n])
    }
  })

  it('en cases.count word forms', () => {
    const expected: Record<(typeof counts)[number], string> = {
      0: 'cases',
      1: 'case',
      2: 'cases',
      5: 'cases',
      21: 'cases',
    }
    for (const n of counts) {
      expect(t('en', 'cases.count', { count: n })).toBe(expected[n])
    }
  })

  it('fr cases.count stays readable for 0/1/many', () => {
    expect(t('fr', 'cases.count', { count: 0 })).toBe('cas')
    expect(t('fr', 'cases.count', { count: 1 })).toBe('cas')
    expect(t('fr', 'cases.count', { count: 5 })).toBe('cas')
  })

  it('uk pwa.queued chooses few vs many', () => {
    expect(t('uk', 'pwa.queued', { count: 1 })).toBe('1 результат у черзі')
    expect(t('uk', 'pwa.queued', { count: 2 })).toBe('2 результати у черзі')
    expect(t('uk', 'pwa.queued', { count: 5 })).toBe('5 результатів у черзі')
    expect(t('uk', 'pwa.queued', { count: 21 })).toBe('21 результат у черзі')
  })

  it('en chat.createdCases drops (s) hedge', () => {
    expect(t('en', 'chat.createdCases', { count: 1 })).toBe('Created 1 case')
    expect(t('en', 'chat.createdCases', { count: 0 })).toBe('Created 0 cases')
    expect(t('en', 'chat.createdCases', { count: 5 })).toBe('Created 5 cases')
  })
})
