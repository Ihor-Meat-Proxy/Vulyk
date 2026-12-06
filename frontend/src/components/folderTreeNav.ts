/** APG Tree keyboard helpers for the case folder tree (folders only). */

export const ALL_CASES_KEY = '__all__'
export const UNFILED_KEY = '__unfiled__'

export type FolderTreeNavNode = {
  id: string
  children: FolderTreeNavNode[]
}

export function listVisibleFolderIds(
  roots: FolderTreeNavNode[],
  expanded: ReadonlySet<string>,
): string[] {
  const out: string[] = [ALL_CASES_KEY]
  const walk = (nodes: FolderTreeNavNode[]) => {
    for (const n of nodes) {
      out.push(n.id)
      if (expanded.has(n.id)) walk(n.children)
    }
  }
  walk(roots)
  out.push(UNFILED_KEY)
  return out
}

export function parentFolderId(
  roots: FolderTreeNavNode[],
  id: string,
): string | null {
  if (id === ALL_CASES_KEY) return null
  if (id === UNFILED_KEY) return ALL_CASES_KEY
  const walk = (
    nodes: FolderTreeNavNode[],
    parent: string | null,
  ): string | null | undefined => {
    for (const n of nodes) {
      if (n.id === id) return parent
      const found = walk(n.children, n.id)
      if (found !== undefined) return found
    }
    return undefined
  }
  const found = walk(roots, ALL_CASES_KEY)
  return found === undefined ? null : found
}

export function isExpandableFolderId(id: string): boolean {
  return id !== ALL_CASES_KEY
}

export type FolderTreeKeyAction =
  | { type: 'focus'; id: string }
  | { type: 'expand'; id: string }
  | { type: 'collapse'; id: string }
  | { type: 'activate'; id: string }

/**
 * Map an APG Tree key to a single action. Returns null when the key is not
 * handled (so the event should not be preventDefault'd).
 */
export function folderTreeKeyAction(
  key: string,
  focusedId: string,
  visible: string[],
  expanded: ReadonlySet<string>,
  firstChildId: (id: string) => string | null,
  parentOf: (id: string) => string | null,
): FolderTreeKeyAction | null {
  const idx = visible.indexOf(focusedId)
  if (idx < 0) return null

  switch (key) {
    case 'ArrowDown':
      return idx < visible.length - 1
        ? { type: 'focus', id: visible[idx + 1]! }
        : null
    case 'ArrowUp':
      return idx > 0 ? { type: 'focus', id: visible[idx - 1]! } : null
    case 'Home':
      return visible[0] ? { type: 'focus', id: visible[0] } : null
    case 'End':
      return visible.length
        ? { type: 'focus', id: visible[visible.length - 1]! }
        : null
    case 'ArrowRight': {
      if (!isExpandableFolderId(focusedId)) return null
      if (!expanded.has(focusedId)) return { type: 'expand', id: focusedId }
      const child = firstChildId(focusedId)
      return child ? { type: 'focus', id: child } : null
    }
    case 'ArrowLeft': {
      if (!isExpandableFolderId(focusedId)) return null
      if (expanded.has(focusedId)) return { type: 'collapse', id: focusedId }
      const parent = parentOf(focusedId)
      return parent ? { type: 'focus', id: parent } : null
    }
    case 'Enter':
    case ' ':
      return { type: 'activate', id: focusedId }
    default:
      return null
  }
}
