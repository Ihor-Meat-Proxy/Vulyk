import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type KeyboardEvent as ReactKeyboardEvent,
} from 'react'
import { Link } from 'react-router-dom'
import { api, type Suite, type TestCase } from '../api'
import { useI18n } from '../i18n'
import { TestIds, listChildProps, listItemProps, testIdProps } from '../testing'
import { CaseStatusIcon } from './CaseStatusIcon'
import {
  ALL_CASES_KEY,
  UNFILED_KEY,
  folderTreeKeyAction,
  listVisibleFolderIds,
  parentFolderId,
} from './folderTreeNav'

const TREE_PAGE = 100

type Props = {
  projectId: string
  suites: Suite[]
  /** Unfiltered project case total (All cases). */
  projectCaseTotal: number
  selectedSuiteId: string | null
  selectedCaseId?: string | null
  canManage: boolean
  canEditCases: boolean
  onSelectSuite: (id: string | null) => void
  onCreateFolder: (parentId: string | null) => void
  onRenameFolder: (suite: Suite) => void
  onDeleteFolder: (suite: Suite) => void
  onMoveCase: (caseId: string, suiteId: string | null) => void
  onMoveFolder: (suiteId: string, parentId: string | null) => void
  /** Bump to invalidate cached folder case pages after mutations. */
  reloadToken?: number
}

type FolderNode = Suite & { children: FolderNode[] }

type FolderCasesState = {
  items: TestCase[]
  total: number
  loading: boolean
}

function buildTree(suites: Suite[]): FolderNode[] {
  const map = new Map<string, FolderNode>()
  for (const s of suites) {
    map.set(s.id, { ...s, children: [] })
  }
  const roots: FolderNode[] = []
  for (const s of suites) {
    const node = map.get(s.id)!
    if (s.parent_id && map.has(s.parent_id)) {
      map.get(s.parent_id)!.children.push(node)
    } else {
      roots.push(node)
    }
  }
  const sortRec = (nodes: FolderNode[]) => {
    nodes.sort(
      (a, b) => a.sort_order - b.sort_order || a.name.localeCompare(b.name),
    )
    nodes.forEach((n) => sortRec(n.children))
  }
  sortRec(roots)
  return roots
}

function countTooltip(
  recursive: number,
  direct: number,
  t: (key: string, vars?: Record<string, string | number>) => string,
): string {
  return t('cases.folderDirectCount', { recursive, direct })
}

