import { useMemo, useState } from 'react'
import type { RequirementFolder } from '../api'
import { useI18n } from '../i18n'
import { TestIds, listItemProps, testIdProps } from '../testing'

type Props = {
  folders: RequirementFolder[]
  projectRequirementTotal: number
  selectedFolderId: string | null
  /** When true, "All" is selected (selectedFolderId is ignored for highlight). */
  showAll: boolean
  /** When true, unfiled filter is active. */
  showUnfiled: boolean
  canManage: boolean
  onSelectAll: () => void
  onSelectUnfiled: () => void
  onSelectFolder: (id: string) => void
  onCreateFolder: (parentId: string | null) => void
  onRenameFolder: (folder: RequirementFolder) => void
  onDeleteFolder: (folder: RequirementFolder) => void
  onMoveFolder: (folderId: string, parentId: string | null) => void
}

type FolderNode = RequirementFolder & { children: FolderNode[] }

function buildTree(folders: RequirementFolder[]): FolderNode[] {
  const map = new Map<string, FolderNode>()
  for (const f of folders) {
    map.set(f.id, { ...f, children: [] })
  }
  const roots: FolderNode[] = []
  for (const f of folders) {
    const node = map.get(f.id)!
    if (f.parent_id && map.has(f.parent_id)) {
      map.get(f.parent_id)!.children.push(node)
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

export function RequirementFolderTree({
  folders,
  projectRequirementTotal,
  selectedFolderId,
  showAll,
  showUnfiled,
  canManage,
  onSelectAll,
  onSelectUnfiled,
  onSelectFolder,
  onCreateFolder,
  onRenameFolder,
  onDeleteFolder,
  onMoveFolder,
}: Props) {
  const { t } = useI18n()
  const tree = useMemo(() => buildTree(folders), [folders])
  const [expanded, setExpanded] = useState<Set<string>>(() => new Set())
  const [dragFolderId, setDragFolderId] = useState<string | null>(null)

  const toggle = (id: string) => {
    setExpanded((prev) => {
      const next = new Set(prev)
      if (next.has(id)) next.delete(id)
      else next.add(id)
      return next
    })
  }

  const onDropTarget = (folderId: string | null) => {
    if (dragFolderId && canManage && folderId !== dragFolderId) {
      onMoveFolder(dragFolderId, folderId)
      setDragFolderId(null)
    }
  }

  const renderFolder = (node: FolderNode, depth: number, index: number) => {
    const open = expanded.has(node.id)
    const recursive = node.requirement_count ?? 0
    const direct = node.direct_requirement_count ?? 0
    const active = !showAll && !showUnfiled && selectedFolderId === node.id
    return (
      <div key={node.id} className="folder-tree-node">
        <div
          className={`folder-tree-folder${active ? ' active' : ''}`}
          style={{ paddingLeft: `${0.35 + depth * 0.9}rem` }}
          draggable={canManage}
          onDragStart={() => setDragFolderId(node.id)}
          onDragEnd={() => setDragFolderId(null)}
          onDragOver={(e) => e.preventDefault()}
          onDrop={(e) => {
            e.preventDefault()
            onDropTarget(node.id)
          }}
          {...listItemProps(TestIds.reqFolderNode, {
            entityId: node.id,
            index,
            depth,
          })}
        >
          <button
            type="button"
            className="folder-tree-twistie"
            aria-expanded={open}
            aria-label={open ? t('folders.collapse') : t('folders.expand')}
            onClick={() => toggle(node.id)}
            {...testIdProps(TestIds.reqFolderNodeTwistie)}
          >
            {open ? '−' : '+'}
          </button>
          <button
            type="button"
            className="folder-tree-folder-btn"
            onClick={() => onSelectFolder(node.id)}
            title={countTooltip(recursive, direct, t)}
            {...testIdProps(TestIds.reqFolderNodeButton)}
          >
            <span className="folder-icon" aria-hidden />
            <span
              className="folder-tree-folder-name"
              {...testIdProps(TestIds.reqFolderNodeName)}
            >
              {node.name}
            </span>
            <span
              className="folder-tree-count"
              title={countTooltip(recursive, direct, t)}
              {...testIdProps(TestIds.reqFolderNodeCount)}
            >
              {recursive}
            </span>
          </button>
          {canManage && (
            <span className="folder-tree-actions">
              <button
                type="button"
                className="icon-btn"
                title={t('folders.addChild')}
                aria-label={t('folders.addChild')}
                onClick={() => onCreateFolder(node.id)}
                {...testIdProps(TestIds.reqFolderNodeAddChild)}
              >
                +
              </button>
              <button
                type="button"
                className="icon-btn"
                title={t('folders.rename')}
                aria-label={t('folders.rename')}
                onClick={() => onRenameFolder(node)}
                {...testIdProps(TestIds.reqFolderNodeRename)}
              >
                ✎
              </button>
              <button
                type="button"
                className="icon-btn danger"
                title={t('folders.delete')}
                aria-label={t('folders.delete')}
                onClick={() => onDeleteFolder(node)}
                {...testIdProps(TestIds.reqFolderNodeDelete)}
              >
                ⌫
              </button>
            </span>
          )}
        </div>
        {open && (
          <div className="folder-tree-children">
            {node.children.map((child, childIndex) =>
              renderFolder(child, depth + 1, childIndex),
            )}
          </div>
        )}
      </div>
    )
  }

  return (
    <div
      className="folder-tree"
      role="region"
      aria-label={t('requirements.folders.panel')}
      {...testIdProps(TestIds.reqFolderTree)}
    >
      <div className="folder-tree-toolbar">
        <span className="folder-tree-title">
          {t('requirements.folders.title')}
        </span>
        {canManage && (
          <button
            type="button"
            className="btn secondary"
            onClick={() => onCreateFolder(null)}
            {...testIdProps(TestIds.reqFolderTreeNewButton)}
          >
            {t('folders.new')}
          </button>
        )}
      </div>
      <button
        type="button"
        className={`folder-tree-root${showAll ? ' active' : ''}`}
        onClick={onSelectAll}
        onDragOver={(e) => e.preventDefault()}
        onDrop={(e) => {
          e.preventDefault()
          onDropTarget(null)
        }}
        {...testIdProps(TestIds.reqFolderAll)}
      >
        <span>{t('requirements.folders.all')}</span>
        <span
          className="folder-tree-count"
          title={t('requirements.folders.projectTotal')}
        >
          {projectRequirementTotal}
        </span>
      </button>
      {tree.map((node, index) => renderFolder(node, 0, index))}
      <button
        type="button"
        className={`folder-tree-root${showUnfiled ? ' active' : ''}`}
        onClick={onSelectUnfiled}
        onDragOver={(e) => e.preventDefault()}
        onDrop={(e) => {
          e.preventDefault()
          onDropTarget(null)
        }}
        style={{ marginTop: '0.25rem' }}
        {...testIdProps(TestIds.reqFolderUnfiled)}
      >
        <span>{t('folders.unfiled')}</span>
      </button>
      {folders.length === 0 && (
        <p
          className="muted folder-tree-empty"
          {...testIdProps(TestIds.reqFolderTreeEmpty)}
        >
          {t('folders.empty')}
        </p>
      )}
    </div>
  )
}
