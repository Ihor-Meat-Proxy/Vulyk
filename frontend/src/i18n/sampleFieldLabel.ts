/** Sample-seed custom field keys → product i18n (scope=all demo fields). */
const SAMPLE_FIELD_KEYS: Record<string, string> = {
  automated: 'sampleFields.automationPlanned',
  browsers: 'sampleFields.browsers',
}

/** Localise known demo seed field names; pass through operator-defined names. */
export function sampleFieldLabel(
  key: string | undefined,
  fallbackName: string,
  t: (key: string) => string,
): string {
  if (!key) return fallbackName
  const i18nKey = SAMPLE_FIELD_KEYS[key]
  return i18nKey ? t(i18nKey) : fallbackName
}