export function CaseFolderTree({
  projectId,
  suites,
  projectCaseTotal,
  selectedSuiteId,
  selectedCaseId,
  canManage,
  canEditCases,
  onSelectSuite,
  onCreateFolder,
  onRenameFolder,
  onDeleteFolder,
  onMoveCase,
  onMoveFolder,
  reloadToken = 0,
}: Props) {
  const { t } = useI18n()
  const tree = useMemo(() => buildTree(suites), [suites])
  // Start collapsed — expand loads direct cases for that folder only.
  const [expanded, setExpanded] = useState<Set<string>>(() => new Set())
  const [folderCases, setFolderCases] = useState<
    Record<string, FolderCasesState>
  >({})
  const folderCasesRef = useRef(folderCases)
  folderCasesRef.current = folderCases
  const [dragCaseId, setDragCaseId] = useState<string | null>(null)
  const [dragFolderId, setDragFolderId] = useState<string | null>(null)
  const [mobileMoveCaseId, setMobileMoveCaseId] = useState<string | null>(null)
  const [focusedId, setFocusedId] = useState<string>(ALL_CASES_KEY)
  const itemRefs = useRef(new Map<string, HTMLElement>())

  useEffect(() => {
    setFolderCases({})
    setExpanded(new Set())
    setFocusedId(ALL_CASES_KEY)
  }, [projectId, reloadToken])

  const visibleIds = useMemo(
    () => listVisibleFolderIds(tree, expanded),
    [tree, expanded],
  )

  const focusItem = useCallback((id: string) => {
    setFocusedId(id)
    // Focus after paint so newly expanded items exist in the DOM.
    requestAnimationFrame(() => {
      itemRefs.current.get(id)?.focus()
    })
  }, [])

  const setItemRef = useCallback((id: string, el: HTMLElement | null) => {
    if (el) itemRefs.current.set(id, el)
    else itemRefs.current.delete(id)
  }, [])

  const loadFolderCases = useCallback(
    async (suiteId: string | null, append: boolean) => {
      const key = suiteId ?? UNFILED_KEY
      const offset = append
        ? (folderCasesRef.current[key]?.items.length ?? 0)
        : 0
      setFolderCases((prev) => ({
        ...prev,
        [key]: {
          items: append ? (prev[key]?.items ?? []) : [],
          total: append ? (prev[key]?.total ?? 0) : 0,
          loading: true,
        },
      }))
      try {
        const page = await api.listCases(projectId, {
          suiteId: suiteId ?? undefined,
          directOnly: suiteId != null,
          unfiledOnly: suiteId == null,
          limit: TREE_PAGE,
          offset,
        })
        setFolderCases((prev) => {
          const prevItems = append ? (prev[key]?.items ?? []) : []
          return {
            ...prev,
            [key]: {
              items: [...prevItems, ...page.items],
              total: page.total,
              loading: false,
            },
          }
        })
      } catch {
        setFolderCases((prev) => ({
          ...prev,
          [key]: {
            items: prev[key]?.items ?? [],
            total: prev[key]?.total ?? 0,
            loading: false,
          },
        }))
      }
    },
    [projectId],
  )

  const expandFolder = useCallback(
    (id: string) => {
      setExpanded((prev) => {
        if (prev.has(id)) return prev
        const next = new Set(prev)
        next.add(id)
        return next
      })
      if (id === UNFILED_KEY) {
        if (!folderCasesRef.current[UNFILED_KEY]) {
          void loadFolderCases(null, false)
        }
      } else if (!folderCasesRef.current[id]) {
        void loadFolderCases(id, false)
      }
    },
    [loadFolderCases],
  )

  const collapseFolder = useCallback((id: string) => {
    setExpanded((prev) => {
      if (!prev.has(id)) return prev
      const next = new Set(prev)
      next.delete(id)
      return next
    })
  }, [])

  const toggle = (id: string) => {
    if (expanded.has(id)) collapseFolder(id)
    else expandFolder(id)
  }

  const activateId = useCallback(
    (id: string) => {
      if (id === ALL_CASES_KEY || id === UNFILED_KEY) onSelectSuite(null)
      else onSelectSuite(id)
    },
    [onSelectSuite],
  )

  const firstChildId = useCallback(
    (id: string): string | null => {
      if (id === ALL_CASES_KEY) return tree[0]?.id ?? null
      if (id === UNFILED_KEY) return null
      const find = (nodes: FolderNode[]): FolderNode | null => {
        for (const n of nodes) {
          if (n.id === id) return n
          const nested = find(n.children)
          if (nested) return nested
        }
        return null
      }
      return find(tree)?.children[0]?.id ?? null
    },
    [tree],
  )

  const onTreeKeyDown = (e: ReactKeyboardEvent<HTMLElement>) => {
    const target = e.target as HTMLElement | null
    if (!target?.closest?.('[role="treeitem"]')) return
    // Let Tab leave the tree; ignore keys typed in nested widgets (Move to).
    if (
      target.closest(
        'a, select, input, textarea, [data-testid="folder-case-item-move"]',
      )
    ) {
      return
    }

    const action = folderTreeKeyAction(
      e.key,
      focusedId,
      visibleIds,
      expanded,
      firstChildId,
      (id) => parentFolderId(tree, id),
    )
    if (!action) return
    e.preventDefault()
    e.stopPropagation()
    if (action.type === 'focus') focusItem(action.id)
    else if (action.type === 'expand') {
      expandFolder(action.id)
      focusItem(action.id)
    } else if (action.type === 'collapse') {
      collapseFolder(action.id)
      focusItem(action.id)
    } else if (action.type === 'activate') {
      activateId(action.id)
      focusItem(action.id)
    }
  }

  const onDropTarget = (suiteId: string | null) => {
    if (dragCaseId && canEditCases) {
      onMoveCase(dragCaseId, suiteId)
      setDragCaseId(null)
    } else if (dragFolderId && canManage && suiteId !== dragFolderId) {
      onMoveFolder(dragFolderId, suiteId)
      setDragFolderId(null)
    }
  }

  const renderCases = (suiteId: string | null, depth: number) => {
    const key = suiteId ?? UNFILED_KEY
    const state = folderCases[key]
    if (!state) return null
    return (
      <>
        {state.items.map((c, index) => (
          <div
            key={c.id}
            className={`folder-tree-case${selectedCaseId === c.id ? ' active' : ''}`}
            style={{ paddingLeft: `${0.75 + depth * 0.9}rem` }}
            draggable={canEditCases}
            onDragStart={() => setDragCaseId(c.id)}
            onDragEnd={() => setDragCaseId(null)}
            {...listItemProps(TestIds.folderCaseItem, {
              entityId: c.id,
              entityKey: c.key,
              index,
              depth,
            })}
          >
            <span
              className={`priority-bar priority-${c.priority}`}
              aria-hidden
            />
            <span
              className={`case-status-token status-${c.status}`}
              title={c.status}
            >
              <CaseStatusIcon status={c.status} />
              <span className="visually-hidden">{c.status}</span>
            </span>
            <Link
              to={`/cases/${encodeURIComponent(c.key)}`}
              className="folder-tree-case-link"
              tabIndex={-1}
              {...listChildProps(TestIds.folderCaseItem, 'link')}
            >
              <span className="folder-tree-case-key">{c.key}</span>
              <span className="folder-tree-case-title">{c.title}</span>
            </Link>
            {canEditCases && (
              <button
                type="button"
                className="folder-tree-move-btn"
                aria-label={t('folders.moveCase')}
                onClick={() =>
                  setMobileMoveCaseId((prev) => (prev === c.id ? null : c.id))
                }
                {...listChildProps(TestIds.folderCaseItem, 'move')}
              >
                {t('folders.moveTo')}
              </button>
            )}
            {mobileMoveCaseId === c.id && (
              <label className="folder-tree-move-select">
                <span className="visually-hidden">{t('folders.moveTo')}</span>
                <select
                  value={c.suite_id ?? ''}
                  onChange={(e) => {
                    const next = e.target.value || null
                    onMoveCase(c.id, next)
                    setMobileMoveCaseId(null)
                  }}
                  {...listChildProps(TestIds.folderCaseItem, 'move-select')}
                >
                  <option value="">{t('folders.root')}</option>
                  {suites.map((s) => (
                    <option key={s.id} value={s.id}>
                      {s.name}
                    </option>
                  ))}
                </select>
              </label>
            )}
          </div>
        ))}
        {state.loading && (
          <p
            className="muted"
            style={{
              paddingLeft: `${0.75 + depth * 0.9}rem`,
              fontSize: '0.8rem',
            }}
            {...testIdProps(TestIds.folderTreeLoading)}
          >
            {t('common.loading')}
          </p>
        )}
        {!state.loading && state.items.length < state.total && (
          <button
            type="button"
            className="folder-tree-load-more"
            style={{ marginLeft: `${0.75 + depth * 0.9}rem` }}
            onClick={() => void loadFolderCases(suiteId, true)}
            {...testIdProps(TestIds.folderNodeLoadMore)}
          >
            {t('folders.loadMore')} ({state.items.length}/{state.total})
          </button>
        )}
      </>
    )
  }

  const renderFolder = (node: FolderNode, depth: number, index: number) => {
    const open = expanded.has(node.id)
    const recursive = node.case_count ?? 0
    const direct = node.direct_case_count ?? 0
    const level = depth + 1
    const selected = selectedSuiteId === node.id
    const tabIndex = focusedId === node.id ? 0 : -1

    return (
      <div
        key={node.id}
        role="treeitem"
        aria-level={level}
        aria-expanded={open}
        aria-selected={selected}
        tabIndex={tabIndex}
        className={`folder-tree-node${selected ? ' is-selected' : ''}`}
        onFocus={(e) => {
          e.stopPropagation()
          setFocusedId(node.id)
        }}
        onClick={(e) => {
          // Nested treeitems: stop bubble or parent onClick re-selects ancestor.
          e.stopPropagation()
          setFocusedId(node.id)
          onSelectSuite(node.id)
        }}
        ref={(el) => setItemRef(node.id, el)}
        {...listItemProps(TestIds.folderNode, {
          entityId: node.id,
          index,
          depth,
        })}
      >
        <div
          className={`folder-tree-folder-line folder-tree-folder${selected ? ' active' : ''}`}
          style={{ paddingLeft: `${0.35 + depth * 0.9}rem` }}
          draggable={canManage}
          onDragStart={() => setDragFolderId(node.id)}
          onDragEnd={() => setDragFolderId(null)}
          onDragOver={(e) => e.preventDefault()}
          onDrop={(e) => {
            e.preventDefault()
            onDropTarget(node.id)
          }}
        >
          <span
            className="folder-tree-twistie"
            aria-hidden
            onClick={(e) => {
              e.stopPropagation()
              setFocusedId(node.id)
              toggle(node.id)
            }}
            {...testIdProps(TestIds.folderNodeTwistie)}
          >
            {open ? '−' : '+'}
          </span>
          <span
            className="folder-tree-folder-btn"
            title={countTooltip(recursive, direct, t)}
            {...testIdProps(TestIds.folderNodeButton)}
          >
            <span className="folder-icon" aria-hidden />
            <span
              className="folder-tree-folder-name"
              {...testIdProps(TestIds.folderNodeName)}
            >
              {node.name}
            </span>
            <span
              className="folder-tree-count"
              title={countTooltip(recursive, direct, t)}
              {...testIdProps(TestIds.folderNodeCount)}
            >
              {recursive}
            </span>
          </span>
          {canManage && (
            <span className="folder-tree-actions">
              <button
                type="button"
                className="icon-btn"
                tabIndex={-1}
                title={t('folders.addChild')}
                aria-label={t('folders.addChild')}
                onClick={(e) => {
                  e.stopPropagation()
                  onCreateFolder(node.id)
                }}
                {...testIdProps(TestIds.folderNodeAddChild)}
              >
                +
              </button>
              <button
                type="button"
                className="icon-btn"
                tabIndex={-1}
                title={t('folders.rename')}
                aria-label={t('folders.rename')}
                onClick={(e) => {
                  e.stopPropagation()
                  onRenameFolder(node)
                }}
                {...testIdProps(TestIds.folderNodeRename)}
              >
                ✎
              </button>
              <button
                type="button"
                className="icon-btn danger"
                tabIndex={-1}
                title={t('folders.delete')}
                aria-label={t('folders.delete')}
                onClick={(e) => {
                  e.stopPropagation()
                  onDeleteFolder(node)
                }}
                {...testIdProps(TestIds.folderNodeDelete)}
              >
                ⌫
              </button>
            </span>
          )}
        </div>
        {open && node.children.length > 0 && (
          <div role="group" className="folder-tree-children">
            {node.children.map((child, childIndex) =>
              renderFolder(child, depth + 1, childIndex),
            )}
          </div>
        )}
        {open && renderCases(node.id, depth + 1)}
      </div>
    )
  }

  const unfiledOpen = expanded.has(UNFILED_KEY)

  return (
    <div
      className="folder-tree"
      role="region"
      aria-label={t('folders.panel')}
      {...testIdProps(TestIds.folderTree)}
    >
      <div className="folder-tree-toolbar">
        <span className="folder-tree-title">{t('folders.title')}</span>
        {canManage && (
          <button
            type="button"
            className="btn secondary"
            onClick={() => onCreateFolder(null)}
            {...testIdProps(TestIds.folderTreeNewButton)}
          >
            {t('folders.new')}
          </button>
        )}
      </div>
      <div
        role="tree"
        aria-label={t('folders.title')}
        className="folder-tree-list"
        tabIndex={-1}
        onKeyDown={onTreeKeyDown}
      >
        <div
          role="treeitem"
          aria-level={1}
          aria-selected={selectedSuiteId === null}
          tabIndex={focusedId === ALL_CASES_KEY ? 0 : -1}
          className={`folder-tree-root${selectedSuiteId === null ? ' active' : ''}`}
          onFocus={(e) => {
            e.stopPropagation()
            setFocusedId(ALL_CASES_KEY)
          }}
          onClick={(e) => {
            e.stopPropagation()
            setFocusedId(ALL_CASES_KEY)
            onSelectSuite(null)
          }}
          onDragOver={(e) => e.preventDefault()}
          onDrop={(e) => {
            e.preventDefault()
            onDropTarget(null)
          }}
          ref={(el) => setItemRef(ALL_CASES_KEY, el)}
          {...testIdProps(TestIds.folderAllCases)}
        >
          <span>{t('nav.allCases')}</span>
          <span className="folder-tree-count" title={t('folders.projectTotal')}>
            {projectCaseTotal}
          </span>
        </div>
        {tree.map((node, index) => renderFolder(node, 0, index))}
        <div
          role="treeitem"
          aria-level={1}
          aria-expanded={unfiledOpen}
          aria-selected={false}
          tabIndex={focusedId === UNFILED_KEY ? 0 : -1}
          className="folder-tree-node"
          onFocus={(e) => {
            e.stopPropagation()
            setFocusedId(UNFILED_KEY)
          }}
          onClick={(e) => {
            e.stopPropagation()
            setFocusedId(UNFILED_KEY)
            onSelectSuite(null)
          }}
          ref={(el) => setItemRef(UNFILED_KEY, el)}
          {...testIdProps(TestIds.folderUnfiled)}
        >
          <div
            className="folder-tree-folder-line folder-tree-folder"
            style={{ paddingLeft: '0.35rem' }}
            onDragOver={(e) => e.preventDefault()}
            onDrop={(e) => {
              e.preventDefault()
              onDropTarget(null)
            }}
          >
            <span
              className="folder-tree-twistie"
              aria-hidden
              onClick={(e) => {
                e.stopPropagation()
                setFocusedId(UNFILED_KEY)
                toggle(UNFILED_KEY)
              }}
              {...testIdProps(TestIds.folderUnfiledTwistie)}
            >
              {unfiledOpen ? '−' : '+'}
            </span>
            <span
              className="folder-tree-folder-btn"
              {...testIdProps(TestIds.folderUnfiledButton)}
            >
              <span className="folder-tree-folder-name">
                {t('folders.unfiled')}
              </span>
            </span>
          </div>
          {unfiledOpen && renderCases(null, 1)}
        </div>
      </div>
      {suites.length === 0 && (
        <p
          className="muted folder-tree-empty"
          {...testIdProps(TestIds.folderTreeEmpty)}
        >
          {t('folders.empty')}
        </p>
      )}
    </div>
  )
}
