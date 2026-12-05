/** Resolve active project: URL (`?project=` key or id) wins over localStorage. */
export function resolveProjectId(
  list: { id: string; key: string }[],
  urlValue: string | null | undefined,
  storedId: string | null | undefined,
): string | null {
  const url = urlValue?.trim()
  if (url) {
    const hit =
      list.find((p) => p.key === url) ?? list.find((p) => p.id === url)
    if (hit) return hit.id
  }
  const stored = storedId?.trim()
  if (stored) {
    const hit = list.find((p) => p.id === stored)
    if (hit) return hit.id
  }
  return list[0]?.id ?? null
}

export const PROJECT_QUERY = 'project'
