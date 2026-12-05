/** CLDR plural categories used in locale files (`key.one`, `key.few`, …). */
export const PLURAL_CATEGORIES = ['one', 'few', 'many', 'other'] as const
export type PluralCategory = (typeof PLURAL_CATEGORIES)[number]

const PLURAL_COUNT_VARS = ['count', 'n', 'items', 'files'] as const

/** Prefer count / n / items / files when present and finite. */
export function pluralCountFromVars(
  vars?: Record<string, string | number>,
): number | null {
  if (!vars) return null
  for (const name of PLURAL_COUNT_VARS) {
    if (!(name in vars)) continue
    const n = Number(vars[name])
    if (Number.isFinite(n)) return n
  }
  return null
}

export function selectPluralCategory(
  locale: string,
  count: number,
): PluralCategory {
  try {
    const selected = new Intl.PluralRules(locale).select(count)
    if ((PLURAL_CATEGORIES as readonly string[]).includes(selected)) {
      return selected as PluralCategory
    }
  } catch {
    /* fall through */
  }
  return count === 1 ? 'one' : 'other'
}

/**
 * Resolve `key` or `key.<category>` using Intl.PluralRules when a count var
 * is present and plural siblings exist. Falls back to `key.other`, then `key`.
 */
export function resolveMessageKey(
  hasKey: (k: string) => boolean,
  key: string,
  locale: string,
  vars?: Record<string, string | number>,
): string {
  const count = pluralCountFromVars(vars)
  const hasPluralSibling = PLURAL_CATEGORIES.some((c) =>
    hasKey(`${key}.${c}`),
  )
  if (count === null || !hasPluralSibling) {
    return key
  }
  const category = selectPluralCategory(locale, count)
  if (hasKey(`${key}.${category}`)) return `${key}.${category}`
  if (hasKey(`${key}.other`)) return `${key}.other`
  return key
}

export function interpolate(
  text: string,
  vars?: Record<string, string | number>,
): string {
  if (!vars) return text
  let out = text
  for (const [k, v] of Object.entries(vars)) {
    out = out.replaceAll(`{${k}}`, String(v))
  }
  return out
}

export function formatMessage(
  lookup: (k: string) => string | undefined,
  hasKey: (k: string) => boolean,
  locale: string,
  key: string,
  vars?: Record<string, string | number>,
): string {
  const resolved = resolveMessageKey(hasKey, key, locale, vars)
  const text = lookup(resolved) ?? lookup(key) ?? key
  return interpolate(text, vars)
}
