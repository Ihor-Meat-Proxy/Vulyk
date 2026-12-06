import {
  useCallback,
  useEffect,
  useMemo,
  useState,
  type FormEvent,
} from 'react'
import {
  api,
  type CustomField,
  type Requirement,
  type RequirementFolder,
} from '../api'
import { CustomFieldInput } from '../components/CustomFieldInput'
import {
  FolderDeleteDialog,
  type RequirementFolderDeleteStrategy,
} from '../components/FolderDeleteDialog'
import { RequirementFolderTree } from '../components/RequirementFolderTree'
import { useConfirmDialog } from '../hooks/useConfirmDialog'
import { useProjectPermissions } from '../hooks/useProjectPermissions'
import { usePromptDialog } from '../hooks/usePromptDialog'
import { TestIds, listChildProps, listItemProps, testIdProps } from '../testing'
import { useI18n } from '../i18n'

type Props = {
  projectId: string | null
}

type FolderFilter =
  { mode: 'all' } | { mode: 'unfiled' } | { mode: 'folder'; folderId: string }

function collectDescendantIds(
  folders: RequirementFolder[],
  rootId: string,
): Set<string> {
  const children = new Map<string, string[]>()
  for (const f of folders) {
    if (!f.parent_id) continue
    const list = children.get(f.parent_id) ?? []
    list.push(f.id)
    children.set(f.parent_id, list)
  }
  const out = new Set<string>([rootId])
  const stack = [rootId]
  while (stack.length) {
    const id = stack.pop()!
    for (const child of children.get(id) ?? []) {
      if (!out.has(child)) {
        out.add(child)
        stack.push(child)
      }
    }
  }
  return out
}

