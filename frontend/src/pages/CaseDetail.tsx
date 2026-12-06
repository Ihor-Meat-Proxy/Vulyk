import {
  useCallback,
  useEffect,
  useEffectEvent,
  useRef,
  useState,
  type KeyboardEvent as ReactKeyboardEvent,
} from 'react'
import { Link, useBlocker, useNavigate, useParams } from 'react-router-dom'
import {
  ApiError,
  api,
  isAbortError,
  type CaseDatasetBinding,
  type CaseExecutionHistoryPage,
  type CaseResultsPage,
  type FlakyCase,
  type CaseVersionSummary,
  type CustomField,
  type DatasetSummary,
  type Requirement,
  type SharedStepSummary,
  type Suite,
  type TestCase,
  type TestCaseDetail,
} from '../api'
import { useAuth } from '../auth'
import { shouldModEnterAddStep, shouldTabAddStep } from '../caseEditShortcuts'
import { CaseBreadcrumbs } from '../components/CaseBreadcrumbs'
import { CaseKeyBadge } from '../components/CaseKeyBadge'
import { CaseConflictDialog } from '../components/CaseConflictDialog'
import { ConfirmDialog } from '../components/ConfirmDialog'
import { CustomFieldInput } from '../components/CustomFieldInput'
import { Dialog } from '../components/Dialog'
import { SaveAsSharedStepPrompt } from '../components/SaveAsSharedStepPrompt'
import {
  applyConflictChoices,
  conflictDiffs,
  snapshotFromDetail,
  type CaseConflictSnapshot,
  type ConflictChoice,
  type ConflictFieldId,
} from '../lib/caseConflict'
import { StatusBadge } from '../components/StatusBadge'
import { useToast } from '../components/ToastProvider'
import { useBackspaceNavigate } from '../hooks/useBackspaceNavigate'
import { useCaseEditorSaveShortcut } from '../hooks/useCaseEditorSaveShortcut'
import { useConfirmDialog } from '../hooks/useConfirmDialog'
import { useProjectPermissions } from '../hooks/useProjectPermissions'
import { useDocumentTitleEntity } from '../documentTitle'
import { useI18n } from '../i18n'
import { enumLabel } from '../i18n/enumLabel'
import {
  draftStepsFromApi,
  emptyDraftStep,
  insertCallToTestStep,
  insertSharedStepLines,
  isSharedStepBlockStart,
  removeCallToTestStep,
  removeSharedStepBlock,
  replaceDraftStepWithShared,
  stepsForApi,
  unlinkSharedStepBlock,
  type DraftStep,
} from '../draftSteps'
import { casePath, isCaseUuid } from '../lib/caseUrls'
import {
  isSaveAsSharedPrefDismissed,
  setSaveAsSharedPrefDismissed,
  sharedStepNameFromAction,
  shouldShowSaveAsSharedPrompt,
} from '../lib/saveAsSharedPreference'
import {
  applyUnlessCancelled,
  createStaleGuard,
  type StaleGuard,
} from '../lib/staleGuard'
import { isApplePlatform, modKeyLabel } from '../platform'
import { cacheCase, getCachedCase } from '../pwa/offlineDb'
import { friendlyErrorMessage } from '../friendlyError'
import { TestIds, listItemProps, testIdProps } from '../testing'
import { formatTimestamp } from '../timezone'

function planTypeLabel(planType: string, t: (key: string) => string): string {
  const key = planType.trim().toLowerCase()
  if (key === 'ci' || key === 'ci run') return t('executions.planTypeCi')
  if (key === 'iteration') return t('executions.planTypeIteration')
  if (key === 'run') return t('executions.planTypeRun')
  return planType
}

type Props = {
  projectId: string | null
  projectName: string
  suites: Suite[]
  onEnsureProject: (projectId: string) => void
  onBackToList: (suiteId: string | null) => void
}

type Tab = 'details' | 'history' | 'executions'

type EditSnapshot = {
  title: string
  description: string
  precondition: string
  automationId: string
  priority: string
  status: string
  tagInput: string
  steps: DraftStep[]
  fieldValues: Record<string, unknown>
}

function snapshotFromState(s: EditSnapshot): string {
  return JSON.stringify(s)
}

function Sparkline({ statuses }: { statuses: string[] }) {
  if (statuses.length === 0) return null
  const w = Math.max(60, statuses.length * 8)
  const h = 22
  return (
    <svg
      className="exec-sparkline"
      width={w}
      height={h}
      viewBox={`0 0 ${w} ${h}`}
      aria-hidden
    >
      {statuses.map((status, i) => {
        const x = i * (w / statuses.length) + 1
        const barW = Math.max(3, w / statuses.length - 2)
        const passed = status.toLowerCase() === 'passed'
        const failed = status.toLowerCase() === 'failed'
        const fill = passed
          ? 'var(--status-passed)'
          : failed
            ? 'var(--status-failed)'
            : 'var(--status-skipped)'
        const barH = passed ? h - 4 : failed ? h - 2 : h * 0.55
        return (
          <rect
            key={`${status}-${i}`}
            x={x}
            y={h - barH}
            width={barW}
            height={barH}
            fill={fill}
            rx={1}
          />
        )
      })}
    </svg>
  )
}

