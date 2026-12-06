import {
  useCallback,
  useDeferredValue,
  useEffect,
  useMemo,
  useRef,
  useState,
  useTransition,
} from 'react'
import { Link, useNavigate, useSearchParams } from 'react-router-dom'
import {
  api,
  isAbortError,
  type CustomField,
  type Suite,
  type TestCase,
} from '../api'
import { useAuth } from '../auth'
import {
  clearLocalConfig,
  defaultConfig,
  extendWithCustomFields,
  gridTemplateFor,
  parseCustomFieldId,
  readLocalConfig,
  reorderColumns,
  sanitizeConfig,
  visibleColumns,
  writeLocalConfig,
  type CaseListColumnsConfig,
  type ResolvedColumn,
} from '../caseListColumns'
import { CaseFolderTree } from '../components/CaseFolderTree'
import { CaseListColumnSettings } from '../components/CaseListColumnSettings'
import { CasesSectionNav } from '../components/CasesSectionNav'
import { CaseStatusIcon } from '../components/CaseStatusIcon'
import {
  FolderDeleteDialog,
  type FolderDeleteStrategy,
} from '../components/FolderDeleteDialog'
import { useToast } from '../components/ToastProvider'
import { VirtualList } from '../components/VirtualList'
import { useConfirmDialog } from '../hooks/useConfirmDialog'
import { useProjectPermissions } from '../hooks/useProjectPermissions'
import { usePromptDialog } from '../hooks/usePromptDialog'
import { useI18n } from '../i18n'
import { enumLabel } from '../i18n/enumLabel'
import { casePath } from '../lib/caseUrls'
import { TestIds, listItemProps, testIdProps } from '../testing'

type Props = {
  projectId: string | null
  suites: Suite[]
  onSuitesChanged: () => void
}

const PAGE_SIZE = 200

const COL_HEADER_TEST_IDS: Record<string, string> = {
  key: TestIds.caseListColKey,
  title: TestIds.caseListColTitle,
  priority: TestIds.caseListColPriority,
  status: TestIds.caseListColStatus,
  automated: TestIds.caseListColAutomated,
  last_run_status: TestIds.caseListColLastRunStatus,
  updated_at: TestIds.caseListColUpdatedAt,
  created_at: TestIds.caseListColCreatedAt,
  folder: TestIds.caseListColFolder,
  tags: TestIds.caseListColTags,
}

function formatCfValue(value: unknown): string {
  if (value == null) return '—'
  if (typeof value === 'boolean') return value ? 'yes' : 'no'
  if (Array.isArray(value)) return value.map(String).join(', ')
  if (typeof value === 'object') return JSON.stringify(value)
  return String(value)
}

function colHeaderTestId(colId: string): string {
  return COL_HEADER_TEST_IDS[colId] ?? TestIds.caseListColCustomField
}

function cfFiltersFromParams(params: URLSearchParams): Record<string, string> {
  const out: Record<string, string> = {}
  for (const [key, value] of params.entries()) {
    if (key.startsWith('cf.') && value !== '') out[key.slice(3)] = value
  }
  return out
}