export function RequirementsPage({ projectId }: Props) {
  const { t } = useI18n()
  const { can } = useProjectPermissions(projectId)
  const canManage = can('manage_requirements')
  const [items, setItems] = useState<Requirement[]>([])
  const [folders, setFolders] = useState<RequirementFolder[]>([])
  const [fields, setFields] = useState<CustomField[]>([])
  const [title, setTitle] = useState('')
  const [error, setError] = useState<string | null>(null)
  const [loading, setLoading] = useState(false)
  const [selectedId, setSelectedId] = useState<string | null>(null)
  const [selected, setSelected] = useState<Requirement | null>(null)
  const [fieldValues, setFieldValues] = useState<Record<string, unknown>>({})
  const [savingCf, setSavingCf] = useState(false)
  const [filter, setFilter] = useState<FolderFilter>({ mode: 'all' })
  const [treeDrawerOpen, setTreeDrawerOpen] = useState(false)
  const [deleteFolderTarget, setDeleteFolderTarget] =
    useState<RequirementFolder | null>(null)
  const [folderBusy, setFolderBusy] = useState(false)
  const { confirmAsync, confirmDialog } = useConfirmDialog()
  const { promptAsync, promptDialog } = usePromptDialog()

  const refresh = useCallback(async () => {
    if (!projectId) {
      setItems([])
      setFolders([])
      setFields([])
      return
    }
    setLoading(true)
    try {
      const [data, defs, folderRows] = await Promise.all([
        api.listRequirements(projectId),
        api.listCustomFields(projectId, 'requirement'),
        api.listRequirementFolders(projectId),
      ])
      setItems(data)
      setFields(defs)
      setFolders(folderRows)
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setLoading(false)
    }
  }, [projectId])

  useEffect(() => {
    void refresh()
  }, [refresh])

  useEffect(() => {
    setFilter({ mode: 'all' })
    setTreeDrawerOpen(false)
  }, [projectId])

  useEffect(() => {
    if (!projectId || !selectedId) {
      setSelected(null)
      setFieldValues({})
      return
    }
    let cancelled = false
    api
      .getRequirement(projectId, selectedId)
      .then((req) => {
        if (cancelled) return
        setSelected(req)
        const vals: Record<string, unknown> = {}
        for (const cf of req.custom_fields ?? []) {
          vals[cf.field_id] = cf.value ?? null
        }
        setFieldValues(vals)
      })
      .catch((err: Error) => {
        if (!cancelled) setError(err.message)
      })
    return () => {
      cancelled = true
    }
  }, [projectId, selectedId])

  const filteredItems = useMemo(() => {
    if (filter.mode === 'all') return items
    if (filter.mode === 'unfiled') {
      return items.filter((r) => r.folder_id == null)
    }
    const ids = collectDescendantIds(folders, filter.folderId)
    return items.filter((r) => r.folder_id != null && ids.has(r.folder_id))
  }, [items, folders, filter])

  const createFolderId = filter.mode === 'folder' ? filter.folderId : null

  if (!projectId) {
    return <p className="muted">{t('cases.selectProject')}</p>
  }

  const onCreate = async (e: FormEvent) => {
    e.preventDefault()
    if (!title.trim()) return
    try {
      await api.createRequirement(projectId, {
        title: title.trim(),
        folder_id: createFolderId,
      })
      setTitle('')
      await refresh()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const saveCustomFields = async () => {
    if (!selectedId || !canManage) return
    setSavingCf(true)
    try {
      const body = fields.map((f) => ({
        field_id: f.id,
        value:
          fieldValues[f.id] !== undefined
            ? fieldValues[f.id]
            : (f.default_value ?? null),
      }))
      const updated = await api.setRequirementCustomFields(
        projectId,
        selectedId,
        body,
      )
      setSelected(updated)
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setSavingCf(false)
    }
  }

  const onCreateFolder = async (parentId: string | null) => {
    if (!canManage) return
    const name = await promptAsync({
      title: t('folders.new'),
      label: t('folders.promptName'),
      inputTestId: TestIds.folderCreateDialogInput,
    })
    if (!name?.trim()) return
    try {
      await api.createRequirementFolder(projectId, {
        name: name.trim(),
        parent_id: parentId,
        sort_order: folders.filter((f) => f.parent_id === parentId).length,
      })
      await refresh()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const onRenameFolder = async (folder: RequirementFolder) => {
    if (!canManage) return
    const name = await promptAsync({
      title: t('folders.rename'),
      label: t('folders.promptRename'),
      initialValue: folder.name,
      inputTestId: TestIds.folderRenameDialogInput,
    })
    if (!name?.trim() || name.trim() === folder.name) return
    try {
      await api.updateRequirementFolder(projectId, folder.id, {
        name: name.trim(),
      })
      await refresh()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const performDeleteFolder = async (
    folder: RequirementFolder,
    onNonempty: RequirementFolderDeleteStrategy,
  ) => {
    setFolderBusy(true)
    try {
      await api.deleteRequirementFolder(projectId, folder.id, onNonempty)
      if (filter.mode === 'folder' && filter.folderId === folder.id) {
        setFilter({ mode: 'all' })
      }
      setDeleteFolderTarget(null)
      await refresh()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setFolderBusy(false)
    }
  }

  const onDeleteFolder = async (folder: RequirementFolder) => {
    if (!canManage) return
    const hasContent =
      (folder.requirement_count ?? 0) > 0 ||
      (folder.direct_requirement_count ?? 0) > 0 ||
      folders.some((f) => f.parent_id === folder.id)
    if (hasContent) {
      setDeleteFolderTarget(folder)
      return
    }
    const ok = await confirmAsync({
      title: t('folders.delete'),
      message: t('folders.deleteEmpty'),
      confirmLabel: t('common.delete'),
      variant: 'danger',
    })
    if (!ok) return
    await performDeleteFolder(folder, 'move_to_parent')
  }

  const onMoveFolder = async (folderId: string, parentId: string | null) => {
    if (!canManage) return
    try {
      await api.updateRequirementFolder(projectId, folderId, {
        parent_id: parentId ?? undefined,
        clear_parent: parentId == null,
      })
      await refresh()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  return (
    <div
      className={`case-browser case-browser-split${treeDrawerOpen ? ' tree-drawer-open' : ''}`}
      {...testIdProps(TestIds.requirementsPage)}
    >
      {treeDrawerOpen && (
        <button
          type="button"
          className="case-tree-backdrop"
          aria-label={t('nav.close')}
          onClick={() => setTreeDrawerOpen(false)}
          {...testIdProps(TestIds.requirementsFoldersBackdrop)}
        />
      )}
      <aside
        className="case-tree-panel"
        id="requirement-folder-drawer"
        {...testIdProps(TestIds.requirementsFoldersDrawer)}
      >
        <div className="case-tree-drawer-header">
          <span className="folder-tree-title">
            {t('requirements.folders.title')}
          </span>
          <button
            type="button"
            className="btn secondary case-tree-drawer-close"
            onClick={() => setTreeDrawerOpen(false)}
            {...testIdProps(TestIds.requirementsFoldersDrawerClose)}
          >
            {t('nav.close')}
          </button>
        </div>
        <RequirementFolderTree
          folders={folders}
          projectRequirementTotal={items.length}
          selectedFolderId={filter.mode === 'folder' ? filter.folderId : null}
          showAll={filter.mode === 'all'}
          showUnfiled={filter.mode === 'unfiled'}
          canManage={canManage}
          onSelectAll={() => {
            setFilter({ mode: 'all' })
            setTreeDrawerOpen(false)
          }}
          onSelectUnfiled={() => {
            setFilter({ mode: 'unfiled' })
            setTreeDrawerOpen(false)
          }}
          onSelectFolder={(id) => {
            setFilter({ mode: 'folder', folderId: id })
            setTreeDrawerOpen(false)
          }}
          onCreateFolder={(id) => void onCreateFolder(id)}
          onRenameFolder={(f) => void onRenameFolder(f)}
          onDeleteFolder={(f) => void onDeleteFolder(f)}
          onMoveFolder={(id, pid) => void onMoveFolder(id, pid)}
        />
      </aside>

      <div className="case-list-panel">
        <div className="folders-drawer-bar">
          <button
            type="button"
            className="btn secondary folders-drawer-toggle"
            onClick={() => setTreeDrawerOpen(true)}
            {...testIdProps(TestIds.requirementsFoldersToggle)}
          >
            {t('requirements.folders.title')}
          </button>
        </div>

        <h1 {...testIdProps(TestIds.pageHeading)}>{t('nav.requirements')}</h1>
        <p className="muted" style={{ marginTop: 0 }}>
          {t('requirements.help')}
        </p>

        {canManage && (
          <form className="req-form" onSubmit={(e) => void onCreate(e)}>
            <input
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              placeholder={t('a11y.placeholder.newRequirementTitle')}
              aria-label={t('a11y.requirementTitle')}
              {...testIdProps(TestIds.requirementsTitleInput)}
            />
            <button
              type="submit"
              className="btn"
              disabled={!title.trim()}
              {...testIdProps(TestIds.requirementsAddButton)}
            >
              {t('requirements.add')}
            </button>
          </form>
        )}
        {canManage && filter.mode === 'folder' && (
          <p className="muted" style={{ fontSize: '0.85rem' }}>
            {t('requirements.folders.createIntoSelected')}
          </p>
        )}

        {error && (
          <p className="error" {...testIdProps(TestIds.requirementsError)}>
            {error}
          </p>
        )}
        {loading ? (
          <p className="muted" {...testIdProps(TestIds.requirementsLoading)}>
            {t('common.loading')}
          </p>
        ) : filteredItems.length === 0 ? (
          <p className="empty" {...testIdProps(TestIds.requirementsEmpty)}>
            {t('requirements.empty')}
          </p>
        ) : (
          <table className="table" {...testIdProps(TestIds.requirementsList)}>
            <thead>
              <tr>
                <th>{t('requirements.colKey')}</th>
                <th>{t('requirements.colTitle')}</th>
                <th>{t('requirements.colSource')}</th>
              </tr>
            </thead>
            <tbody>
              {filteredItems.map((r, index) => (
                <tr
                  key={r.id}
                  className={selectedId === r.id ? 'selected' : undefined}
                  onClick={() => setSelectedId(r.id)}
                  style={{ cursor: 'pointer' }}
                  {...listItemProps(TestIds.requirementRow, {
                    entityId: r.id,
                    entityKey: r.external_key,
                    index,
                  })}
                >
                  <td {...testIdProps(TestIds.requirementRowKey)}>
                    <span className="badge">{r.external_key ?? '—'}</span>
                  </td>
                  <td {...testIdProps(TestIds.requirementRowTitle)}>
                    {r.url ? (
                      <a
                        href={r.url}
                        target="_blank"
                        rel="noreferrer"
                        {...listChildProps(TestIds.requirementRow, 'link')}
                        onClick={(e) => e.stopPropagation()}
                      >
                        {r.title}
                      </a>
                    ) : (
                      r.title
                    )}
                  </td>
                  <td className="muted">{r.source}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}

        {selected && fields.length > 0 && (
          <section style={{ marginTop: '1.25rem' }}>
            <h3>
              {t('admin.customFields')} — {selected.title}
            </h3>
            <div className="cf-grid">
              {fields.map((cf) => (
                <CustomFieldInput
                  key={cf.id}
                  field={cf}
                  value={
                    fieldValues[cf.id] !== undefined
                      ? fieldValues[cf.id]
                      : (cf.default_value ?? null)
                  }
                  onChange={(next) =>
                    setFieldValues((prev) => ({ ...prev, [cf.id]: next }))
                  }
                  readOnly={!canManage}
                  disabled={savingCf}
                />
              ))}
            </div>
            {canManage && (
              <button
                type="button"
                className="btn"
                style={{ marginTop: '0.75rem' }}
                disabled={savingCf}
                onClick={() => void saveCustomFields()}
                {...testIdProps(TestIds.requirementsCustomFieldsSaveButton)}
              >
                {savingCf ? t('common.loading') : t('common.save')}
              </button>
            )}
          </section>
        )}
      </div>

      {confirmDialog}
      {promptDialog}
      <FolderDeleteDialog
        open={deleteFolderTarget != null}
        folderName={deleteFolderTarget?.name ?? ''}
        caseCount={
          deleteFolderTarget
            ? (deleteFolderTarget.requirement_count ??
              deleteFolderTarget.direct_requirement_count ??
              0)
            : 0
        }
        childFolderCount={
          deleteFolderTarget
            ? folders.filter((f) => f.parent_id === deleteFolderTarget.id)
                .length
            : 0
        }
        canDeleteCases={canManage}
        busy={folderBusy}
        contentKind="requirements"
        onCancel={() => setDeleteFolderTarget(null)}
        onConfirm={(strategy) => {
          if (deleteFolderTarget) {
            void performDeleteFolder(
              deleteFolderTarget,
              strategy === 'delete_requirements'
                ? 'delete_requirements'
                : 'move_to_parent',
            )
          }
        }}
      />
    </div>
  )
}