export function CaseDetail({
  projectId,
  projectName,
  suites,
  onEnsureProject,
  onBackToList,
}: Props) {
  const { user, status: authStatus } = useAuth()
  const { t, locale } = useI18n()
  const { confirmAsync, confirmDialog } = useConfirmDialog()
  const navigate = useNavigate()
  const { can } = useProjectPermissions(projectId)
  const canEdit = can('create_edit_cases')
  const canManageReqs = can('manage_requirements')
  const canExport = can('export_reports')
  const { caseId: caseRef } = useParams()
  const [exporting, setExporting] = useState(false)
  const [cloning, setCloning] = useState(false)
  const [detail, setDetail] = useState<TestCaseDetail | null>(null)
  useDocumentTitleEntity(detail?.case.key)
  const [versions, setVersions] = useState<CaseVersionSummary[]>([])
  const [fields, setFields] = useState<CustomField[]>([])
  const [linked, setLinked] = useState<Requirement[]>([])
  const [allReqs, setAllReqs] = useState<Requirement[]>([])
  const [linkId, setLinkId] = useState('')
  const [error, setError] = useState<string | null>(null)
  const [deleted, setDeleted] = useState(false)
  const [offlineNotice, setOfflineNotice] = useState(false)
  const [loading, setLoading] = useState(true)
  const caseId =
    detail?.case.id ?? (caseRef && isCaseUuid(caseRef) ? caseRef : null)
  const [editing, setEditing] = useState(false)
  const [saving, setSaving] = useState(false)
  const [title, setTitle] = useState('')
  const [description, setDescription] = useState('')
  const [precondition, setPrecondition] = useState('')
  const [automationId, setAutomationId] = useState('')
  const [priority, setPriority] = useState('medium')
  const [status, setStatus] = useState('draft')
  const [tagInput, setTagInput] = useState('')
  const [steps, setSteps] = useState<DraftStep[]>([])
  const [fieldValues, setFieldValues] = useState<Record<string, unknown>>({})
  const [tab, setTab] = useState<Tab>('details')
  const [resultsPage, setResultsPage] = useState<CaseResultsPage | null>(null)
  const [flakyInfo, setFlakyInfo] = useState<
    FlakyCase | null | 'loading' | 'missing'
  >(null)
  const [resultsLoading, setResultsLoading] = useState(false)
  const [filterStatus, setFilterStatus] = useState('')
  const [filterRunId, setFilterRunId] = useState('')
  const [resultsOffset, setResultsOffset] = useState(0)
  const resultsLimit = 25
  const [execPage, setExecPage] = useState<CaseExecutionHistoryPage | null>(
    null,
  )
  const [execLoading, setExecLoading] = useState(false)
  const [execOffset, setExecOffset] = useState(0)
  const execLimit = 25
  const [baseline, setBaseline] = useState('')
  const [stepHintVisible, setStepHintVisible] = useState(false)
  const [saveAsSharedEligible, setSaveAsSharedEligible] = useState(
    () => new Set<string>(),
  )
  const [saveAsSharedDismissed, setSaveAsSharedDismissed] = useState<
    Record<string, true>
  >({})
  const [saveAsSharedPrefOff, setSaveAsSharedPrefOff] = useState(
    isSaveAsSharedPrefDismissed,
  )
  const [saveAsSharedBusyKey, setSaveAsSharedBusyKey] = useState<string | null>(
    null,
  )
  const [sharedStepNames, setSharedStepNames] = useState<
    Record<string, string>
  >({})
  const [calledCaseLabels, setCalledCaseLabels] = useState<
    Record<string, { key: string; title: string }>
  >({})
  const [pickerOpen, setPickerOpen] = useState(false)
  const [pickerItems, setPickerItems] = useState<SharedStepSummary[]>([])
  const [pickerLoading, setPickerLoading] = useState(false)
  const [pickerError, setPickerError] = useState<string | null>(null)
  const [callPickerOpen, setCallPickerOpen] = useState(false)
  const [callPickerItems, setCallPickerItems] = useState<TestCase[]>([])
  const [callPickerLoading, setCallPickerLoading] = useState(false)
  const [callPickerError, setCallPickerError] = useState<string | null>(null)
  const [callPickerSearch, setCallPickerSearch] = useState('')
  const [datasetBinding, setDatasetBinding] =
    useState<CaseDatasetBinding | null>(null)
  const [datasetOptions, setDatasetOptions] = useState<DatasetSummary[]>([])
  const [datasetSelectId, setDatasetSelectId] = useState('')
  const [datasetBusy, setDatasetBusy] = useState(false)
  const [datasetError, setDatasetError] = useState<string | null>(null)
  const [conflict, setConflict] = useState<{
    local: CaseConflictSnapshot
    server: TestCaseDetail
    choices: Partial<Record<ConflictFieldId, ConflictChoice>>
  } | null>(null)
  const editorRef = useRef<HTMLDivElement | null>(null)
  const actionRefs = useRef<(HTMLTextAreaElement | null)[]>([])
  const { toast } = useToast()
  const apple = isApplePlatform()
  const mod = modKeyLabel(apple)
  const saveShortcutLabel = apple ? '⌘S' : 'Ctrl+S'
  const addStepShortcutLabel = apple ? '⌘Enter' : 'Ctrl+Enter'

  const currentSnapshot = (): EditSnapshot => ({
    title,
    description,
    precondition,
    automationId,
    priority,
    status,
    tagInput,
    steps,
    fieldValues,
  })

  const dirty =
    editing &&
    baseline !== '' &&
    snapshotFromState(currentSnapshot()) !== baseline

  const captureBaseline = (snap: EditSnapshot) => {
    setBaseline(snapshotFromState(snap))
  }

  const applyDetail = (data: TestCaseDetail) => {
    setDetail(data)
    const nextTitle = data.case.title
    const nextDescription = data.case.description
    const nextPrecondition = data.case.precondition
    const nextAutomationId = data.case.automation_id ?? ''
    const nextPriority = data.case.priority
    const nextStatus = data.case.status
    const nextTagInput = data.tags.map((tag) => tag.name).join(', ')
    const nextSteps = draftStepsFromApi(data.steps)
    const vals: Record<string, unknown> = {}
    for (const cf of data.custom_fields) {
      vals[cf.field_id] = cf.value ?? null
    }
    setTitle(nextTitle)
    setDescription(nextDescription)
    setPrecondition(nextPrecondition)
    setAutomationId(nextAutomationId)
    setPriority(nextPriority)
    setStatus(nextStatus)
    setTagInput(nextTagInput)
    setSteps(nextSteps)
    setFieldValues(vals)
    captureBaseline({
      title: nextTitle,
      description: nextDescription,
      precondition: nextPrecondition,
      automationId: nextAutomationId,
      priority: nextPriority,
      status: nextStatus,
      tagInput: nextTagInput,
      steps: nextSteps,
      fieldValues: vals,
    })
  }

  const startEditing = () => {
    captureBaseline(currentSnapshot())
    setEditing(true)
    setError(null)
  }

  const discardEditing = () => {
    if (detail) applyDetail(detail)
    setEditing(false)
    setError(null)
    setStepHintVisible(false)
  }

  const askLeaveUnsaved = () =>
    confirmAsync({
      title: t('dialog.confirmTitle'),
      message: t('cases.unsavedConfirm'),
      confirmLabel: t('common.confirm'),
      variant: 'danger',
    })

  const confirmDiscard = () => {
    void (async () => {
      if (!dirty) {
        discardEditing()
        return
      }
      if (await askLeaveUnsaved()) {
        discardEditing()
      }
    })()
  }

  const focusAction = (index: number) => {
    requestAnimationFrame(() => {
      actionRefs.current[index]?.focus()
    })
  }

  const addStepAt = (afterIndex?: number) => {
    const draft = emptyDraftStep()
    setSaveAsSharedEligible((prev) => {
      const next = new Set(prev)
      next.add(draft.clientKey)
      return next
    })
    setSteps((prev) => {
      const next = [...prev]
      const insertAt =
        afterIndex === undefined
          ? next.length
          : Math.min(afterIndex + 1, next.length)
      next.splice(insertAt, 0, draft)
      focusAction(insertAt)
      return next
    })
  }

  const dismissSaveAsShared = (clientKey: string) => {
    setSaveAsSharedDismissed((prev) => ({ ...prev, [clientKey]: true }))
    setSaveAsSharedEligible((prev) => {
      if (!prev.has(clientKey)) return prev
      const next = new Set(prev)
      next.delete(clientKey)
      return next
    })
  }

  const saveStepAsShared = async (index: number) => {
    const step = steps[index]
    const pid = detail?.case.project_id ?? projectId
    if (!step || !pid || step.shared_step_id || step.called_case_id) return
    if (!step.action.trim()) return
    setSaveAsSharedBusyKey(step.clientKey)
    try {
      let created: Awaited<ReturnType<typeof api.createSharedStep>> | null =
        null
      let lastError: unknown
      for (let attempt = 1; attempt <= 8; attempt += 1) {
        try {
          created = await api.createSharedStep(pid, {
            name: sharedStepNameFromAction(step.action, attempt),
            lines: [
              {
                action: step.action,
                expected_result: step.expected_result,
                data: step.data,
              },
            ],
          })
          break
        } catch (err) {
          lastError = err
          if (!(err instanceof ApiError) || err.status !== 409) throw err
        }
      }
      if (!created) throw lastError ?? new Error('createSharedStep failed')
      const shared = created
      rememberSharedNames([
        {
          id: shared.id,
          project_id: shared.project_id,
          name: shared.name,
          description: shared.description,
          created_at: shared.created_at,
          updated_at: shared.updated_at,
          line_count: shared.lines.length,
          usage_count: shared.usage_count,
        },
      ])
      setSteps((prev) =>
        replaceDraftStepWithShared(
          prev,
          index,
          shared.id,
          shared.lines.map((l) => ({
            action: l.action,
            expected_result: l.expected_result,
            data: l.data,
          })),
        ),
      )
      setSaveAsSharedEligible((prev) => {
        const next = new Set(prev)
        next.delete(step.clientKey)
        return next
      })
    } catch (err) {
      toast(err instanceof Error ? err.message : t('cases.saveAsSharedFailed'))
    } finally {
      setSaveAsSharedBusyKey(null)
    }
  }

  const rememberSharedNames = (list: SharedStepSummary[]) => {
    setSharedStepNames((prev) => {
      const next = { ...prev }
      for (const item of list) next[item.id] = item.name
      return next
    })
  }

  const rememberCalledCaseLabels = (
    list: Array<{ id: string; key: string; title: string }>,
  ) => {
    setCalledCaseLabels((prev) => {
      const next = { ...prev }
      for (const item of list) {
        next[item.id] = { key: item.key, title: item.title }
      }
      return next
    })
  }

  const resolveCalledCaseLabels = async (pid: string, data: TestCaseDetail) => {
    const ids = [
      ...new Set(
        data.steps
          .map((s) => s.called_case_id)
          .filter((id): id is string => Boolean(id)),
      ),
    ]
    if (ids.length === 0) return
    const resolved = await Promise.all(
      ids.map(async (id) => {
        try {
          const detailCase = await api.getCase(pid, id)
          return {
            id,
            key: detailCase.case.key,
            title: detailCase.case.title,
          }
        } catch {
          return null
        }
      }),
    )
    rememberCalledCaseLabels(
      resolved.filter((x): x is { id: string; key: string; title: string } =>
        Boolean(x),
      ),
    )
  }

  const openSharedStepPicker = () => {
    const pid = detail?.case.project_id ?? projectId
    if (!pid) return
    setCallPickerOpen(false)
    setPickerOpen(true)
    setPickerError(null)
    setPickerLoading(true)
    void api
      .listSharedSteps(pid)
      .then((list) => {
        setPickerItems(list)
        rememberSharedNames(list)
      })
      .catch((err: Error) => {
        setPickerError(err.message)
        setPickerItems([])
      })
      .finally(() => setPickerLoading(false))
  }

  const insertSharedStep = async (summary: SharedStepSummary) => {
    const pid = detail?.case.project_id ?? projectId
    if (!pid) return
    try {
      const detailStep = await api.getSharedStep(pid, summary.id)
      rememberSharedNames([
        {
          ...summary,
          name: detailStep.name,
        },
      ])
      setSteps((prev) =>
        insertSharedStepLines(
          prev,
          detailStep.id,
          detailStep.lines.map((l) => ({
            action: l.action,
            expected_result: l.expected_result,
            data: l.data,
          })),
        ),
      )
      setPickerOpen(false)
    } catch (err) {
      setPickerError(err instanceof Error ? err.message : String(err))
    }
  }

  const openCallToTestPicker = () => {
    const pid = detail?.case.project_id ?? projectId
    if (!pid) return
    setPickerOpen(false)
    setCallPickerOpen(true)
    setCallPickerError(null)
    setCallPickerSearch('')
    setCallPickerLoading(true)
    void api
      .listCases(pid, { limit: 500 })
      .then((page) => {
        const currentId = detail?.case.id
        setCallPickerItems(
          page.items.filter((c) => !currentId || c.id !== currentId),
        )
      })
      .catch((err: Error) => {
        setCallPickerError(err.message)
        setCallPickerItems([])
      })
      .finally(() => setCallPickerLoading(false))
  }

  const insertCallToTest = (item: TestCase) => {
    rememberCalledCaseLabels([
      { id: item.id, key: item.key, title: item.title },
    ])
    setSteps((prev) => insertCallToTestStep(prev, item.id))
    setCallPickerOpen(false)
  }

  const goBack = useCallback(() => {
    void (async () => {
      if (editing && dirty) {
        const ok = await confirmAsync({
          title: t('dialog.confirmTitle'),
          message: t('cases.unsavedConfirm'),
          confirmLabel: t('common.confirm'),
          variant: 'danger',
        })
        if (!ok) return
      }
      onBackToList(detail?.case.suite_id ?? null)
    })()
  }, [detail?.case.suite_id, onBackToList, editing, dirty, confirmAsync, t])

  // Backspace-to-parent: never while editing (inputs already guarded; avoid leaving dirty editor)
  useBackspaceNavigate(goBack, !loading && !deleted && !editing)

  const loadRelated = async (
    pid: string,
    id: string,
    data: TestCaseDetail,
    guard?: StaleGuard,
  ) => {
    const needsSharedNames = data.steps.some((s) => s.shared_step_id)
    const [vers, defs, reqs, all, shared, binding, datasets] =
      await Promise.all([
        api.listVersions(pid, id),
        api.listCustomFields(pid, 'test_case'),
        api.listCaseRequirements(pid, id),
        api.listRequirements(pid),
        needsSharedNames
          ? api.listSharedSteps(pid).catch(() => [] as SharedStepSummary[])
          : Promise.resolve([] as SharedStepSummary[]),
        api.getCaseDataset(pid, id).catch(() => null),
        api.listDatasets(pid).catch(() => [] as DatasetSummary[]),
      ])
    await resolveCalledCaseLabels(pid, data)
    applyUnlessCancelled(guard, () => {
      applyDetail(data)
      setVersions(vers)
      setFields(defs)
      setLinked(reqs)
      setAllReqs(all)
      if (shared.length > 0) rememberSharedNames(shared)
      setDatasetBinding(binding)
      setDatasetOptions(datasets)
      setDatasetSelectId(binding?.dataset_id ?? '')
      setDatasetError(null)
      setOfflineNotice(false)
      setDeleted(false)
    })
    if (!guard?.isCancelled()) {
      void cacheCase(pid, id, data, data.case.key)
    }
  }

  const bindDataset = async () => {
    const pid = detail?.case.project_id ?? projectId
    if (!pid || !caseId || !datasetSelectId || !canEdit) return
    setDatasetBusy(true)
    setDatasetError(null)
    try {
      const binding = await api.bindCaseDataset(pid, caseId, {
        dataset_id: datasetSelectId,
      })
      setDatasetBinding(binding)
      setDatasetSelectId(binding.dataset_id ?? '')
      setDatasetOptions(await api.listDatasets(pid))
    } catch (err) {
      setDatasetError(err instanceof Error ? err.message : String(err))
    } finally {
      setDatasetBusy(false)
    }
  }

  const unbindDataset = async () => {
    const pid = detail?.case.project_id ?? projectId
    if (!pid || !caseId || !canEdit) return
    setDatasetBusy(true)
    setDatasetError(null)
    try {
      await api.unbindCaseDataset(pid, caseId)
      setDatasetBinding({
        case_id: caseId,
        dataset_id: null,
        dataset_name: null,
      })
      setDatasetSelectId('')
      setDatasetOptions(await api.listDatasets(pid))
    } catch (err) {
      setDatasetError(err instanceof Error ? err.message : String(err))
    } finally {
      setDatasetBusy(false)
    }
  }

  const reload = async (guard?: StaleGuard) => {
    if (!caseRef) return
    try {
      let data: TestCaseDetail
      if (isCaseUuid(caseRef)) {
        if (!projectId) return
        data = await api.getCase(projectId, caseRef, {
          signal: guard?.signal,
        })
        if (guard?.isCancelled()) return
        if (data.case.key) {
          navigate(casePath(data.case.key), { replace: true })
        }
      } else {
        data = await api.getCaseByKey(caseRef, { signal: guard?.signal })
        if (guard?.isCancelled()) return
        onEnsureProject(data.case.project_id)
        if (
          data.case.key &&
          data.case.key.toUpperCase() !== caseRef.toUpperCase()
        ) {
          navigate(casePath(data.case.key), { replace: true })
        }
      }
      const pid = data.case.project_id
      const id = data.case.id
      try {
        await loadRelated(pid, id, data, guard)
      } catch {
        applyUnlessCancelled(guard, () => applyDetail(data))
      }
    } catch (err) {
      if (isAbortError(err) || guard?.isCancelled()) return
      if (
        err instanceof ApiError &&
        (err.status === 410 || err.code === 'case_deleted')
      ) {
        applyUnlessCancelled(guard, () => {
          setDeleted(true)
          setDetail(null)
        })
        return
      }
      // Offline: look up by route ref (UUID or PREFIX-N). Cache stores both (#430).
      if (projectId && caseRef) {
        const cached = (await getCachedCase(
          projectId,
          caseRef,
        )) as TestCaseDetail | null
        if (cached) {
          applyUnlessCancelled(guard, () => {
            applyDetail(cached)
            setOfflineNotice(true)
          })
          return
        }
      }
      throw err
    }
  }

  const loadResults = async (offset = 0) => {
    const pid = detail?.case.project_id ?? projectId
    const id = detail?.case.id
    if (!pid || !id) return
    setResultsLoading(true)
    try {
      const page = await api.listCaseResults(pid, id, {
        status: filterStatus || undefined,
        run_id: filterRunId.trim() || undefined,
        limit: resultsLimit,
        offset,
      })
      setResultsPage(page)
      setResultsOffset(offset)
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setResultsLoading(false)
    }
  }

  useEffect(() => {
    if (!caseRef) {
      setLoading(false)
      return
    }
    // UUID URLs need an active project; key URLs resolve globally.
    if (isCaseUuid(caseRef) && !projectId) {
      setLoading(false)
      return
    }
    const guard = createStaleGuard()
    setLoading(true)
    setDeleted(false)
    reload(guard)
      .then(() => {
        applyUnlessCancelled(guard, () => setError(null))
      })
      .catch((err: Error) => {
        if (isAbortError(err) || guard.isCancelled()) return
        applyUnlessCancelled(guard, () => {
          if (err instanceof ApiError && err.status === 404) {
            setError(t('cases.notFound'))
          } else {
            setError(friendlyErrorMessage(err, t, 'notFound'))
          }
        })
      })
      .finally(() => {
        applyUnlessCancelled(guard, () => setLoading(false))
      })
    return () => {
      guard.cancel()
    }
    // Intentionally omit `t` — locale changes should not refetch the case.
    // projectId is only required for UUID routes; key routes resolve globally
    // and must not refetch when onEnsureProject updates projectId (F21).
    // eslint-disable-next-line react-hooks/exhaustive-deps -- see above
  }, [isCaseUuid(caseRef) ? projectId : null, caseRef])

  const loadExecutions = async (offset = 0) => {
    const pid = detail?.case.project_id ?? projectId
    const id = detail?.case.id
    if (!pid || !id) return
    setExecLoading(true)
    try {
      const page = await api.listCaseExecutions(pid, id, {
        limit: execLimit,
        offset,
      })
      setExecPage(page)
      setExecOffset(offset)
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setExecLoading(false)
    }
  }

  const onTabDataLoad = useEffectEvent((nextTab: Tab) => {
    if (nextTab === 'history' && detail?.case.id) {
      void loadResults(0)
      void (async () => {
        const pid = detail?.case.project_id ?? projectId
        const id = detail?.case.id
        if (!pid || !id) return
        setFlakyInfo('loading')
        try {
          const report = await api.getFlaky(pid, 20, 100)
          const hit = report.cases.find((c) => c.case_id === id) ?? null
          setFlakyInfo(hit ?? 'missing')
        } catch {
          setFlakyInfo('missing')
        }
      })()
    }
    if (nextTab === 'executions' && detail?.case.id) {
      void loadExecutions(0)
    }
  })

  useEffect(() => {
    onTabDataLoad(tab)
  }, [tab, detail?.case.id])

  const applySnapshotToForm = (snap: CaseConflictSnapshot) => {
    setTitle(snap.title)
    setDescription(snap.description)
    setPrecondition(snap.precondition)
    setAutomationId(snap.automationId)
    setPriority(snap.priority)
    setStatus(snap.status)
    setTagInput(snap.tagInput)
    setSteps(snap.steps)
    setFieldValues(snap.fieldValues)
  }

  const bumpCaseVersion = (version: number) => {
    setDetail((prev) =>
      prev ? { ...prev, case: { ...prev.case, version } } : prev,
    )
  }

  const openConflictCompare = async (
    pid: string,
    id: string,
    local: CaseConflictSnapshot,
  ) => {
    const message = t('cases.conflictToast')
    setError(message)
    toast(message)
    try {
      const server = await api.getCase(pid, id)
      const serverSnap = snapshotFromDetail(server)
      const fieldNames: Record<string, string> = {}
      for (const f of fields) fieldNames[f.id] = f.name
      const diffs = conflictDiffs(local, serverSnap, fieldNames)
      const choices: Partial<Record<ConflictFieldId, ConflictChoice>> = {}
      for (const d of diffs) choices[d.id] = 'local'
      setConflict({ local, server, choices })
    } catch {
      // Toast already explains the conflict; compare UI needs a successful fetch.
    }
  }

  const save = async (opts?: {
    expectedVersion?: number
    forceDirty?: boolean
    /** When set (merge retry), send these values instead of possibly-stale state. */
    snapshot?: CaseConflictSnapshot
  }) => {
    const pid = detail?.case.project_id ?? projectId
    const id = detail?.case.id
    if (!pid || !id) return
    if (saving) return

    const snap = opts?.snapshot ?? currentSnapshot()

    if (!snap.title.trim()) {
      const validationError = t('cases.validationTitle')
      setError(validationError)
      toast(validationError)
      return
    }

    if (!dirty && !opts?.forceDirty) {
      toast(t('cases.noChanges'))
      return
    }

    setSaving(true)
    try {
      const tagNames = snap.tagInput
        .split(',')
        .map((tag) => tag.trim())
        .filter(Boolean)
      await api.updateCase(pid, id, {
        title: snap.title,
        description: snap.description,
        precondition: snap.precondition,
        automation_id: snap.automationId.trim(),
        priority: snap.priority,
        status: snap.status,
        steps: stepsForApi(snap.steps),
        tag_names: tagNames,
        change_summary: t('cases.editedInUi'),
        expected_version: opts?.expectedVersion ?? detail.case.version,
      })
      // Only persist values the editor touched / loaded into state. Sending every
      // definition with defaults fails when required fields have null defaults and
      // also marks the form dirty relative to an empty fieldValues baseline.
      const cfBody = Object.entries(snap.fieldValues).map(
        ([field_id, value]) => ({
          field_id,
          value,
        }),
      )
      if (cfBody.length) {
        await api.setCustomFields(pid, id, cfBody)
      }
      setConflict(null)
      await reload()
      setEditing(false)
      setError(null)
      setStepHintVisible(false)
      toast(t('cases.saved'))
    } catch (err) {
      if (err instanceof ApiError && err.status === 409) {
        await openConflictCompare(pid, id, snap)
        return
      }
      const message = err instanceof Error ? err.message : String(err)
      setError(message)
      toast(message)
    } finally {
      setSaving(false)
    }
  }

  useCaseEditorSaveShortcut({
    enabled: editing,
    saving,
    editorRef,
    onSave: () => {
      void save()
    },
  })

  const blocker = useBlocker(Boolean(editing && dirty))

  useEffect(() => {
    if (!editing || !dirty) return
    const onBeforeUnload = (e: BeforeUnloadEvent) => {
      e.preventDefault()
      e.returnValue = ''
    }
    window.addEventListener('beforeunload', onBeforeUnload)
    return () => {
      window.removeEventListener('beforeunload', onBeforeUnload)
    }
  }, [editing, dirty])

  const onStepKeyDown = (
    e: ReactKeyboardEvent<HTMLTextAreaElement>,
    idx: number,
    field: 'action' | 'expected',
  ) => {
    const step = steps[idx]
    if (!step) return

    if (
      shouldTabAddStep(e, {
        stepIndex: idx,
        stepsLength: steps.length,
        step,
        field,
      })
    ) {
      e.preventDefault()
      addStepAt(idx)
      return
    }

    if (shouldModEnterAddStep(e.nativeEvent, apple)) {
      e.preventDefault()
      addStepAt(idx)
    }
  }

  if (isCaseUuid(caseRef) && !projectId) {
    return <p className="muted">{t('cases.selectProject')}</p>
  }

  if (loading) {
    return (
      <p className="muted" {...testIdProps(TestIds.caseDetailLoading)}>
        {t('cases.loading')}
      </p>
    )
  }

  if (deleted) {
    return (
      <div
        className="panel case-detail case-deleted"
        {...testIdProps(TestIds.caseDetailDeleted)}
      >
        <h2>{t('cases.deletedTitle')}</h2>
        <p className="muted">
          {t('cases.deletedBody', { key: caseRef ?? '' })}
        </p>
        <p>
          <Link to="/" {...testIdProps(TestIds.caseDetailDeletedBack)}>
            {t('cases.backToCases')}
          </Link>
        </p>
      </div>
    )
  }

  if (error && !detail) {
    return (
      <div className="panel" {...testIdProps(TestIds.caseDetailNotFound)}>
        <p className="error" {...testIdProps(TestIds.caseDetailError)}>
          {error}
        </p>
        <p>
          <Link
            to="/"
            className="btn secondary"
            {...testIdProps(TestIds.caseDetailBackLink)}
          >
            {t('cases.backToCases')}
          </Link>
        </p>
      </div>
    )
  }

  if (!detail) {
    return (
      <div className="panel" {...testIdProps(TestIds.caseDetailNotFound)}>
        <p className="muted">{t('cases.notFound')}</p>
        <p>
          <Link
            to="/"
            className="btn secondary"
            {...testIdProps(TestIds.caseDetailBackLink)}
          >
            {t('cases.backToCases')}
          </Link>
        </p>
      </div>
    )
  }

  const { case: c, tags } = detail
  const summary = resultsPage?.summary
  const activeProjectId = c.project_id
  const saveBtnTitle = t('cases.saveShortcutHint', {
    shortcut: saveShortcutLabel,
  })

  return (
    <div
      className={`panel case-detail${editing ? ' case-detail-editing' : ''}`}
      ref={editorRef}
      {...testIdProps(TestIds.caseDetailPage)}
    >
      <CaseBreadcrumbs
        projectName={projectName}
        suites={suites}
        suiteId={c.suite_id}
        caseKey={c.key}
        caseTitle={c.title}
        onSelectFolder={(suiteId) => onBackToList(suiteId)}
      />
      <p style={{ marginTop: 0 }}>
        <button
          type="button"
          className="linkish case-detail-back"
          onClick={goBack}
          title={t('cases.backspaceHint')}
          {...testIdProps(TestIds.caseDetailBackLink)}
        >
          {t('cases.backToCases')}
          <kbd className="shortcut-hint">{t('cases.backspaceKey')}</kbd>
        </button>
      </p>
      {offlineNotice && <p className="notice">{t('cases.offlineCached')}</p>}
      {error && (
        <p className="error" {...testIdProps(TestIds.caseDetailError)}>
          {error}
        </p>
      )}
      <div className="detail-header">
        <h2 {...testIdProps(TestIds.caseDetailTitle)}>
          <CaseKeyBadge caseKey={c.key} />{' '}
          {editing ? (
            <input
              className="title-input"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              {...testIdProps(TestIds.caseDetailTitleInput)}
            />
          ) : (
            <span {...testIdProps(TestIds.caseDetailTitleText)}>{c.title}</span>
          )}
        </h2>
        <div
          className="detail-actions"
          {...testIdProps(TestIds.caseDetailActions)}
        >
          {canExport ? (
            <button
              type="button"
              className="btn secondary"
              disabled={exporting}
              onClick={() => {
                if (!projectId || !caseId) return
                setExporting(true)
                void api
                  .downloadCasePdf(projectId, caseId, {
                    results: 5,
                    locale,
                  })
                  .catch((err) =>
                    setError(err instanceof Error ? err.message : String(err)),
                  )
                  .finally(() => setExporting(false))
              }}
              {...testIdProps(TestIds.caseDetailExportPdf)}
            >
              {exporting ? t('cases.exporting') : t('cases.exportPdf')}
            </button>
          ) : null}
          {canEdit && !editing ? (
            <button
              type="button"
              className="btn secondary"
              disabled={cloning || !projectId || !caseId}
              onClick={() => {
                if (!projectId || !caseId || cloning) return
                setCloning(true)
                setError(null)
                void api
                  .cloneCase(projectId, caseId)
                  .then((created) => {
                    toast(
                      t('cases.cloned', {
                        key: created.case.key,
                      }),
                    )
                    navigate(casePath(created.case.key))
                  })
                  .catch((err) => {
                    const message =
                      err instanceof Error ? err.message : String(err)
                    setError(message)
                    toast(t('cases.cloneFailed'))
                  })
                  .finally(() => setCloning(false))
              }}
              {...testIdProps(TestIds.caseDetailCloneButton)}
            >
              {cloning ? t('cases.cloning') : t('cases.clone')}
            </button>
          ) : null}
          {canEdit && !editing ? (
            <button
              type="button"
              className="btn"
              onClick={startEditing}
              {...testIdProps(TestIds.caseDetailEditButton)}
            >
              {t('cases.edit')}
            </button>
          ) : null}
          {canEdit && editing ? (
            <span
              className="sr-only"
              {...testIdProps(TestIds.caseDetailEditing)}
            >
              {dirty ? t('cases.unsavedChanges') : t('cases.noUnsavedChanges')}
            </span>
          ) : null}
        </div>
      </div>

      <div
        className="case-tabs"
        role="tablist"
        aria-label={t('a11y.caseSections')}
      >
        <button
          type="button"
          role="tab"
          aria-selected={tab === 'details'}
          className={tab === 'details' ? 'active' : ''}
          onClick={() => setTab('details')}
          {...testIdProps(TestIds.caseDetailTabDetails)}
        >
          {t('cases.tabDetails')}
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={tab === 'history'}
          className={tab === 'history' ? 'active' : ''}
          onClick={() => setTab('history')}
          {...testIdProps(TestIds.caseDetailTabHistory)}
        >
          {t('cases.tabHistory')}
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={tab === 'executions'}
          className={tab === 'executions' ? 'active' : ''}
          onClick={() => setTab('executions')}
          {...testIdProps(TestIds.caseDetailTabExecutions)}
        >
          {t('executions.caseExecutions')}
        </button>
      </div>

      {tab === 'details' && (
        <>
          <div className="meta-row">
            <span>
              {t('cases.colPriority')}:{' '}
              {editing ? (
                <select
                  value={priority}
                  onChange={(e) => setPriority(e.target.value)}
                  {...testIdProps(TestIds.caseDetailPrioritySelect)}
                >
                  <option value="low">{t('priority.low')}</option>
                  <option value="medium">{t('priority.medium')}</option>
                  <option value="high">{t('priority.high')}</option>
                  <option value="critical">{t('priority.critical')}</option>
                </select>
              ) : (
                enumLabel(t, 'priority', c.priority)
              )}
            </span>
            <span>
              {t('cases.colStatus')}:{' '}
              {editing ? (
                <select
                  value={status}
                  onChange={(e) => setStatus(e.target.value)}
                  {...testIdProps(TestIds.caseDetailStatusSelect)}
                >
                  <option value="draft">{t('status.draft')}</option>
                  <option value="ready">{t('status.ready')}</option>
                  <option value="deprecated">{t('status.deprecated')}</option>
                </select>
              ) : (
                enumLabel(t, 'status', c.status)
              )}
            </span>
            <span>
              {t('cases.version')}: {c.version}
            </span>
            <span {...testIdProps(TestIds.caseDetailAutomated)}>
              {t('cases.colAutomated')}:{' '}
              {c.automated ? t('cases.automatedYes') : t('cases.automatedNo')}
            </span>
            {detail.generation ? (
              <span {...testIdProps(TestIds.caseDetailGeneration)}>
                {t('cases.generation')}:{' '}
                <span
                  className="badge"
                  {...testIdProps(TestIds.caseDetailGenerationBadge)}
                >
                  {(detail.generation.llm_provider || '—') +
                    '/' +
                    (detail.generation.llm_model || '—')}
                </span>{' '}
                <span className="muted">
                  ({detail.generation.source || '—'})
                </span>
              </span>
            ) : null}
          </div>

          <section className="tag-row">
            <strong>{t('cases.colTags')}</strong>
            {editing ? (
              <input
                className="search-input"
                value={tagInput}
                onChange={(e) => setTagInput(e.target.value)}
                placeholder={t('a11y.placeholder.tagsComma')}
                {...testIdProps(TestIds.caseDetailTagsInput)}
              />
            ) : tags.length === 0 ? (
              <span className="muted">{t('common.none')}</span>
            ) : (
              tags.map((tag) => (
                <span
                  key={tag.id}
                  className="tag-chip"
                  style={{ borderColor: tag.color }}
                >
                  {tag.name}
                </span>
              ))
            )}
          </section>

          <section
            style={{ marginBottom: '1rem' }}
            {...testIdProps(TestIds.caseDetailDatasetSection)}
          >
            <h3 style={{ marginBottom: '0.35rem' }}>{t('cases.dataset')}</h3>
            <p
              className="muted"
              style={{ marginTop: 0 }}
              {...testIdProps(TestIds.caseDetailDatasetHint)}
            >
              {t('cases.datasetHint')}
            </p>
            {datasetBinding?.dataset_id ? (
              <p style={{ marginTop: 0 }}>
                <strong {...testIdProps(TestIds.caseDetailDatasetName)}>
                  {datasetBinding.dataset_name ?? datasetBinding.dataset_id}
                </strong>
              </p>
            ) : (
              <p className="muted" style={{ marginTop: 0 }}>
                {t('cases.datasetNone')}
              </p>
            )}
            {canEdit && (
              <div className="req-form" style={{ marginTop: '0.5rem' }}>
                <select
                  value={datasetSelectId}
                  onChange={(e) => setDatasetSelectId(e.target.value)}
                  disabled={datasetBusy}
                  aria-label={t('cases.dataset')}
                  {...testIdProps(TestIds.caseDetailDatasetSelect)}
                >
                  <option value="">{t('cases.datasetSelect')}</option>
                  {datasetOptions.map((ds) => (
                    <option key={ds.id} value={ds.id}>
                      {ds.name} ({ds.row_count})
                    </option>
                  ))}
                </select>
                <button
                  type="button"
                  className="btn secondary"
                  disabled={
                    datasetBusy ||
                    !datasetSelectId ||
                    datasetSelectId === (datasetBinding?.dataset_id ?? '')
                  }
                  onClick={() => void bindDataset()}
                  {...testIdProps(TestIds.caseDetailDatasetBindButton)}
                >
                  {t('cases.datasetBind')}
                </button>
                {datasetBinding?.dataset_id ? (
                  <button
                    type="button"
                    className="btn secondary"
                    disabled={datasetBusy}
                    onClick={() => void unbindDataset()}
                    {...testIdProps(TestIds.caseDetailDatasetUnbindButton)}
                  >
                    {t('cases.datasetUnbind')}
                  </button>
                ) : null}
              </div>
            )}
            {canEdit && datasetOptions.length === 0 ? (
              <p className="muted">{t('cases.noDatasets')}</p>
            ) : null}
            {datasetError ? (
              <p
                className="error"
                {...testIdProps(TestIds.caseDetailDatasetError)}
              >
                {datasetError}
              </p>
            ) : null}
          </section>

          <section style={{ marginBottom: '1rem' }}>
            <h3 style={{ marginBottom: '0.35rem' }}>
              {t('cases.preconditions')}
            </h3>
            {editing ? (
              <textarea
                className="area"
                value={precondition}
                onChange={(e) => setPrecondition(e.target.value)}
                rows={3}
                {...testIdProps(TestIds.caseDetailPreconditionInput)}
              />
            ) : (
              <p
                className="muted"
                style={{ margin: 0, whiteSpace: 'pre-wrap' }}
              >
                {c.precondition || '—'}
              </p>
            )}
          </section>

          <section style={{ marginBottom: '1rem' }}>
            <h3 style={{ marginBottom: '0.35rem' }}>
              {t('cases.automationId')}
            </h3>
            {editing ? (
              <>
                <input
                  className="search-input"
                  value={automationId}
                  onChange={(e) => setAutomationId(e.target.value)}
                  placeholder={t('cases.automationId')}
                  {...testIdProps(TestIds.caseDetailAutomationIdInput)}
                />
                <p className="muted" style={{ margin: '0.35rem 0 0' }}>
                  {t('cases.automationIdHelp')}
                </p>
              </>
            ) : (
              <p
                className="muted"
                style={{ margin: 0, whiteSpace: 'pre-wrap' }}
              >
                {c.automation_id || '—'}
              </p>
            )}
          </section>

          <section style={{ marginBottom: '1rem' }}>
            <h3 style={{ marginBottom: '0.35rem' }}>
              {t('cases.description')}
            </h3>
            {editing ? (
              <textarea
                className="area"
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                rows={4}
                {...testIdProps(TestIds.caseDetailDescriptionInput)}
              />
            ) : (
              <p style={{ margin: 0, whiteSpace: 'pre-wrap' }}>
                {c.description || '—'}
              </p>
            )}
          </section>

          {(fields.length > 0 || detail.custom_fields.length > 0) && (
            <section
              style={{ marginBottom: '1rem' }}
              {...testIdProps(TestIds.caseDetailCustomFields)}
            >
              <h3>{t('admin.customFields')}</h3>
              <div className="cf-grid">
                {editing
                  ? fields.map((cf, index) => (
                      <div
                        key={cf.id}
                        style={{ display: 'contents' }}
                        {...listItemProps(TestIds.caseDetailCustomFieldInput, {
                          entityId: cf.id,
                          index,
                        })}
                      >
                        <CustomFieldInput
                          field={cf}
                          value={
                            fieldValues[cf.id] !== undefined
                              ? fieldValues[cf.id]
                              : (cf.default_value ?? null)
                          }
                          onChange={(next) =>
                            setFieldValues((prev) => ({
                              ...prev,
                              [cf.id]: next,
                            }))
                          }
                        />
                      </div>
                    ))
                  : fields.length > 0
                    ? fields.map((cf) => {
                        const stored = detail.custom_fields.find(
                          (v) => v.field_id === cf.id,
                        )
                        return (
                          <CustomFieldInput
                            key={cf.id}
                            field={cf}
                            value={stored?.value ?? cf.default_value ?? null}
                            onChange={() => undefined}
                            readOnly
                          />
                        )
                      })
                    : detail.custom_fields.map((cf) => (
                        <CustomFieldInput
                          key={cf.field_id}
                          field={{
                            id: cf.field_id,
                            project_id: activeProjectId,
                            key: cf.key ?? '',
                            name: cf.name,
                            field_type: cf.field_type,
                            entity: 'test_case',
                            option_list_id: null,
                            options: [],
                            default_value: null,
                            required: false,
                            help_text: '',
                            sort_order: 0,
                            show_in_list: false,
                            show_in_filters: false,
                            active: true,
                            scope: 'all',
                          }}
                          value={cf.value}
                          onChange={() => undefined}
                          readOnly
                        />
                      ))}
              </div>
            </section>
          )}

          <section
            {...testIdProps(TestIds.caseDetailSteps)}
            aria-label={t('cases.steps')}
          >
            <div className="detail-header">
              <h3>{t('cases.steps')}</h3>
              {editing && (
                <div className="req-form" style={{ margin: 0 }}>
                  <button
                    type="button"
                    className="btn secondary"
                    onClick={() => addStepAt()}
                    aria-keyshortcuts={apple ? 'Meta+Enter' : 'Control+Enter'}
                    {...testIdProps(TestIds.caseDetailAddStepButton)}
                  >
                    {t('cases.addStep')}
                  </button>
                  <button
                    type="button"
                    className="btn secondary"
                    onClick={openSharedStepPicker}
                    {...testIdProps(TestIds.caseDetailInsertSharedStepButton)}
                  >
                    {t('cases.insertSharedStep')}
                  </button>
                  <button
                    type="button"
                    className="btn secondary"
                    onClick={openCallToTestPicker}
                    {...testIdProps(TestIds.caseDetailInsertCallToTestButton)}
                  >
                    {t('cases.insertCallToTest')}
                  </button>
                </div>
              )}
            </div>
            {editing ? (
              <div
                className="btn-row"
                style={{ marginBottom: '0.5rem', flexWrap: 'wrap' }}
                role="group"
                aria-label={t('cases.gherkinKeywords')}
                {...testIdProps(TestIds.caseDetailGherkinKeywords)}
              >
                <span className="muted" style={{ fontSize: '0.85rem' }}>
                  {t('cases.gherkinHint')}
                </span>
                {(['Given', 'When', 'Then', 'And', 'But'] as const).map(
                  (kw) => (
                    <button
                      key={kw}
                      type="button"
                      className="btn secondary"
                      onClick={() => {
                        const idx = steps.length === 0 ? 0 : steps.length - 1
                        if (steps.length === 0) {
                          const draft = {
                            ...emptyDraftStep(),
                            action: `${kw} `,
                          }
                          setSaveAsSharedEligible((prev) => {
                            const next = new Set(prev)
                            next.add(draft.clientKey)
                            return next
                          })
                          setSteps([draft])
                          return
                        }
                        const next = [...steps]
                        const cur = next[idx]
                        const prefix = `${kw} `
                        next[idx] = {
                          ...cur,
                          action: cur.action.trim()
                            ? `${cur.action.replace(/\s*$/, '')}\n${prefix}`
                            : prefix,
                        }
                        setSteps(next)
                      }}
                      {...testIdProps(TestIds.caseDetailGherkinKeyword)}
                    >
                      {kw}
                    </button>
                  ),
                )}
              </div>
            ) : null}
            {steps.length === 0 ? (
              <p className="muted">{t('cases.noSteps')}</p>
            ) : (
              <div className="steps">
                {steps.map((step, idx) => {
                  const isLast = idx === steps.length - 1
                  const isCall = Boolean(step.called_case_id)
                  const linked = Boolean(step.shared_step_id)
                  const blockStart = isSharedStepBlockStart(steps, idx)
                  const linkedReadOnly = editing && linked
                  const canEditFields = editing && !linked && !isCall
                  const showSaveAsShared = shouldShowSaveAsSharedPrompt({
                    editing,
                    eligible: saveAsSharedEligible.has(step.clientKey),
                    linked,
                    isCall,
                    prefDismissed: saveAsSharedPrefOff,
                    stepDismissed: Boolean(
                      saveAsSharedDismissed[step.clientKey],
                    ),
                    action: step.action,
                  })
                  const callLabel = step.called_case_id
                    ? calledCaseLabels[step.called_case_id]
                    : undefined
                  if (isCall && step.called_case_id) {
                    return (
                      <div key={step.clientKey}>
                        <div
                          className="step step-call-to-test"
                          {...listItemProps(TestIds.caseDetailCallToTestRow, {
                            entityId: step.called_case_id,
                            index: idx,
                          })}
                        >
                          <div className="step-num">{idx + 1}</div>
                          <div className="call-to-test-row-body">
                            <span className="badge">
                              {callLabel?.key
                                ? t('cases.callToTestBadge', {
                                    key: callLabel.key,
                                  })
                                : t('cases.callToTestFallback')}
                            </span>
                            {callLabel?.title ? (
                              <span className="call-to-test-title">
                                {callLabel.title}
                              </span>
                            ) : null}
                            <p className="muted call-to-test-hint">
                              {t('cases.callToTestExpandHint')}
                            </p>
                            {editing && (
                              <button
                                type="button"
                                className="btn secondary"
                                style={{ marginTop: '0.35rem' }}
                                onClick={() =>
                                  setSteps((prev) =>
                                    removeCallToTestStep(prev, idx),
                                  )
                                }
                                {...testIdProps(TestIds.caseDetailStepRemove)}
                              >
                                {t('cases.removeCallToTest')}
                              </button>
                            )}
                          </div>
                        </div>
                      </div>
                    )
                  }
                  return (
                    <div key={step.clientKey}>
                      {blockStart && step.shared_step_id ? (
                        <div
                          className="shared-step-block-header"
                          {...listItemProps(TestIds.caseDetailSharedStepBlock, {
                            entityId: step.shared_step_id,
                            index: idx,
                          })}
                        >
                          <span className="badge">
                            {t('cases.sharedStepBadge', {
                              name:
                                sharedStepNames[step.shared_step_id] ??
                                t('cases.sharedStepFallback'),
                            })}
                          </span>
                          {editing && (
                            <button
                              type="button"
                              className="btn secondary"
                              onClick={() =>
                                setSteps((prev) =>
                                  unlinkSharedStepBlock(prev, idx),
                                )
                              }
                              {...testIdProps(
                                TestIds.caseDetailSharedStepUnlink,
                              )}
                            >
                              {t('cases.unlinkSharedStep')}
                            </button>
                          )}
                        </div>
                      ) : null}
                      <div
                        className={`step${linked ? ' step-shared' : ''}`}
                        {...listItemProps(TestIds.caseDetailStep, {
                          entityId: step.clientKey,
                          index: idx,
                        })}
                      >
                        <div className="step-num">{idx + 1}</div>
                        <div>
                          <div
                            className="muted"
                            style={{ fontSize: '0.78rem' }}
                          >
                            {t('cases.stepAction')}
                          </div>
                          {canEditFields ? (
                            <textarea
                              className="area"
                              rows={2}
                              value={step.action}
                              ref={(el) => {
                                actionRefs.current[idx] = el
                              }}
                              onChange={(e) => {
                                const next = [...steps]
                                next[idx] = { ...step, action: e.target.value }
                                setSteps(next)
                              }}
                              onKeyDown={(e) => onStepKeyDown(e, idx, 'action')}
                              onFocus={() => setStepHintVisible(isLast)}
                              onBlur={() => setStepHintVisible(false)}
                              aria-label={t('cases.stepActionN', {
                                n: idx + 1,
                              })}
                              {...testIdProps(TestIds.caseDetailStepAction)}
                            />
                          ) : (
                            <div
                              style={{ whiteSpace: 'pre-wrap' }}
                              {...(linkedReadOnly
                                ? testIdProps(TestIds.caseDetailStepAction)
                                : {})}
                            >
                              {step.action}
                            </div>
                          )}
                        </div>
                        <div>
                          <div
                            className="muted"
                            style={{ fontSize: '0.78rem' }}
                          >
                            {t('cases.stepExpected')}
                          </div>
                          {canEditFields ? (
                            <textarea
                              className="area"
                              rows={2}
                              value={step.expected_result}
                              onChange={(e) => {
                                const next = [...steps]
                                next[idx] = {
                                  ...step,
                                  expected_result: e.target.value,
                                }
                                setSteps(next)
                              }}
                              onKeyDown={(e) =>
                                onStepKeyDown(e, idx, 'expected')
                              }
                              onFocus={() => setStepHintVisible(isLast)}
                              onBlur={() => setStepHintVisible(false)}
                              aria-label={t('cases.stepExpectedN', {
                                n: idx + 1,
                              })}
                              aria-describedby={
                                isLast && stepHintVisible
                                  ? 'case-detail-step-hint'
                                  : undefined
                              }
                              {...testIdProps(TestIds.caseDetailStepExpected)}
                            />
                          ) : (
                            <div
                              style={{ whiteSpace: 'pre-wrap' }}
                              {...(linkedReadOnly
                                ? testIdProps(TestIds.caseDetailStepExpected)
                                : {})}
                            >
                              {step.expected_result}
                            </div>
                          )}
                          {editing && (!linked || blockStart) && (
                            <button
                              type="button"
                              className="btn secondary"
                              style={{ marginTop: '0.35rem' }}
                              onClick={() =>
                                setSteps((prev) =>
                                  linked
                                    ? removeSharedStepBlock(prev, idx)
                                    : prev.filter((_, i) => i !== idx),
                                )
                              }
                              {...testIdProps(TestIds.caseDetailStepRemove)}
                            >
                              {linked
                                ? t('cases.removeSharedStep')
                                : t('cases.removeStep')}
                            </button>
                          )}
                          {editing &&
                            isLast &&
                            stepHintVisible &&
                            !linked &&
                            !isCall && (
                              <p
                                id="case-detail-step-hint"
                                className="step-shortcut-hint"
                                {...testIdProps(TestIds.caseDetailStepHint)}
                              >
                                {t('cases.tabAddStepHint', { mod })}
                                <span className="sr-only">
                                  {' '}
                                  {t('cases.modEnterAddStepHint', {
                                    shortcut: addStepShortcutLabel,
                                  })}
                                </span>
                              </p>
                            )}
                          {showSaveAsShared ? (
                            <SaveAsSharedStepPrompt
                              busy={saveAsSharedBusyKey === step.clientKey}
                              onAccept={() => {
                                void saveStepAsShared(idx)
                              }}
                              onDismiss={() =>
                                dismissSaveAsShared(step.clientKey)
                              }
                              onDontShowAgain={() => {
                                setSaveAsSharedPrefDismissed()
                                setSaveAsSharedPrefOff(true)
                                dismissSaveAsShared(step.clientKey)
                              }}
                            />
                          ) : null}
                        </div>
                      </div>
                    </div>
                  )
                })}
              </div>
            )}
          </section>

          <section style={{ marginTop: '1.5rem' }}>
            <h3>{t('cases.linkedRequirements')}</h3>
            {linked.length === 0 ? (
              <p className="muted">{t('cases.noLinkedRequirements')}</p>
            ) : (
              <ul className="req-list">
                {linked.map((r) => (
                  <li key={r.id}>
                    <span className="badge">{r.external_key ?? r.source}</span>{' '}
                    {r.title}
                  </li>
                ))}
              </ul>
            )}
            {canManageReqs && (
              <div className="req-form" style={{ marginTop: '0.75rem' }}>
                <select
                  value={linkId}
                  onChange={(e) => setLinkId(e.target.value)}
                  aria-label={t('a11y.requirementToLink')}
                  {...testIdProps(TestIds.caseDetailLinkRequirementSelect)}
                >
                  <option value="">
                    {t('cases.linkRequirementPlaceholder')}
                  </option>
                  {allReqs
                    .filter((r) => !linked.some((l) => l.id === r.id))
                    .map((r) => (
                      <option key={r.id} value={r.id}>
                        {r.title}
                      </option>
                    ))}
                </select>
                <button
                  type="button"
                  className="btn secondary"
                  disabled={!linkId || !caseId}
                  onClick={() => {
                    if (!activeProjectId || !caseId || !linkId) return
                    void api
                      .linkRequirement(activeProjectId, {
                        case_id: caseId,
                        requirement_id: linkId,
                      })
                      .then(() =>
                        api.listCaseRequirements(activeProjectId, caseId),
                      )
                      .then(setLinked)
                      .then(() => setLinkId(''))
                      .catch((err: Error) => setError(err.message))
                  }}
                  {...testIdProps(TestIds.caseDetailLinkRequirementButton)}
                >
                  {t('cases.linkRequirement')}
                </button>
              </div>
            )}
          </section>

          <section
            style={{ marginTop: '1.5rem' }}
            {...testIdProps(TestIds.caseDetailHistory)}
          >
            <h3>{t('cases.editHistory')}</h3>
            {versions.length === 0 ? (
              <p className="muted">{t('cases.noSnapshots')}</p>
            ) : (
              <ul className="history-list">
                {versions.map((v) => (
                  <li key={v.id}>
                    <span className="badge">v{v.version}</span>{' '}
                    {v.change_summary || t('cases.snapshot')}{' '}
                    <span className="muted">
                      ·{' '}
                      {formatTimestamp(v.created_at, {
                        timeZone: user?.timezone,
                        instanceTimeZone: authStatus?.default_timezone,
                        locale: user?.locale ?? authStatus?.default_locale,
                      })}
                    </span>
                  </li>
                ))}
              </ul>
            )}
          </section>
        </>
      )}

      {tab === 'executions' && (
        <section
          className="case-executions-tab"
          aria-label={t('a11y.caseExecutions')}
        >
          {execLoading && !execPage ? (
            <p className="muted">{t('cases.loadingExecutions')}</p>
          ) : !execPage ? (
            <p className="muted">{t('cases.noExecutions')}</p>
          ) : (
            <>
              <div className="meta-row results-summary">
                <span>
                  {t('executions.passRate')}:{' '}
                  <strong
                    {...testIdProps(TestIds.caseDetailExecutionsPassRate)}
                  >
                    {execPage.total === 0
                      ? '—'
                      : `${execPage.pass_rate.toFixed(0)}%`}
                  </strong>
                </span>
                <span>
                  {t('common.total')}: {execPage.total}
                </span>
                <Sparkline statuses={execPage.sparkline} />
              </div>
              {execPage.items.length === 0 ? (
                <p className="muted">{t('cases.noExecutions')}</p>
              ) : (
                <div className="table-wrap">
                  <table className="table">
                    <thead>
                      <tr>
                        <th>{t('executions.path')}</th>
                        <th>{t('executions.planType')}</th>
                        <th>{t('executions.execNumber')}</th>
                        <th>{t('executions.mode')}</th>
                        <th>{t('executions.colStatus')}</th>
                        <th>{t('executions.executedBy')}</th>
                        <th>{t('executions.executedOn')}</th>
                        <th>{t('executions.linkedIssues')}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {execPage.items.map((row) => (
                        <tr key={row.result_id}>
                          <td>
                            <Link
                              to={`/executions/runs/${row.run_id}/cases/${caseId}`}
                              {...testIdProps(TestIds.caseDetailExecutionLink)}
                            >
                              {row.path}
                            </Link>
                          </td>
                          <td>{planTypeLabel(row.plan_type, t)}</td>
                          <td>{row.exec_number}</td>
                          <td>{row.mode}</td>
                          <td>
                            <StatusBadge status={row.status} />
                          </td>
                          <td>{row.executed_by || '—'}</td>
                          <td>
                            {formatTimestamp(row.executed_on, {
                              timeZone: user?.timezone,
                              instanceTimeZone: authStatus?.default_timezone,
                              locale:
                                user?.locale ?? authStatus?.default_locale,
                            })}
                          </td>
                          <td>{row.linked_issues}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
              <div className="pager">
                <button
                  type="button"
                  className="btn secondary"
                  disabled={execOffset <= 0 || execLoading}
                  onClick={() =>
                    void loadExecutions(Math.max(0, execOffset - execLimit))
                  }
                  {...testIdProps(TestIds.caseDetailExecutionsPrevButton)}
                >
                  {t('common.previous')}
                </button>
                <span
                  className="muted"
                  {...testIdProps(TestIds.caseDetailExecutionsPager)}
                >
                  {execPage.total === 0
                    ? `0 ${t('common.of')} 0`
                    : `${execOffset + 1}–${Math.min(
                        execOffset + execLimit,
                        execPage.total,
                      )} ${t('common.of')} ${execPage.total}`}
                </span>
                <button
                  type="button"
                  className="btn secondary"
                  disabled={
                    execLoading || execOffset + execLimit >= execPage.total
                  }
                  onClick={() => void loadExecutions(execOffset + execLimit)}
                  {...testIdProps(TestIds.caseDetailExecutionsNextButton)}
                >
                  {t('common.next')}
                </button>
              </div>
            </>
          )}
        </section>
      )}

      {tab === 'history' && (
        <section
          className="case-results-history"
          aria-label={t('a11y.resultHistory')}
          {...testIdProps(TestIds.caseDetailHistory)}
        >
          <div
            className="panel case-flaky-panel"
            {...testIdProps(TestIds.caseDetailFlaky)}
          >
            <h3>{t('cases.flakyPanel')}</h3>
            {flakyInfo === 'loading' && (
              <p className="muted">{t('common.loading')}</p>
            )}
            {flakyInfo === 'missing' && (
              <p className="muted">{t('cases.flakyNotListed')}</p>
            )}
            {flakyInfo &&
              flakyInfo !== 'loading' &&
              flakyInfo !== 'missing' && (
                <>
                  <p {...testIdProps(TestIds.caseDetailFlakyScore)}>
                    {t('cases.flakyScore', {
                      score: flakyInfo.flake_score.toFixed(2),
                      stability: (
                        1 - (flakyInfo.instability_score ?? 0)
                      ).toFixed(2),
                    })}
                    {' · '}
                    {flakyInfo.passes}P / {flakyInfo.failures}F ·{' '}
                    {flakyInfo.runs_seen} runs
                  </p>
                  <div
                    className="history-strip"
                    {...testIdProps(TestIds.caseDetailFlakyHistoryStrip)}
                  >
                    {(flakyInfo.history?.length
                      ? flakyInfo.history
                      : flakyInfo.last_statuses.map((s) => ({ status: s }))
                    )
                      .slice(0, 10)
                      .map((h, i) => (
                        <StatusBadge
                          key={`${h.status}-${i}`}
                          status={h.status}
                        />
                      ))}
                  </div>
                </>
              )}
          </div>
          {summary && (
            <div className="meta-row results-summary">
              <span>
                {t('cases.latestStatus')}:{' '}
                {summary.latest_status ? (
                  <StatusBadge status={summary.latest_status} />
                ) : (
                  '—'
                )}
              </span>
              <span>
                {t('cases.totalResults')}: {summary.total_results}
              </span>
              <span>
                {t('executions.passRate')}: {summary.pass_rate.toFixed(0)}%
              </span>
              <span className="muted">
                P{summary.passed} / F{summary.failed} / B{summary.blocked} / S
                {summary.skipped}
              </span>
            </div>
          )}

          <div className="form-row" style={{ marginBottom: '0.75rem' }}>
            <select
              className="filter-input"
              aria-label={t('a11y.filterByStatus')}
              value={filterStatus}
              onChange={(e) => setFilterStatus(e.target.value)}
              {...testIdProps(TestIds.caseDetailResultsStatusFilter)}
            >
              <option value="">{t('cases.allStatuses')}</option>
              <option value="Passed">{t('status.passed')}</option>
              <option value="Failed">{t('status.failed')}</option>
              <option value="Blocked">{t('status.blocked')}</option>
              <option value="Skipped">{t('status.skipped')}</option>
              <option value="Retest">{t('status.retest')}</option>
              <option value="Untested">{t('status.untested')}</option>
            </select>
            <input
              className="search-input"
              placeholder={t('a11y.placeholder.filterByRunId')}
              aria-label={t('a11y.filterByRunId')}
              value={filterRunId}
              onChange={(e) => setFilterRunId(e.target.value)}
              {...testIdProps(TestIds.caseDetailResultsRunFilter)}
            />
            <button
              type="button"
              className="btn secondary"
              disabled={resultsLoading}
              onClick={() => void loadResults(0)}
              {...testIdProps(TestIds.caseDetailResultsApplyButton)}
            >
              {t('cases.applyFilters')}
            </button>
          </div>

          {resultsLoading && !resultsPage ? (
            <p className="muted">{t('cases.loadingResults')}</p>
          ) : !resultsPage || resultsPage.items.length === 0 ? (
            <p className="muted">{t('cases.noResults')}</p>
          ) : (
            <>
              <ol
                className="timeline-list"
                aria-label={t('a11y.caseResultsAcrossRuns')}
              >
                {resultsPage.items.map((h) => (
                  <li key={h.result.id}>
                    <StatusBadge status={h.result.status} />{' '}
                    <strong>{h.run_name || t('cases.runFallback')}</strong>{' '}
                    <span className="muted">
                      {new Date(h.result.executed_at).toLocaleString()}
                      {h.executed_by_name ? ` · ${h.executed_by_name}` : ''}
                      {h.result.case_version != null
                        ? ` · ${t('cases.caseVersion', { n: h.result.case_version })}`
                        : ''}
                      {h.attachment_count > 0
                        ? ` · ${t('cases.attachmentsCount', { n: h.attachment_count })}`
                        : ''}
                      {h.defect_count > 0
                        ? ` · ${t('cases.defectsCount', { n: h.defect_count })}`
                        : ''}
                      {h.result.message ? ` — ${h.result.message}` : ''}
                    </span>
                  </li>
                ))}
              </ol>
              <div className="pager">
                <button
                  type="button"
                  className="btn secondary"
                  disabled={resultsOffset <= 0 || resultsLoading}
                  onClick={() =>
                    void loadResults(Math.max(0, resultsOffset - resultsLimit))
                  }
                  {...testIdProps(TestIds.caseDetailResultsPrevButton)}
                >
                  {t('common.previous')}
                </button>
                <span className="muted">
                  {resultsOffset + 1}–
                  {Math.min(resultsOffset + resultsLimit, resultsPage.total)}{' '}
                  {t('common.of')} {resultsPage.total}
                </span>
                <button
                  type="button"
                  className="btn secondary"
                  disabled={
                    resultsLoading ||
                    resultsOffset + resultsLimit >= resultsPage.total
                  }
                  onClick={() => void loadResults(resultsOffset + resultsLimit)}
                  {...testIdProps(TestIds.caseDetailResultsNextButton)}
                >
                  {t('common.next')}
                </button>
              </div>
            </>
          )}
        </section>
      )}

      {editing && (
        <div
          className="case-edit-sticky"
          role="region"
          aria-label={t('cases.editActions')}
          {...testIdProps(TestIds.caseDetailStickyBar)}
        >
          <div className="case-edit-sticky-inner">
            {dirty ? (
              <span
                className="unsaved-indicator"
                {...testIdProps(TestIds.caseDetailStickyUnsaved)}
              >
                {t('cases.unsavedChanges')}
              </span>
            ) : (
              <span className="muted">{t('cases.noUnsavedChanges')}</span>
            )}
            <div className="case-edit-sticky-actions">
              <button
                type="button"
                className="btn secondary"
                onClick={confirmDiscard}
                disabled={saving}
                {...testIdProps(TestIds.caseDetailCancelButton)}
              >
                {t('common.cancel')}
              </button>
              <button
                type="button"
                className="btn"
                onClick={() => void save()}
                disabled={saving}
                title={saveBtnTitle}
                aria-keyshortcuts={apple ? 'Meta+S' : 'Control+S'}
                {...testIdProps(TestIds.caseDetailSaveButton)}
              >
                {saving ? t('cases.saving') : t('common.save')}
                <span className="save-shortcut-badge" aria-hidden>
                  {saveShortcutLabel}
                </span>
              </button>
            </div>
          </div>
        </div>
      )}
      {confirmDialog}
      <CaseConflictDialog
        open={Boolean(conflict)}
        diffs={
          conflict
            ? conflictDiffs(
                conflict.local,
                snapshotFromDetail(conflict.server),
                Object.fromEntries(fields.map((f) => [f.id, f.name])),
              )
            : []
        }
        choices={conflict?.choices ?? {}}
        serverVersion={conflict?.server.case.version ?? 0}
        onChoice={(id, choice) => {
          setConflict((prev) =>
            prev
              ? { ...prev, choices: { ...prev.choices, [id]: choice } }
              : prev,
          )
        }}
        onClose={() => setConflict(null)}
        onReloadServer={() => {
          if (!conflict) return
          applyDetail(conflict.server)
          setConflict(null)
          setError(null)
        }}
        onKeepLocal={() => {
          if (!conflict) return
          const nextVersion = conflict.server.case.version
          bumpCaseVersion(nextVersion)
          setConflict(null)
          void save({ expectedVersion: nextVersion, forceDirty: true })
        }}
        onApplyMerge={() => {
          if (!conflict) return
          const merged = applyConflictChoices(
            conflict.local,
            snapshotFromDetail(conflict.server),
            conflict.choices,
          )
          applySnapshotToForm(merged)
          const nextVersion = conflict.server.case.version
          bumpCaseVersion(nextVersion)
          setConflict(null)
          void save({
            expectedVersion: nextVersion,
            forceDirty: true,
            snapshot: merged,
          })
        }}
        t={t}
      />
      <Dialog
        open={pickerOpen}
        title={t('cases.insertSharedStep')}
        description={t('cases.insertSharedStepHelp')}
        onClose={() => setPickerOpen(false)}
        panelTestId={TestIds.caseDetailSharedStepPickerPanel}
        footer={
          <button
            type="button"
            className="btn secondary"
            onClick={() => setPickerOpen(false)}
            {...testIdProps(TestIds.caseDetailSharedStepPickerCancel)}
          >
            {t('common.cancel')}
          </button>
        }
      >
        {pickerLoading ? (
          <p className="muted">{t('common.loading')}</p>
        ) : pickerError ? (
          <p
            className="error"
            {...testIdProps(TestIds.caseDetailSharedStepPickerError)}
          >
            {pickerError}
          </p>
        ) : pickerItems.length === 0 ? (
          <p
            className="muted"
            {...testIdProps(TestIds.caseDetailSharedStepPickerEmpty)}
          >
            {t('cases.noSharedSteps')}
          </p>
        ) : (
          <ul className="req-list">
            {pickerItems.map((item, index) => (
              <li key={item.id}>
                <button
                  type="button"
                  className="btn secondary"
                  style={{ width: '100%', textAlign: 'left' }}
                  onClick={() => void insertSharedStep(item)}
                  {...listItemProps(TestIds.caseDetailSharedStepPickerItem, {
                    entityId: item.id,
                    index,
                  })}
                >
                  <strong>{item.name}</strong>
                  <span className="muted" style={{ marginLeft: '0.5rem' }}>
                    {t('sharedSteps.pickerMeta', {
                      lines: item.line_count,
                      usage: item.usage_count,
                    })}
                  </span>
                </button>
              </li>
            ))}
          </ul>
        )}
      </Dialog>
      <Dialog
        open={callPickerOpen}
        title={t('cases.insertCallToTest')}
        description={t('cases.insertCallToTestHelp')}
        onClose={() => setCallPickerOpen(false)}
        panelTestId={TestIds.caseDetailCallToTestPickerPanel}
        footer={
          <button
            type="button"
            className="btn secondary"
            onClick={() => setCallPickerOpen(false)}
            {...testIdProps(TestIds.caseDetailCallToTestPickerCancel)}
          >
            {t('common.cancel')}
          </button>
        }
      >
        {callPickerLoading ? (
          <p className="muted">{t('common.loading')}</p>
        ) : callPickerError ? (
          <p
            className="error"
            {...testIdProps(TestIds.caseDetailCallToTestPickerError)}
          >
            {callPickerError}
          </p>
        ) : (
          <>
            <label
              className="field"
              style={{ display: 'block', marginBottom: '0.75rem' }}
            >
              <span className="sr-only">{t('cases.callToTestSearch')}</span>
              <input
                type="search"
                value={callPickerSearch}
                onChange={(e) => setCallPickerSearch(e.target.value)}
                placeholder={t('cases.callToTestSearch')}
                {...testIdProps(TestIds.caseDetailCallToTestPickerSearch)}
              />
            </label>
            {(() => {
              const q = callPickerSearch.trim().toLowerCase()
              const filtered = callPickerItems.filter((c) => {
                if (!q) return true
                return (
                  c.key.toLowerCase().includes(q) ||
                  c.title.toLowerCase().includes(q)
                )
              })
              if (filtered.length === 0) {
                return (
                  <p
                    className="muted"
                    {...testIdProps(TestIds.caseDetailCallToTestPickerEmpty)}
                  >
                    {t('cases.noCallToTestCases')}
                  </p>
                )
              }
              return (
                <ul className="req-list">
                  {filtered.map((item, index) => (
                    <li key={item.id}>
                      <button
                        type="button"
                        className="btn secondary"
                        style={{ width: '100%', textAlign: 'left' }}
                        onClick={() => insertCallToTest(item)}
                        {...listItemProps(
                          TestIds.caseDetailCallToTestPickerItem,
                          {
                            entityId: item.id,
                            index,
                          },
                        )}
                      >
                        <strong
                          className="badge"
                          style={{ marginRight: '0.5rem' }}
                        >
                          {item.key}
                        </strong>
                        {item.title}
                      </button>
                    </li>
                  ))}
                </ul>
              )
            })()}
          </>
        )}
      </Dialog>
      <ConfirmDialog
        open={blocker.state === 'blocked'}
        title={t('dialog.confirmTitle')}
        message={t('cases.unsavedConfirm')}
        confirmLabel={t('common.confirm')}
        variant="danger"
        onConfirm={() => {
          discardEditing()
          if (blocker.state === 'blocked') blocker.proceed()
        }}
        onCancel={() => {
          if (blocker.state === 'blocked') blocker.reset()
        }}
      />
    </div>
  )
}
