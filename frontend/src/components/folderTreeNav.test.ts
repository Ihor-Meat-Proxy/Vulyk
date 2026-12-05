import { describe, expect, it } from 'vitest'
import {
  ALL_CASES_KEY,
  UNFILED_KEY,
  folderTreeKeyAction,
  listVisibleFolderIds,
  parentFolderId,
  type FolderTreeNavNode,
} from './folderTreeNav'

const tree: FolderTreeNavNode[] = [
  {
    id: 'a',
    children: [
      { id: 'a1', children: [] },
      { id: 'a2', children: [] },
    ],
  },
  { id: 'b', children: [] },
]

describe('listVisibleFolderIds', () => {
  it('lists all-cases, roots, and unfiled when collapsed', () => {
    expect(listVisibleFolderIds(tree, new Set())).toEqual([
      ALL_CASES_KEY,
      'a',
      'b',
      UNFILED_KEY,
    ])
  })

  it('includes children of expanded folders', () => {
    expect(listVisibleFolderIds(tree, new Set(['a']))).toEqual([
      ALL_CASES_KEY,
      'a',
      'a1',
      'a2',
      'b',
      UNFILED_KEY,
    ])
  })
})

describe('parentFolderId', () => {
  it('maps roots to all-cases and nested to parent', () => {
    expect(parentFolderId(tree, 'a')).toBe(ALL_CASES_KEY)
    expect(parentFolderId(tree, 'a1')).toBe('a')
    expect(parentFolderId(tree, UNFILED_KEY)).toBe(ALL_CASES_KEY)
    expect(parentFolderId(tree, ALL_CASES_KEY)).toBeNull()
  })
})

describe('folderTreeKeyAction', () => {
  const visible = [ALL_CASES_KEY, 'a', 'a1', 'b', UNFILED_KEY]
  const expanded = new Set(['a'])
  const firstChild = (id: string) => (id === 'a' ? 'a1' : null)
  const parentOf = (id: string) => parentFolderId(tree, id)

  it('moves with arrows, home, end', () => {
    expect(
      folderTreeKeyAction(
        'ArrowDown',
        'a',
        visible,
        expanded,
        firstChild,
        parentOf,
      ),
    ).toEqual({ type: 'focus', id: 'a1' })
    expect(
      folderTreeKeyAction('Home', 'b', visible, expanded, firstChild, parentOf),
    ).toEqual({ type: 'focus', id: ALL_CASES_KEY })
    expect(
      folderTreeKeyAction('End', 'a', visible, expanded, firstChild, parentOf),
    ).toEqual({ type: 'focus', id: UNFILED_KEY })
  })

  it('expands / collapses / focuses parent-child with left-right', () => {
    expect(
      folderTreeKeyAction(
        'ArrowRight',
        'b',
        visible,
        new Set(),
        firstChild,
        parentOf,
      ),
    ).toEqual({ type: 'expand', id: 'b' })
    expect(
      folderTreeKeyAction(
        'ArrowRight',
        'a',
        visible,
        expanded,
        firstChild,
        parentOf,
      ),
    ).toEqual({ type: 'focus', id: 'a1' })
    expect(
      folderTreeKeyAction(
        'ArrowLeft',
        'a',
        visible,
        expanded,
        firstChild,
        parentOf,
      ),
    ).toEqual({ type: 'collapse', id: 'a' })
    expect(
      folderTreeKeyAction(
        'ArrowLeft',
        'a1',
        visible,
        expanded,
        firstChild,
        parentOf,
      ),
    ).toEqual({ type: 'focus', id: 'a' })
  })

  it('activates on Enter/Space', () => {
    expect(
      folderTreeKeyAction(
        'Enter',
        'b',
        visible,
        expanded,
        firstChild,
        parentOf,
      ),
    ).toEqual({ type: 'activate', id: 'b' })
    expect(
      folderTreeKeyAction(' ', 'b', visible, expanded, firstChild, parentOf),
    ).toEqual({ type: 'activate', id: 'b' })
  })
})