export function CaseList({ projectId, suites, onSuitesChanged }: Props) {
  const { t, formatNumber, formatDate, locale } = useI18n()
  const { user, status: authStatus } = useAuth()
  const navigate = useNavigate()
  const [searchParams, setSearchParams] = useSearchParams()
  const { can } = useProjectPermissions(projectId)
  const canCreate = can('create_edit_cases')
  const canBulkEdit = can('create_edit_cases')
  const canManageFolders = can('manage_suites')
  const canDeleteCases = can('delete_cases')
  const canLlm = can('llm_assist')
  const canExport = can('export_reports')
  const showCheckbox = canBulkEdit || canLlm || canExport
  const [exporting, setExporting] = useState(false)
  const { confirmAsync, confirmDialog } = useConfirmDialog()
  const { promptAsync, promptDialog } = usePromptDialog()
  const { toast } = useToast()
  const [deleteFolderTarget, setDeleteFolderTarget] = useState<Suite | null>(
    null,
  )
  const [folderBusy, setFolderBusy] = useState(false)

  const patchParams = useCallback(
    (patch: Record<string, string | null>) => {
      setSearchParams((prev) => {
        // Merge live URL so a concurrent navigate() can't drop ?suite= under us.
        const next = new URLSearchParams(prev)
        const live = new URLSearchParams(window.location.search)
        for (const [k, v] of live.entries()) {
          if (!next.has(k)) next.set(k, v)
        }
        for (const [k, v] of Object.entries(patch)) {
          if (v == null || v === '') next.delete(k)
          else next.set(k, v)
        }
        return next
      })
    },
    [setSearchParams],
  )

  const query = searchParams.get('q') ?? ''
  const tag = searchParams.get('tag') ?? ''
  const status = searchParams.get('status') ?? ''
  const automatedFilter = searchParams.get('automated') ?? ''
  const directOnly =
    searchParams.get('direct_only') === '1' ||
    searchParams.get('direct_only') === 'true'
  const urlSort = searchParams.get('sort')
  const urlOrder = searchParams.get('order')
  const cfFilters = useMemo(
    () => cfFiltersFromParams(searchParams),
    [searchParams],
  )
  const activeSuiteId = searchParams.get('suite')

  const exportSelected = async () => {
    if (!projectId || selected.size === 0) return
    setExporting(true)
    try {
      await api.exportCases(projectId, {
        case_ids: [...selected],
        results: 5,
        locale,
      })
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setExporting(false)
    }
  }

  const exportOne = async (caseId: string) => {
    if (!projectId) return
    setExporting(true)
    try {
      await api.downloadCasePdf(projectId, caseId, { results: 5, locale })
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setExporting(false)
    }
  }

  const [cases, setCases] = useState<TestCase[]>([])
  const [total, setTotal] = useState(0)
  const [projectCaseTotal, setProjectCaseTotal] = useState(0)
  const [offset, setOffset] = useState(0)
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [selected, setSelected] = useState<Set<string>>(new Set())
  const [pending, startTransition] = useTransition()
  const deferredQuery = useDeferredValue(query)
  const [newTitle, setNewTitle] = useState('')
  const [creating, setCreating] = useState(false)
  const [treeReloadToken, setTreeReloadToken] = useState(0)
  const [treeDrawerOpen, setTreeDrawerOpen] = useState(false)
  const [customFields, setCustomFields] = useState<CustomField[]>([])
  const [columnConfig, setColumnConfig] =
    useState<CaseListColumnsConfig>(defaultConfig)
  /** Gate list fetches until column prefs settle (avoids duplicate limit=200). */
  const [listReady, setListReady] = useState(false)
  /** Prefs fallback when URL has no sort/order (URL wins when present). */
  const [prefSort, setPrefSort] = useState<string>('default')
  const [prefOrder, setPrefOrder] = useState<'asc' | 'desc'>('asc')
  const sort = urlSort ?? prefSort
  const order: 'asc' | 'desc' =
    urlOrder === 'asc' || urlOrder === 'desc' ? urlOrder : prefOrder
  const [dragColId, setDragColId] = useState<string | null>(null)
  const [bulkFieldId, setBulkFieldId] = useState('')
  const [bulkFieldValue, setBulkFieldValue] = useState('')

  const filterFields = useMemo(
    () => customFields.filter((f) => f.show_in_filters),
    [customFields],
  )

  const cfQuery = useMemo(() => {
    const out: Record<string, unknown> = {}
    for (const [fieldId, raw] of Object.entries(cfFilters)) {
      if (!raw.trim()) continue
      const field = customFields.find((f) => f.id === fieldId)
      if (!field) continue
      if (field.field_type === 'checkbox') {
        out[fieldId] = raw === 'true'
      } else if (field.field_type === 'number') {
        const n = Number(raw)
        if (Number.isFinite(n)) out[fieldId] = n
      } else {
        out[fieldId] = raw
      }
    }
    return out
  }, [cfFilters, customFields])

  const registry = useMemo(
    () =>
      extendWithCustomFields(
        customFields.map((f) => ({
          id: f.id,
          name: f.name,
          field_type: f.field_type,
        })),
      ),
    [customFields],
  )

  const visibleCols = useMemo(
    () => visibleColumns(columnConfig, registry),
    [columnConfig, registry],
  )

  const gridTemplate = useMemo(() => {
    const base = gridTemplateFor(visibleCols, showCheckbox)
    return canExport ? `${base} 3.5rem` : base
  }, [visibleCols, showCheckbox, canExport])

  /**
   * Always request every project custom-field value. Column show/hide/reorder
   * must not change list query params (avoids duplicate limit=200 refetch).
   * Sorted join keeps the dependency referentially stable.
   */
  const cfIdsKey = useMemo(
    () =>
      customFields
        .map((f) => f.id)
        .slice()
        .sort()
        .join(','),
    [customFields],
  )

  const listParams = useCallback(
    (pageOffset: number) => ({
      suiteId: activeSuiteId,
      directOnly: activeSuiteId != null && directOnly ? true : undefined,
      q: deferredQuery || undefined,
      tag: tag || undefined,
      status: status || undefined,
      automated:
        automatedFilter === 'true'
          ? true
          : automatedFilter === 'false'
            ? false
            : undefined,
      sort: sort !== 'default' ? sort : undefined,
      order: sort !== 'default' ? order : undefined,
      cfIds: cfIdsKey ? cfIdsKey.split(',') : undefined,
      cf: Object.keys(cfQuery).length ? cfQuery : undefined,
      limit: PAGE_SIZE,
      offset: pageOffset,
    }),
    [
      activeSuiteId,
      directOnly,
      deferredQuery,
      tag,
      status,
      automatedFilter,
      sort,
      order,
      cfIdsKey,
      cfQuery,
    ],
  )

  const persistColumns = useCallback(
    async (next: CaseListColumnsConfig) => {
      if (!projectId) return
      const withSort: CaseListColumnsConfig = {
        ...next,
        sort:
          next.sort !== undefined
            ? next.sort
            : sort !== 'default'
              ? sort
              : null,
        order:
          next.order !== undefined
            ? next.order
            : sort !== 'default'
              ? order
              : null,
      }
      const sanitized = sanitizeConfig(withSort, registry)
      setColumnConfig(sanitized)
      writeLocalConfig(projectId, sanitized)
      if (user) {
        try {
          const saved = await api.putCaseListColumns(projectId, sanitized)
          const again = sanitizeConfig(saved, registry)
          setColumnConfig(again)
          writeLocalConfig(projectId, again)
        } catch {
          /* localStorage already written */
        }
      }
    },
    [projectId, registry, user, sort, order],
  )

  const resetColumns = useCallback(async () => {
    if (!projectId) return
    const defaults = sanitizeConfig(defaultConfig(), registry)
    setColumnConfig(defaults)
    setPrefSort('default')
    setPrefOrder('asc')
    patchParams({ sort: null, order: null })
    clearLocalConfig(projectId)
    if (user) {
      try {
        const saved = await api.resetCaseListColumns(projectId)
        setColumnConfig(sanitizeConfig(saved, registry))
      } catch {
        /* ignore */
      }
    }
  }, [projectId, registry, user, patchParams])

  useEffect(() => {
    if (!treeDrawerOpen) return
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setTreeDrawerOpen(false)
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [treeDrawerOpen])

  // Restore list scroll after returning from case detail (Backspace / back link).
  useEffect(() => {
    const key = 'vulyk.caseListScroll'
    try {
      const raw = sessionStorage.getItem(key)
      if (raw) {
        const y = Number(raw)
        if (!Number.isNaN(y)) {
          requestAnimationFrame(() => window.scrollTo(0, y))
        }
        sessionStorage.removeItem(key)
      }
    } catch {
      /* ignore */
    }
    return () => {
      try {
        sessionStorage.setItem(key, String(window.scrollY))
      } catch {
        /* ignore */
      }
    }
  }, [])

  const selectSuite = (id: string | null) => {
    patchParams({
      suite: id,
      ...(id == null ? { direct_only: null } : {}),
    })
    setTreeDrawerOpen(false)
  }

  const userId = user?.id ?? null

  // Load custom fields + column prefs when project (or signed-in user) changes.
  useEffect(() => {
    if (!projectId) {
      setCustomFields([])
      setColumnConfig(defaultConfig())
      setListReady(false)
      return
    }
    let cancelled = false
    setListReady(false)
    const local = readLocalConfig(projectId)
    // Snapshot URL at load start — prefs must not overwrite a shared ?sort= link.
    const bootParams = new URLSearchParams(window.location.search)
    const urlHasSort = bootParams.has('sort')
    const urlHasOrder = bootParams.has('order')
    api
      .listCustomFields(projectId, 'test_case')
      .then((fields) => {
        if (cancelled) return
        setCustomFields(fields)
        const reg = extendWithCustomFields(
          fields.map((f) => ({
            id: f.id,
            name: f.name,
            field_type: f.field_type,
          })),
        )
        const apply = (cfg: CaseListColumnsConfig) => {
          const sanitized = sanitizeConfig(cfg, reg)
          setColumnConfig(sanitized)
          if (!urlHasSort && sanitized.sort) {
            setPrefSort(sanitized.sort)
          }
          if (
            !urlHasOrder &&
            (sanitized.order === 'asc' || sanitized.order === 'desc')
          ) {
            setPrefOrder(sanitized.order)
          }
          setListReady(true)
        }
        if (userId) {
          api
            .getCaseListColumns(projectId)
            .then((remote) => {
              if (cancelled) return
              apply(
                remote.columns?.length ? remote : (local ?? defaultConfig()),
              )
            })
            .catch(() => {
              if (!cancelled) apply(local ?? defaultConfig())
            })
        } else {
          apply(local ?? defaultConfig())
        }
      })
      .catch(() => {
        if (!cancelled) {
          setCustomFields([])
          setColumnConfig(
            sanitizeConfig(
              local ?? defaultConfig(),
              extendWithCustomFields([]),
            ),
          )
          setListReady(true)
        }
      })
    return () => {
      cancelled = true
    }
  }, [projectId, userId])

  useEffect(() => {
    setOffset(0)
    setSelected(new Set())
  }, [
    projectId,
    activeSuiteId,
    deferredQuery,
    tag,
    status,
    automatedFilter,
    directOnly,
    sort,
    order,
    cfIdsKey,
    cfQuery,
  ])

  useEffect(() => {
    if (activeSuiteId == null && searchParams.has('direct_only')) {
      patchParams({ direct_only: null })
    }
  }, [activeSuiteId, searchParams, patchParams])

  useEffect(() => {
    if (!projectId) {
      setCases([])
      setTotal(0)
      setProjectCaseTotal(0)
      return
    }
    if (!listReady) return
    const ac = new AbortController()
    setLoading(true)
    api
      .listCases(projectId, { ...listParams(offset), signal: ac.signal })
      .then((page) => {
        if (ac.signal.aborted) return
        startTransition(() => {
          setCases((prev) =>
            offset === 0 ? page.items : [...prev, ...page.items],
          )
          setTotal(page.total)
          setError(null)
        })
      })
      .catch((err: Error) => {
        if (ac.signal.aborted || isAbortError(err)) return
        setError(err.message)
      })
      .finally(() => {
        if (!ac.signal.aborted) setLoading(false)
      })
    return () => {
      ac.abort()
    }
  }, [projectId, listParams, offset, listReady])

  useEffect(() => {
    if (!projectId) return
    const ac = new AbortController()
    api
      .listCases(projectId, { limit: 1, offset: 0, signal: ac.signal })
      .then((page) => {
        if (!ac.signal.aborted) setProjectCaseTotal(page.total)
      })
      .catch((err: Error) => {
        if (ac.signal.aborted || isAbortError(err)) return
        /* tree still works without the badge */
      })
    return () => {
      ac.abort()
    }
  }, [projectId, suites, treeReloadToken])

  const toggle = (id: string) => {
    setSelected((prev) => {
      const next = new Set(prev)
      if (next.has(id)) next.delete(id)
      else next.add(id)
      return next
    })
  }

  const visibleIds = useMemo(() => cases.map((c) => c.id), [cases])
  const allVisibleSelected = useMemo(
    () => visibleIds.length > 0 && visibleIds.every((id) => selected.has(id)),
    [visibleIds, selected],
  )
  const someVisibleSelected = useMemo(
    () => visibleIds.some((id) => selected.has(id)),
    [visibleIds, selected],
  )
  const allMatchingSelected =
    total > 0 && selected.size >= total && allVisibleSelected
  const showSelectMatching =
    showCheckbox &&
    cases.length > 0 &&
    cases.length < total &&
    allVisibleSelected &&
    !allMatchingSelected

  const selectAllRef = useRef<HTMLInputElement>(null)
  useEffect(() => {
    const el = selectAllRef.current
    if (!el) return
    el.indeterminate = someVisibleSelected && !allVisibleSelected
  }, [someVisibleSelected, allVisibleSelected])

  const toggleSelectVisible = () => {
    if (allVisibleSelected) {
      setSelected(new Set())
      return
    }
    setSelected(new Set(visibleIds))
  }

  const selectAllMatching = async () => {
    if (!projectId || total === 0) return
    try {
      const ids: string[] = []
      let pageOffset = 0
      while (pageOffset < total) {
        const page = await api.listCases(projectId, listParams(pageOffset))
        for (const item of page.items) ids.push(item.id)
        if (page.items.length === 0) break
        pageOffset += page.items.length
        if (ids.length >= page.total) break
      }
      setSelected(new Set(ids))
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const bumpTree = () => setTreeReloadToken((n) => n + 1)

  const reloadList = async (opts?: { suiteId?: string | null }) => {
    if (!projectId) return
    // Optional suiteId override: after deleting the selected folder, React
    // state may still hold the old id until the next render.
    const sid = opts && 'suiteId' in opts ? opts.suiteId : activeSuiteId
    const page = await api.listCases(projectId, {
      ...listParams(0),
      suiteId: sid,
      directOnly: sid != null && directOnly ? true : undefined,
    })
    setOffset(0)
    setCases(page.items)
    setTotal(page.total)
    const all = await api.listCases(projectId, { limit: 1, offset: 0 })
    setProjectCaseTotal(all.total)
    bumpTree()
  }

  const toggleSort = (colId: string) => {
    const def = registry.find((c) => c.id === colId)
    if (!def?.sortable) return
    const nextSort = colId
    const nextOrder =
      sort === colId ? (order === 'asc' ? 'desc' : 'asc') : 'asc'
    setPrefSort(nextSort)
    setPrefOrder(nextOrder)
    patchParams({ sort: nextSort, order: nextOrder })
    void persistColumns({
      ...columnConfig,
      sort: nextSort,
      order: nextOrder,
    })
  }

  const setCfFilter = (fieldId: string, value: string) => {
    patchParams({ [`cf.${fieldId}`]: value || null })
  }

  const createCase = async () => {
    if (!projectId || !newTitle.trim()) return
    setCreating(true)
    try {
      await api.createCase(projectId, {
        title: newTitle.trim(),
        suite_id: activeSuiteId,
        status: 'ready',
        priority: 'medium',
        steps: [
          {
            action: t('cases.defaultStepAction'),
            expected_result: t('cases.defaultStepExpected'),
          },
        ],
      })
      setNewTitle('')
      await reloadList()
      onSuitesChanged()
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setCreating(false)
    }
  }

  const bulkStatus = async (nextStatus: string) => {
    if (!projectId || selected.size === 0) return
    const count = selected.size
    const caseIds = [...selected]
    const previousByStatus = new Map<string, string[]>()
    for (const id of caseIds) {
      const prev = cases.find((c) => c.id === id)?.status ?? 'draft'
      const group = previousByStatus.get(prev) ?? []
      group.push(id)
      previousByStatus.set(prev, group)
    }
    const statusLabel = enumLabel(t, 'status', nextStatus)
    const destructive = nextStatus === 'deprecated'
    const ok = await confirmAsync({
      title: destructive ? t('cases.deprecate') : t('cases.markReady'),
      message: destructive
        ? t('cases.bulkConfirmStatusPreview', {
            count,
            status: statusLabel,
          })
        : t('cases.bulkConfirmStatus', { count, status: statusLabel }),
      confirmLabel: destructive ? t('cases.deprecate') : t('cases.markReady'),
      variant: destructive ? 'danger' : 'default',
    })
    if (!ok) return
    try {
      const res = await api.bulkCases(projectId, {
        action: 'set_status',
        case_ids: caseIds,
        status: nextStatus,
      })
      const pid = projectId
      toast(t('cases.bulkUpdated', { count: res.affected }), {
        actionLabel: t('common.undo'),
        durationMs: 8000,
        onAction: () => {
          void (async () => {
            try {
              let restored = 0
              for (const [status, ids] of previousByStatus) {
                const undoRes = await api.bulkCases(pid, {
                  action: 'set_status',
                  case_ids: ids,
                  status,
                })
                restored += undoRes.affected
              }
              toast(t('cases.bulkUndone', { count: restored }))
              await reloadList()
            } catch (err) {
              setError(err instanceof Error ? err.message : String(err))
            }
          })()
        },
      })
      setSelected(new Set())
      await reloadList()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const bulkCustomField = async () => {
    if (!projectId || selected.size === 0 || !bulkFieldId) return
    const field = customFields.find((f) => f.id === bulkFieldId)
    if (!field) return
    let value: unknown = bulkFieldValue
    let valueLabel = bulkFieldValue
    if (field.field_type === 'checkbox') {
      value = bulkFieldValue === 'true'
      valueLabel = bulkFieldValue === 'true' ? t('common.yes') : t('common.no')
    } else if (field.field_type === 'number') {
      value = bulkFieldValue === '' ? null : Number(bulkFieldValue)
    } else if (field.field_type === 'multi_select') {
      value = bulkFieldValue
        .split(',')
        .map((s) => s.trim())
        .filter(Boolean)
    }
    const count = selected.size
    const caseIds = [...selected]
    const fieldId = bulkFieldId
    // Group identical prior values so undo needs few bulk calls.
    const previousByValue = new Map<string, { value: unknown; ids: string[] }>()
    for (const id of caseIds) {
      const row = cases.find((c) => c.id === id)
      const prev =
        row?.custom_fields?.find((cf) => cf.field_id === fieldId)?.value ?? null
      const key = JSON.stringify(prev)
      const group = previousByValue.get(key) ?? { value: prev, ids: [] }
      group.ids.push(id)
      previousByValue.set(key, group)
    }
    const ok = await confirmAsync({
      title: t('cases.bulkApply'),
      message: t('cases.bulkConfirmCustomField', {
        count,
        field: field.name,
        value: valueLabel || '—',
      }),
    })
    if (!ok) return
    try {
      const res = await api.bulkCases(projectId, {
        action: 'set_custom_fields',
        case_ids: caseIds,
        custom_field_values: [{ field_id: fieldId, value }],
      })
      const pid = projectId
      toast(t('cases.bulkUpdated', { count: res.affected }), {
        actionLabel: t('common.undo'),
        durationMs: 8000,
        onAction: () => {
          void (async () => {
            try {
              let restored = 0
              for (const {
                value: prevValue,
                ids,
              } of previousByValue.values()) {
                const undoRes = await api.bulkCases(pid, {
                  action: 'set_custom_fields',
                  case_ids: ids,
                  custom_field_values: [
                    { field_id: fieldId, value: prevValue },
                  ],
                })
                restored += undoRes.affected
              }
              toast(t('cases.bulkUndone', { count: restored }))
              await reloadList()
            } catch (err) {
              setError(err instanceof Error ? err.message : String(err))
            }
          })()
        },
      })
      setSelected(new Set())
      setBulkFieldValue('')
      await reloadList()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const onCreateFolder = async (parentId: string | null) => {
    if (!projectId || !canManageFolders) return
    const name = await promptAsync({
      title: t('folders.new'),
      label: t('folders.promptName'),
      inputTestId: TestIds.folderCreateDialogInput,
    })
    if (!name?.trim()) return
    try {
      await api.createSuite(projectId, {
        name: name.trim(),
        parent_id: parentId,
        sort_order: suites.filter((s) => s.parent_id === parentId).length,
      })
      onSuitesChanged()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const onRenameFolder = async (suite: Suite) => {
    if (!projectId || !canManageFolders) return
    const name = await promptAsync({
      title: t('folders.rename'),
      label: t('folders.promptRename'),
      initialValue: suite.name,
      inputTestId: TestIds.folderRenameDialogInput,
    })
    if (!name?.trim() || name.trim() === suite.name) return
    try {
      await api.updateSuite(projectId, suite.id, { name: name.trim() })
      onSuitesChanged()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const performDeleteFolder = async (
    suite: Suite,
    onNonempty: FolderDeleteStrategy,
  ) => {
    if (!projectId) return
    setFolderBusy(true)
    try {
      await api.deleteSuite(projectId, suite.id, onNonempty)
      const clearingSelection = activeSuiteId === suite.id
      if (clearingSelection) selectSuite(null)
      onSuitesChanged()
      await reloadList(clearingSelection ? { suiteId: null } : undefined)
      setDeleteFolderTarget(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setFolderBusy(false)
    }
  }

  const onDeleteFolder = async (suite: Suite) => {
    if (!projectId || !canManageFolders) return
    const hasContent =
      (suite.case_count ?? 0) > 0 ||
      (suite.direct_case_count ?? 0) > 0 ||
      suites.some((s) => s.parent_id === suite.id)
    if (hasContent) {
      setDeleteFolderTarget(suite)
      return
    }
    const ok = await confirmAsync({
      title: t('folders.delete'),
      message: t('folders.deleteEmpty'),
      confirmLabel: t('common.delete'),
      variant: 'danger',
    })
    if (!ok) return
    await performDeleteFolder(suite, 'move_to_parent')
  }

  const onMoveCase = async (caseId: string, nextSuiteId: string | null) => {
    if (!projectId || !canBulkEdit) return
    try {
      await api.bulkCases(projectId, {
        action: 'move_suite',
        case_ids: [caseId],
        suite_id: nextSuiteId,
        clear_suite: nextSuiteId == null,
      })
      onSuitesChanged()
      await reloadList()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const onMoveFolder = async (folderId: string, parentId: string | null) => {
    if (!projectId || !canManageFolders) return
    try {
      await api.updateSuite(projectId, folderId, {
        parent_id: parentId ?? undefined,
        clear_parent: parentId == null,
      })
      onSuitesChanged()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const columnLabel = (col: ResolvedColumn) =>
    col.label ?? (col.labelKey ? t(col.labelKey) : col.id)

  const renderCell = (col: ResolvedColumn, c: TestCase) => {
    switch (col.id) {
      case 'key':
        return (
          <Link to={casePath(c.key)} {...testIdProps(TestIds.caseRowKey)}>
            <span className="badge">{c.key}</span>
          </Link>
        )
      case 'title':
        return (
          <Link to={casePath(c.key)} {...testIdProps(TestIds.caseRowTitle)}>
            {c.title}
          </Link>
        )
      case 'priority':
        return (
          <span
            className={`priority-label priority-${c.priority}`}
            {...testIdProps(TestIds.caseRowPriority)}
          >
            <span
              className={`priority-bar inline priority-${c.priority}`}
              aria-hidden
            />
            {enumLabel(t, 'priority', c.priority)}
          </span>
        )
      case 'status':
        return (
          <span
            className={`status-pill status-${c.status}`}
            {...testIdProps(TestIds.caseRowStatus)}
          >
            <CaseStatusIcon status={c.status} />
            {enumLabel(t, 'status', c.status)}
          </span>
        )
      case 'automated':
        return (
          <span {...testIdProps(TestIds.caseRowAutomated)}>
            {c.automated ? t('cases.automatedYes') : t('cases.automatedNo')}
          </span>
        )
      case 'last_run_status':
        return (
          <span {...testIdProps(TestIds.caseRowLastRunStatus)}>
            {c.last_run_status
              ? enumLabel(t, 'status', c.last_run_status)
              : t('cases.lastRunNone')}
          </span>
        )
      case 'updated_at':
        return (
          <span {...testIdProps(TestIds.caseRowUpdatedAt)}>
            {formatDate(c.updated_at)}
          </span>
        )
      case 'created_at':
        return (
          <span {...testIdProps(TestIds.caseRowCreatedAt)}>
            {formatDate(c.created_at)}
          </span>
        )
      case 'folder':
        return (
          <span {...testIdProps(TestIds.caseRowFolder)}>
            {c.folder_name || t('cases.unfiled')}
          </span>
        )
      case 'tags':
        return (
          <span
            className="case-tags-cell"
            {...testIdProps(TestIds.caseRowTags)}
          >
            {(c.tag_names ?? []).join(', ') || '—'}
          </span>
        )
      default: {
        const fieldId = parseCustomFieldId(col.id)
        if (!fieldId) {
          return <span {...testIdProps(TestIds.caseRowCustomField)}>—</span>
        }
        const cf = (c.custom_fields ?? []).find((f) => f.field_id === fieldId)
        return (
          <span
            {...listItemProps(TestIds.caseRowCustomField, {
              entityId: fieldId,
              entityKey: col.id,
              index: 0,
            })}
          >
            {formatCfValue(cf?.value)}
          </span>
        )
      }
    }
  }

  if (!projectId) {
    // Never show the "create a project via the API" empty state while signed out
    // (e.g. during a 401→login redirect). Auth-required installs land on Login instead.
    if (authStatus?.auth_required && !authStatus.authenticated) {
      return (
        <p className="muted" style={{ margin: '2rem' }}>
          {t('common.loading')}
        </p>
      )
    }
    return <div className="empty">{t('cases.noProjectsHint')}</div>
  }

  return (
    <div
      className={`case-browser case-browser-split${treeDrawerOpen ? ' tree-drawer-open' : ''}`}
    >
      {treeDrawerOpen && (
        <button
          type="button"
          className="case-tree-backdrop"
          aria-label={t('nav.close')}
          onClick={() => setTreeDrawerOpen(false)}
          {...testIdProps(TestIds.caseListFoldersBackdrop)}
        />
      )}
      <aside
        className="case-tree-panel"
        id="case-folder-drawer"
        aria-hidden={false}
        {...testIdProps(TestIds.caseListFoldersDrawer)}
      >
        <div className="case-tree-drawer-header">
          <span className="folder-tree-title">{t('folders.title')}</span>
          <button
            type="button"
            className="btn secondary case-tree-drawer-close"
            onClick={() => setTreeDrawerOpen(false)}
            {...testIdProps(TestIds.caseListFoldersDrawerClose)}
          >
            {t('nav.close')}
          </button>
        </div>
        <CaseFolderTree
          projectId={projectId}
          suites={suites}
          projectCaseTotal={projectCaseTotal}
          selectedSuiteId={activeSuiteId}
          canManage={canManageFolders}
          canEditCases={canBulkEdit}
          onSelectSuite={selectSuite}
          onCreateFolder={(id) => void onCreateFolder(id)}
          onRenameFolder={(s) => void onRenameFolder(s)}
          onDeleteFolder={(s) => void onDeleteFolder(s)}
          onMoveCase={(id, sid) => void onMoveCase(id, sid)}
          onMoveFolder={(id, pid) => void onMoveFolder(id, pid)}
          reloadToken={treeReloadToken}
        />
      </aside>

      <div className="case-list-panel" {...testIdProps(TestIds.caseListPanel)}>
        <CasesSectionNav
          showLibraries={can('create_edit_cases') || can('view_project')}
        />
        <div className="toolbar folders-drawer-bar">
          <button
            type="button"
            className="btn secondary folders-drawer-toggle"
            aria-expanded={treeDrawerOpen}
            aria-controls="case-folder-drawer"
            onClick={() => setTreeDrawerOpen(true)}
            {...testIdProps(TestIds.caseListFoldersToggle)}
          >
            {t('folders.title')}
          </button>
        </div>
        {canCreate && (
          <div className="toolbar create-case-bar">
            <input
              className="search-input"
              placeholder={t('cases.newTitle')}
              value={newTitle}
              onChange={(e) => setNewTitle(e.target.value)}
              aria-label={t('cases.newTitle')}
              onKeyDown={(e) => {
                if (e.key === 'Enter') void createCase()
              }}
              {...testIdProps(TestIds.caseListNewTitleInput)}
            />
            <button
              type="button"
              className="btn"
              disabled={creating || !newTitle.trim()}
              onClick={() => void createCase()}
              {...testIdProps(TestIds.caseListNewCaseButton)}
            >
              {creating ? t('cases.creating') : t('cases.create')}
            </button>
          </div>
        )}
        <div className="toolbar">
          <input
            className="search-input"
            placeholder={t('cases.search')}
            value={query}
            onChange={(e) => patchParams({ q: e.target.value || null })}
            aria-label={t('cases.search')}
            {...testIdProps(TestIds.caseListSearchInput)}
          />
          <input
            className="filter-input"
            placeholder={t('cases.tag')}
            value={tag}
            onChange={(e) => patchParams({ tag: e.target.value || null })}
            {...testIdProps(TestIds.caseListTagInput)}
          />
          <select
            className="filter-input"
            value={status}
            onChange={(e) => patchParams({ status: e.target.value || null })}
            aria-label={t('cases.statusFilter')}
            {...testIdProps(TestIds.caseListStatusFilter)}
          >
            <option value="">{t('cases.allStatuses')}</option>
            <option value="draft">{t('status.draft')}</option>
            <option value="ready">{t('status.ready')}</option>
            <option value="deprecated">{t('status.deprecated')}</option>
          </select>
          <select
            className="filter-input"
            value={automatedFilter}
            onChange={(e) => patchParams({ automated: e.target.value || null })}
            aria-label={t('cases.automatedFilter')}
            {...testIdProps(TestIds.caseListAutomatedFilter)}
          >
            <option value="">{t('cases.allAutomated')}</option>
            <option value="true">{t('cases.automatedYes')}</option>
            <option value="false">{t('cases.automatedNo')}</option>
          </select>
          {filterFields.map((f, index) =>
            f.field_type === 'checkbox' ? (
              <select
                key={f.id}
                className="filter-input"
                value={cfFilters[f.id] ?? ''}
                onChange={(e) => setCfFilter(f.id, e.target.value)}
                aria-label={f.name}
                {...listItemProps(TestIds.caseListCustomFieldFilter, {
                  entityId: f.id,
                  index,
                })}
              >
                <option value="">{f.name}</option>
                <option value="true">{t('common.yes')}</option>
                <option value="false">{t('common.no')}</option>
              </select>
            ) : f.field_type === 'dropdown' && Array.isArray(f.options) ? (
              <select
                key={f.id}
                className="filter-input"
                value={cfFilters[f.id] ?? ''}
                onChange={(e) => setCfFilter(f.id, e.target.value)}
                aria-label={f.name}
                {...listItemProps(TestIds.caseListCustomFieldFilter, {
                  entityId: f.id,
                  index,
                })}
              >
                <option value="">{f.name}</option>
                {(f.options as { label?: string; value?: string }[]).map(
                  (o, i) => {
                    const val = String(o.value ?? o.label ?? '')
                    return (
                      <option key={`${val}-${i}`} value={val}>
                        {o.label ?? val}
                      </option>
                    )
                  },
                )}
              </select>
            ) : (
              <input
                key={f.id}
                className="filter-input"
                placeholder={f.name}
                value={cfFilters[f.id] ?? ''}
                onChange={(e) => setCfFilter(f.id, e.target.value)}
                aria-label={f.name}
                {...listItemProps(TestIds.caseListCustomFieldFilter, {
                  entityId: f.id,
                  index,
                })}
              />
            ),
          )}
          {activeSuiteId != null && (
            <label className="direct-only-toggle">
              <input
                type="checkbox"
                checked={directOnly}
                onChange={(e) =>
                  patchParams({
                    direct_only: e.target.checked ? '1' : null,
                  })
                }
                {...testIdProps(TestIds.caseListDirectOnlyCheckbox)}
              />
              {t('folders.directOnly')}
            </label>
          )}
          <CaseListColumnSettings
            config={columnConfig}
            registry={registry}
            onChange={(next) => void persistColumns(next)}
            onReset={() => void resetColumns()}
          />
          <span className="muted" {...testIdProps(TestIds.caseListCount)}>
            {cases.length < total
              ? t('cases.showingLoaded', {
                  loaded: formatNumber(cases.length),
                  total: formatNumber(total),
                })
              : `${formatNumber(total)} ${t('cases.count', { count: total })}`}
            {pending || loading ? ` · ${t('common.loading')}` : ''}
          </span>
        </div>

        {showSelectMatching && (
          <div
            className="notice"
            role="status"
            {...testIdProps(TestIds.caseListSelectMatchingBanner)}
          >
            <span>
              {t('cases.selectVisibleSelected', {
                visible: formatNumber(cases.length),
                total: formatNumber(total),
              })}
            </span>{' '}
            <button
              type="button"
              className="linkish"
              onClick={() => void selectAllMatching()}
              {...testIdProps(TestIds.caseListSelectAllMatching)}
            >
              {t('cases.selectAllMatching', { total: formatNumber(total) })}
            </button>
          </div>
        )}

        {(canBulkEdit || canLlm || canExport) && selected.size > 0 && (
          <div className="bulk-bar" {...testIdProps(TestIds.caseListBulkBar)}>
            <span>
              {selected.size} {t('cases.selected')}
            </span>
            {canBulkEdit && (
              <>
                <button
                  type="button"
                  className="btn secondary"
                  onClick={() => void bulkStatus('ready')}
                  {...testIdProps(TestIds.caseListMarkReadyButton)}
                >
                  {t('cases.markReady')}
                </button>
                <button
                  type="button"
                  className="btn secondary"
                  onClick={() => void bulkStatus('deprecated')}
                  {...testIdProps(TestIds.caseListDeprecateButton)}
                >
                  {t('cases.deprecate')}
                </button>
                {customFields.length > 0 && (
                  <>
                    <select
                      className="filter-input"
                      value={bulkFieldId}
                      onChange={(e) => {
                        const id = e.target.value
                        setBulkFieldId(id)
                        const ft = customFields.find(
                          (f) => f.id === id,
                        )?.field_type
                        setBulkFieldValue(ft === 'checkbox' ? 'true' : '')
                      }}
                      aria-label={t('cases.bulkCustomField')}
                      {...testIdProps(TestIds.caseListBulkCustomFieldSelect)}
                    >
                      <option value="">{t('cases.bulkCustomField')}</option>
                      {customFields.map((f) => (
                        <option key={f.id} value={f.id}>
                          {f.name}
                        </option>
                      ))}
                    </select>
                    {bulkFieldId &&
                      (customFields.find((f) => f.id === bulkFieldId)
                        ?.field_type === 'checkbox' ? (
                        <select
                          className="filter-input"
                          value={bulkFieldValue}
                          onChange={(e) => setBulkFieldValue(e.target.value)}
                          {...testIdProps(TestIds.caseListBulkCustomFieldValue)}
                        >
                          <option value="true">{t('common.yes')}</option>
                          <option value="false">{t('common.no')}</option>
                        </select>
                      ) : (
                        <input
                          className="filter-input"
                          placeholder={t('cases.bulkCustomValue')}
                          value={bulkFieldValue}
                          onChange={(e) => setBulkFieldValue(e.target.value)}
                          {...testIdProps(TestIds.caseListBulkCustomFieldValue)}
                        />
                      ))}
                    {bulkFieldId && (
                      <button
                        type="button"
                        className="btn secondary"
                        onClick={() => void bulkCustomField()}
                        {...testIdProps(
                          TestIds.caseListBulkCustomFieldApplyButton,
                        )}
                      >
                        {t('cases.bulkApply')}
                      </button>
                    )}
                  </>
                )}
              </>
            )}
            {canLlm && (
              <button
                type="button"
                className="btn secondary"
                onClick={() =>
                  navigate(`/generate?cases=${[...selected].join(',')}`)
                }
                {...testIdProps(TestIds.caseListGenerateButton)}
              >
                {t('cases.generateAutomation')}
              </button>
            )}
            {canExport && (
              <button
                type="button"
                className="btn secondary"
                disabled={exporting}
                onClick={() => void exportSelected()}
                {...testIdProps(TestIds.caseListExportPdf)}
              >
                {exporting ? t('cases.exporting') : t('cases.exportPdfBulk')}
              </button>
            )}
            <button
              type="button"
              className="btn secondary"
              onClick={() => setSelected(new Set())}
              {...testIdProps(TestIds.caseListClearSelectionButton)}
            >
              {t('cases.clearSelection')}
            </button>
          </div>
        )}

        {error && (
          <p className="error" {...testIdProps(TestIds.caseListError)}>
            {error}
          </p>
        )}

        {loading && cases.length === 0 ? (
          <div className="empty" {...testIdProps(TestIds.caseListLoading)}>
            {t('common.loading')}
          </div>
        ) : cases.length === 0 ? (
          <div className="empty" {...testIdProps(TestIds.caseListEmpty)}>
            {t('cases.empty')}
          </div>
        ) : (
          <>
            <div {...testIdProps(TestIds.caseListTable)}>
              <VirtualList
                items={cases}
                rowHeight={44}
                height={520}
                className="case-virtual"
                scrollTestId={TestIds.caseListVirtualScroll}
                aria-label={t('cases.listGrid')}
                statusTestId={TestIds.caseListRowStatus}
                rowStatusText={(index, total) =>
                  t('cases.rowStatus', { row: index + 1, total })
                }
                header={
                  <div
                    className="table-head case-list-head"
                    style={{ gridTemplateColumns: gridTemplate }}
                    {...testIdProps(TestIds.caseListHead)}
                  >
                    {showCheckbox ? (
                      <span className="case-list-select-all">
                        <input
                          ref={selectAllRef}
                          type="checkbox"
                          checked={allVisibleSelected}
                          onChange={toggleSelectVisible}
                          aria-label={t('cases.selectAllVisible')}
                          {...testIdProps(TestIds.caseListSelectAll)}
                        />
                      </span>
                    ) : null}
                    {visibleCols.map((col, colIndex) => {
                      const label = columnLabel(col)
                      const sorted = sort === col.id
                      const headerId = colHeaderTestId(col.id)
                      const headerProps =
                        headerId === TestIds.caseListColCustomField
                          ? listItemProps(TestIds.caseListColCustomField, {
                              entityId: parseCustomFieldId(col.id) ?? col.id,
                              entityKey: col.id,
                              index: colIndex,
                            })
                          : testIdProps(headerId)
                      return (
                        <div
                          key={col.id}
                          className={`case-col-head${sorted ? ' is-sorted' : ''}`}
                          draggable
                          onDragStart={() => setDragColId(col.id)}
                          onDragOver={(e) => e.preventDefault()}
                          onDrop={() => {
                            if (dragColId) {
                              void persistColumns(
                                reorderColumns(columnConfig, dragColId, col.id),
                              )
                            }
                            setDragColId(null)
                          }}
                          onDragEnd={() => setDragColId(null)}
                          {...headerProps}
                        >
                          {col.sortable ? (
                            <button
                              type="button"
                              className="case-col-sort"
                              onClick={() => toggleSort(col.id)}
                              aria-label={t('cases.sortBy', {
                                column: label,
                              })}
                              {...listItemProps(TestIds.caseListColSort, {
                                entityId: parseCustomFieldId(col.id) ?? col.id,
                                entityKey: col.id,
                                index: colIndex,
                              })}
                            >
                              {label}
                              {sorted ? (order === 'asc' ? ' ↑' : ' ↓') : ''}
                            </button>
                          ) : (
                            <span>{label}</span>
                          )}
                        </div>
                      )
                    })}
                    {canExport ? <span /> : null}
                  </div>
                }
                renderRow={(c, index) => (
                  <div
                    className="table-row case-list-row"
                    style={{ gridTemplateColumns: gridTemplate }}
                    {...listItemProps(TestIds.caseRow, {
                      entityId: c.id,
                      entityKey: c.key,
                      index,
                    })}
                  >
                    {showCheckbox ? (
                      <input
                        type="checkbox"
                        checked={selected.has(c.id)}
                        onChange={() => toggle(c.id)}
                        aria-label={t('cases.selectRow', { key: c.key })}
                        {...testIdProps(TestIds.caseRowCheckbox)}
                      />
                    ) : null}
                    {visibleCols.map((col) => (
                      <div
                        key={col.id}
                        className={`case-col case-col-${col.id}`}
                      >
                        {renderCell(col, c)}
                      </div>
                    ))}
                    {canExport ? (
                      <button
                        type="button"
                        className="btn secondary btn-compact"
                        disabled={exporting}
                        aria-label={`${t('cases.exportPdf')} ${c.key}`}
                        onClick={() => void exportOne(c.id)}
                        {...listItemProps(TestIds.caseRowExportPdf, {
                          entityId: c.id,
                          entityKey: c.key,
                          index,
                        })}
                      >
                        PDF
                      </button>
                    ) : null}
                  </div>
                )}
              />
            </div>
            {cases.length < total && (
              <div className="pager">
                <button
                  type="button"
                  className="btn secondary"
                  disabled={loading}
                  onClick={() => setOffset(cases.length)}
                  {...testIdProps(TestIds.caseListLoadMoreButton)}
                >
                  {t('cases.loadMore')} ({formatNumber(cases.length)} /{' '}
                  {formatNumber(total)})
                </button>
                {/* Cases route does not sync offset into the URL. */}
                <p
                  className="muted pager-link-note"
                  {...testIdProps(TestIds.caseListLinkFirstPageOnly)}
                >
                  {t('cases.linkFirstPageOnly')}
                </p>
              </div>
            )}
          </>
        )}
      </div>
      {confirmDialog}
      {promptDialog}
      <FolderDeleteDialog
        open={deleteFolderTarget != null}
        folderName={deleteFolderTarget?.name ?? ''}
        caseCount={
          deleteFolderTarget
            ? (deleteFolderTarget.case_count ??
              deleteFolderTarget.direct_case_count ??
              0)
            : 0
        }
        childFolderCount={
          deleteFolderTarget
            ? suites.filter((s) => s.parent_id === deleteFolderTarget.id).length
            : 0
        }
        canDeleteCases={canDeleteCases}
        busy={folderBusy}
        onCancel={() => setDeleteFolderTarget(null)}
        onConfirm={(strategy) => {
          if (deleteFolderTarget && strategy !== 'delete_requirements') {
            void performDeleteFolder(deleteFolderTarget, strategy)
          }
        }}
      />
    </div>
  )
}
