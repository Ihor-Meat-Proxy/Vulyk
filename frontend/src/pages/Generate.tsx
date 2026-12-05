import {
  FormEvent,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from 'react'
import { Link, useSearchParams } from 'react-router-dom'
import {
  api,
  type AutomationRepo,
  type ContextFileRef,
  type DiffFileEntry,
  type DiffPreviewResponse,
  type GeneratedCaseDraft,
  type LlmConfig,
  type LlmContextPreset,
  type LlmContextPreviewItem,
  type LlmContextPreviewResponse,
  type LlmContextSelection,
  type ProjectDocument,
  type RemotePullRequest,
  type Requirement,
  type TestCase,
} from '../api'
import {
  CASE_PICKER_LIMIT,
  CasePicker,
  type PickedCase,
} from '../components/CasePicker'
import { DocsLink } from '../components/DocsLink'
import { LlmCloudDisclosure } from '../components/LlmCloudDisclosure'
import { PermissionEmptyState } from '../components/PermissionEmptyState'
import { useProjectPermissions } from '../hooks/useProjectPermissions'
import { useI18n } from '../i18n'
import { isCloudLlmProvider, resolveLlmConfig } from '../llm/providers'
import { TestIds, listItemProps, testIdProps } from '../testing'

type Props = {
  projectId: string | null
}

const DEFAULT_TOKEN_BUDGET = 8000

function configLabel(
  c: LlmConfig,
  t: (key: string, vars?: Record<string, string | number>) => string,
): string {
  const scope =
    c.project_id == null ? t('common.scopeGlobal') : t('common.scopeProject')
  const def = c.is_default ? t('common.defaultBadge') : ''
  return `${c.name} (${c.provider}/${c.model || '—'}, ${scope}${def})`
}

function repoOptionLabel(repo: AutomationRepo): string {
  const name = repo.name?.trim() || repo.remote_url
  return `${name} (${repo.provider}/${repo.branch})`
}

function linesToPaths(raw: string): string[] {
  return raw
    .split('\n')
    .map((s) => s.trim())
    .filter(Boolean)
}

function pathsToLines(paths: string[]): string {
  return paths.join('\n')
}

function previewItemKey(item: LlmContextPreviewItem): string {
  return `${item.kind}:${item.id ?? ''}:${item.path ?? ''}`
}

export function Generate({ projectId }: Props) {
  const { t } = useI18n()
  const { can } = useProjectPermissions(projectId)
  const canLlm = can('llm_assist')
  const canManageLlm = can('manage_llm_config')
  const [searchParams, setSearchParams] = useSearchParams()

  const [requirements, setRequirements] = useState('')
  const [projectRequirements, setProjectRequirements] = useState<Requirement[]>(
    [],
  )
  const [selectedRequirementIds, setSelectedRequirementIds] = useState<
    string[]
  >([])
  const [contextCases, setContextCases] = useState<PickedCase[]>([])
  const [contextRepoId, setContextRepoId] = useState('')
  const [includePathsText, setIncludePathsText] = useState('')
  const [excludePathsText, setExcludePathsText] = useState('')
  const [filePathsText, setFilePathsText] = useState('')
  const [repoQuery, setRepoQuery] = useState('')
  const [tokenBudget, setTokenBudget] = useState(String(DEFAULT_TOKEN_BUDGET))
  const [contextPreview, setContextPreview] =
    useState<LlmContextPreviewResponse | null>(null)
  const [documents, setDocuments] = useState<ProjectDocument[]>([])
  const [selectedDocumentIds, setSelectedDocumentIds] = useState<string[]>([])
  const [docName, setDocName] = useState('')
  const [docContent, setDocContent] = useState('')
  const [presets, setPresets] = useState<LlmContextPreset[]>([])
  const [presetId, setPresetId] = useState('')
  const [presetName, setPresetName] = useState('')
  const [drafts, setDrafts] = useState<GeneratedCaseDraft[]>([])
  const [code, setCode] = useState('')
  const [contextFiles, setContextFiles] = useState<ContextFileRef[]>([])
  const [framework, setFramework] = useState<'playwright' | 'pytest'>(
    'playwright',
  )
  const [picked, setPicked] = useState<PickedCase[]>([])
  const [configs, setConfigs] = useState<LlmConfig[]>([])
  const [caseConfigId, setCaseConfigId] = useState('')
  const [codeConfigId, setCodeConfigId] = useState('')
  const [linkedRepos, setLinkedRepos] = useState<AutomationRepo[]>([])
  const [repoId, setRepoId] = useState('')
  const [diffRepoId, setDiffRepoId] = useState('')
  const [diffMode, setDiffMode] = useState<'pull' | 'branch'>('pull')
  const [pulls, setPulls] = useState<RemotePullRequest[]>([])
  const [pullNumber, setPullNumber] = useState('')
  const [baseRef, setBaseRef] = useState('main')
  const [headRef, setHeadRef] = useState('')
  const [diffPreview, setDiffPreview] = useState<DiffPreviewResponse | null>(
    null,
  )
  const [excludedPaths, setExcludedPaths] = useState<string[]>([])
  const [diffDrafts, setDiffDrafts] = useState<GeneratedCaseDraft[]>([])
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [notice, setNotice] = useState<string | null>(null)
  const [persistedDraftCount, setPersistedDraftCount] = useState(0)
  const [resultsFocusToken, setResultsFocusToken] = useState(0)
  const [resultsTarget, setResultsTarget] = useState<
    'cases' | 'diff' | 'code' | null
  >(null)
  const casesResultsRef = useRef<HTMLDivElement>(null)
  const diffResultsRef = useRef<HTMLDivElement>(null)
  const codeResultsRef = useRef<HTMLDivElement>(null)

  const revealResults = useCallback((target: 'cases' | 'diff' | 'code') => {
    setResultsTarget(target)
    setResultsFocusToken((n) => n + 1)
  }, [])

  useEffect(() => {
    if (!resultsFocusToken || !resultsTarget) return
    const el =
      resultsTarget === 'cases'
        ? casesResultsRef.current
        : resultsTarget === 'diff'
          ? diffResultsRef.current
          : codeResultsRef.current
    if (!el) return
    el.scrollIntoView({ behavior: 'smooth', block: 'nearest' })
    el.focus({ preventScroll: true })
  }, [resultsFocusToken, resultsTarget])

  const scrollToSection = (id: string) => {
    document.getElementById(id)?.scrollIntoView({
      behavior: 'smooth',
      block: 'start',
    })
  }

  const refreshDocumentsAndPresets = async (pid: string) => {
    const [docs, presetList] = await Promise.all([
      api.listProjectDocuments(pid).catch(() => [] as ProjectDocument[]),
      api.listLlmContextPresets(pid).catch(() => [] as LlmContextPreset[]),
    ])
    setDocuments(docs)
    setPresets(presetList)
  }

  useEffect(() => {
    if (!projectId) return
    void api.listLlmConfigs(projectId).then((list) => {
      setConfigs(list)
      const def =
        list.find((c) => c.project_id === projectId && c.is_default) ??
        list.find((c) => c.is_default) ??
        list[0]
      if (def) {
        setCaseConfigId((cur) => cur || def.id)
        setCodeConfigId((cur) => cur || def.id)
      }
    })
    void api
      .listAutomationReposForProject(projectId)
      .then((list) => {
        setLinkedRepos(list)
        const preferred =
          list.find((r) => r.is_default)?.id ?? list[0]?.id ?? ''
        setRepoId((cur) => {
          if (cur && list.some((r) => r.id === cur)) return cur
          return preferred
        })
        setDiffRepoId((cur) => {
          if (cur && list.some((r) => r.id === cur)) return cur
          return preferred
        })
        setContextRepoId((cur) => {
          if (cur && list.some((r) => r.id === cur)) return cur
          return preferred
        })
        const def = list.find((r) => r.id === preferred)
        if (def?.branch) setBaseRef(def.branch)
      })
      .catch(() => {
        setLinkedRepos([])
        setRepoId('')
        setDiffRepoId('')
        setContextRepoId('')
      })
    void api
      .listRequirements(projectId)
      .then(setProjectRequirements)
      .catch(() => setProjectRequirements([]))
    void refreshDocumentsAndPresets(projectId)
  }, [projectId])

  useEffect(() => {
    if (!diffRepoId || diffMode !== 'pull') {
      setPulls([])
      setPullNumber('')
      return
    }
    let cancelled = false
    void api
      .listAutomationRepoPulls(diffRepoId)
      .then((list) => {
        if (cancelled) return
        setPulls(list)
        setPullNumber((cur) => {
          if (cur && list.some((p) => String(p.number) === cur)) return cur
          return list[0] ? String(list[0].number) : ''
        })
      })
      .catch(() => {
        if (!cancelled) {
          setPulls([])
          setPullNumber('')
        }
      })
    return () => {
      cancelled = true
    }
  }, [diffRepoId, diffMode])

  // Prefill from Cases page: ?cases=id1,id2
  useEffect(() => {
    if (!projectId) return
    const raw = searchParams.get('cases')
    if (!raw) return
    const ids = raw
      .split(',')
      .map((s) => s.trim())
      .filter(Boolean)
    if (ids.length === 0) return
    let cancelled = false
    void (async () => {
      try {
        const page = await api.listCases(projectId, {
          limit: CASE_PICKER_LIMIT,
        })
        if (cancelled) return
        const map = new Map(page.items.map((c: TestCase) => [c.id, c]))
        const next: PickedCase[] = []
        let fetchedExtra = 0
        for (const id of ids) {
          let c = map.get(id)
          if (!c) {
            // Prefill IDs can sit past the soft list cap — resolve by id (review #45).
            try {
              const detail = await api.getCase(projectId, id)
              c = detail.case
              fetchedExtra += 1
            } catch {
              continue
            }
          }
          next.push({ id: c.id, key: c.key, title: c.title })
        }
        if (cancelled) return
        if (next.length) setPicked(next)
        if (page.total > page.items.length || fetchedExtra > 0) {
          setNotice(
            t('generate.casesTruncatedPrefill', {
              shown: page.items.length,
              total: page.total,
              limit: CASE_PICKER_LIMIT,
            }),
          )
        }
        setSearchParams({}, { replace: true })
      } catch {
        /* ignore — user can pick manually */
      }
    })()
    return () => {
      cancelled = true
    }
  }, [projectId, searchParams, setSearchParams, t])

  const modelOptions = useMemo(() => configs, [configs])

  const buildContextSelection = (): LlmContextSelection => {
    const budget = Number(tokenBudget)
    const filePaths = linesToPaths(filePathsText)
    return {
      requirements_text: requirements,
      requirement_ids: selectedRequirementIds,
      case_ids: contextCases.map((c) => c.id),
      repo_id: contextRepoId || null,
      file_paths: filePaths,
      include_paths: filePaths.length ? [] : linesToPaths(includePathsText),
      exclude_paths: filePaths.length ? [] : linesToPaths(excludePathsText),
      repo_query: repoQuery.trim() || null,
      document_ids: selectedDocumentIds,
      token_budget: Number.isFinite(budget) && budget > 0 ? budget : null,
    }
  }

  const applyPresetPayload = async (
    payload: LlmContextSelection,
    pid: string,
  ) => {
    setRequirements(payload.requirements_text ?? '')
    setSelectedRequirementIds(payload.requirement_ids ?? [])
    setContextRepoId(payload.repo_id ?? '')
    setFilePathsText(pathsToLines(payload.file_paths ?? []))
    setIncludePathsText(pathsToLines(payload.include_paths ?? []))
    setExcludePathsText(pathsToLines(payload.exclude_paths ?? []))
    setRepoQuery(payload.repo_query ?? '')
    setSelectedDocumentIds(payload.document_ids ?? [])
    setTokenBudget(String(payload.token_budget ?? DEFAULT_TOKEN_BUDGET))
    setContextPreview(null)

    const caseIds = payload.case_ids ?? []
    if (caseIds.length === 0) {
      setContextCases([])
      return
    }
    const next: PickedCase[] = []
    for (const id of caseIds) {
      try {
        const detail = await api.getCase(pid, id)
        next.push({
          id: detail.case.id,
          key: detail.case.key,
          title: detail.case.title,
        })
      } catch {
        /* skip missing */
      }
    }
    setContextCases(next)
  }

  const onPreviewContext = async () => {
    if (!projectId) return
    setBusy(true)
    setError(null)
    setNotice(null)
    try {
      const preview = await api.previewLlmContext(
        projectId,
        buildContextSelection(),
      )
      setContextPreview(preview)
      setNotice(
        t('generate.contextPreviewNotice', {
          items: String(preview.items.length),
          tokens: String(preview.selected_approx_tokens),
          budget: String(preview.token_budget),
        }),
      )
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const toggleRequirement = (id: string) => {
    setSelectedRequirementIds((cur) =>
      cur.includes(id) ? cur.filter((x) => x !== id) : [...cur, id],
    )
    setContextPreview(null)
  }

  const toggleDocument = (id: string) => {
    setSelectedDocumentIds((cur) =>
      cur.includes(id) ? cur.filter((x) => x !== id) : [...cur, id],
    )
    setContextPreview(null)
  }

  const togglePreviewItem = (item: LlmContextPreviewItem) => {
    if (item.kind === 'requirements_text') {
      if (item.selected) setRequirements('')
      setContextPreview(null)
      return
    }
    if (item.kind === 'requirement' && item.id) {
      toggleRequirement(item.id)
      return
    }
    if (item.kind === 'case' && item.id) {
      setContextCases((cur) => {
        if (item.selected) return cur.filter((c) => c.id !== item.id)
        if (cur.some((c) => c.id === item.id)) return cur
        return [
          ...cur,
          {
            id: item.id!,
            key: item.path ?? item.id!,
            title: item.title ?? item.path ?? item.id!,
          },
        ]
      })
      setContextPreview(null)
      return
    }
    if (item.kind === 'document' && item.id) {
      toggleDocument(item.id)
      return
    }
    if (item.kind === 'repo_file' && item.path) {
      const path = item.path
      if (item.selected) {
        const explicit = linesToPaths(filePathsText)
        if (explicit.length > 0) {
          setFilePathsText(pathsToLines(explicit.filter((p) => p !== path)))
        } else {
          const excluded = new Set(linesToPaths(excludePathsText))
          excluded.add(path)
          setExcludePathsText(pathsToLines([...excluded]))
        }
      } else {
        const excluded = linesToPaths(excludePathsText).filter(
          (p) => p !== path,
        )
        setExcludePathsText(pathsToLines(excluded))
        const explicit = linesToPaths(filePathsText)
        if (explicit.length > 0 && !explicit.includes(path)) {
          setFilePathsText(pathsToLines([...explicit, path]))
        }
      }
      setContextPreview(null)
    }
  }

  const onUploadDocument = async () => {
    if (!projectId) return
    const name = docName.trim()
    const content = docContent.trim()
    if (!name || !content) {
      setError(t('generate.documentNeedNameContent'))
      return
    }
    setBusy(true)
    setError(null)
    try {
      const lower = name.toLowerCase()
      const contentType = lower.endsWith('.md') ? 'text/markdown' : 'text/plain'
      const created = await api.createProjectDocument(projectId, {
        name,
        content_type: contentType,
        content,
      })
      setDocuments((cur) => [created, ...cur])
      setSelectedDocumentIds((cur) =>
        cur.includes(created.id) ? cur : [...cur, created.id],
      )
      setDocName('')
      setDocContent('')
      setContextPreview(null)
      setNotice(t('generate.documentUploaded', { name: created.name }))
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const onDocumentFile = async (file: File | null) => {
    if (!file) return
    const text = await file.text()
    setDocName(file.name)
    setDocContent(text)
  }

  const onDeleteDocument = async (id: string) => {
    if (!projectId) return
    setBusy(true)
    setError(null)
    try {
      await api.deleteProjectDocument(projectId, id)
      setDocuments((cur) => cur.filter((d) => d.id !== id))
      setSelectedDocumentIds((cur) => cur.filter((x) => x !== id))
      setContextPreview(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const onSavePreset = async () => {
    if (!projectId) return
    const name = presetName.trim()
    if (!name) {
      setError(t('generate.presetNeedName'))
      return
    }
    setBusy(true)
    setError(null)
    try {
      const created = await api.createLlmContextPreset(projectId, {
        name,
        payload: buildContextSelection(),
      })
      setPresets((cur) =>
        [...cur.filter((p) => p.id !== created.id), created].sort((a, b) =>
          a.name.localeCompare(b.name),
        ),
      )
      setPresetId(created.id)
      setPresetName('')
      setNotice(t('generate.presetSaved', { name: created.name }))
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const onLoadPreset = async () => {
    if (!projectId || !presetId) return
    const preset = presets.find((p) => p.id === presetId)
    if (!preset) return
    setBusy(true)
    setError(null)
    try {
      await applyPresetPayload(preset.payload, projectId)
      setNotice(t('generate.presetLoaded', { name: preset.name }))
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const onDeletePreset = async () => {
    if (!projectId || !presetId) return
    setBusy(true)
    setError(null)
    try {
      await api.deleteLlmContextPreset(projectId, presetId)
      setPresets((cur) => cur.filter((p) => p.id !== presetId))
      setPresetId('')
      setNotice(t('generate.presetDeleted'))
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const onGenerateCases = async (e: FormEvent) => {
    e.preventDefault()
    if (!projectId) return
    const selection = buildContextSelection()
    if (
      !selection.requirements_text?.trim() &&
      !selection.requirement_ids?.length &&
      !selection.case_ids?.length &&
      !selection.document_ids?.length &&
      !selection.repo_id
    ) {
      setError(t('generate.needContext'))
      return
    }
    setBusy(true)
    setError(null)
    setNotice(null)
    try {
      const res = await api.generateCases(projectId, {
        ...selection,
        count: 3,
        persist: true,
        config_id: caseConfigId || undefined,
      })
      setDrafts(res.drafts)
      setPersistedDraftCount(res.persisted.length)
      setNotice(
        t('generate.casesNotice', {
          count: String(res.drafts.length),
          provider: res.provider,
          model: res.model,
          persisted: String(res.persisted.length),
        }),
      )
      revealResults('cases')
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const restDiffRepos = useMemo(
    () =>
      linkedRepos.filter((r) =>
        ['github', 'gitlab', 'forgejo', 'gitea'].includes(r.provider),
      ),
    [linkedRepos],
  )

  const toggleExcludePath = (path: string) => {
    setExcludedPaths((cur) =>
      cur.includes(path) ? cur.filter((p) => p !== path) : [...cur, path],
    )
  }

  const onPreviewDiff = async () => {
    if (!projectId || !diffRepoId) return
    setBusy(true)
    setError(null)
    setNotice(null)
    try {
      const body =
        diffMode === 'pull'
          ? {
              repo_id: diffRepoId,
              pull_number: Number(pullNumber),
              exclude_paths: excludedPaths,
            }
          : {
              repo_id: diffRepoId,
              base_ref: baseRef,
              head_ref: headRef,
              exclude_paths: excludedPaths,
            }
      const preview = await api.previewDiff(projectId, body)
      setDiffPreview(preview)
      setNotice(
        t('generate.diffPreviewNotice', {
          files: String(preview.files.length),
          tokens: String(preview.selected_approx_tokens),
          budget: String(preview.token_budget),
        }),
      )
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const onGenerateFromDiff = async (e: FormEvent) => {
    e.preventDefault()
    if (!projectId || !diffRepoId) return
    setBusy(true)
    setError(null)
    setNotice(null)
    try {
      const body =
        diffMode === 'pull'
          ? {
              repo_id: diffRepoId,
              pull_number: Number(pullNumber),
              exclude_paths: excludedPaths,
              persist: true,
              count: 3,
              config_id: caseConfigId || undefined,
            }
          : {
              repo_id: diffRepoId,
              base_ref: baseRef,
              head_ref: headRef,
              exclude_paths: excludedPaths,
              persist: true,
              count: 3,
              config_id: caseConfigId || undefined,
            }
      const res = await api.generateCasesFromDiff(projectId, body)
      setDiffDrafts(res.drafts)
      setPersistedDraftCount(res.persisted.length)
      setNotice(
        t('generate.diffCasesNotice', {
          count: String(res.drafts.length),
          provider: res.provider,
          model: res.model,
          persisted: String(res.persisted.length),
          ref: res.pull_number
            ? `#${res.pull_number}`
            : `${res.base_ref}…${res.head_ref}`,
          sha: res.head_sha ? res.head_sha.slice(0, 8) : '—',
        }),
      )
      revealResults('diff')
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const onGenerateCode = async (e: FormEvent) => {
    e.preventDefault()
    if (!projectId) return
    if (picked.length === 0) {
      setError(t('generate.needCases'))
      return
    }
    setBusy(true)
    setError(null)
    setNotice(null)
    try {
      const res = await api.generateCode(projectId, {
        case_ids: picked.map((c) => c.id),
        framework,
        config_id: codeConfigId || undefined,
        ...(repoId ? { repo_id: repoId } : {}),
      })
      setCode(res.code)
      setContextFiles(res.context_files ?? [])
      setNotice(
        t('generate.codeNotice', {
          provider: res.provider,
          model: res.model,
        }),
      )
      revealResults('code')
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const downloadCode = () => {
    const ext = framework === 'pytest' ? 'py' : 'ts'
    const blob = new Blob([code], { type: 'text/plain;charset=utf-8' })
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = `generated-automation.${ext}`
    a.click()
    URL.revokeObjectURL(url)
  }

  if (!projectId) {
    return <p className="muted">{t('generate.selectProject')}</p>
  }

  if (!canLlm) {
    return (
      <PermissionEmptyState
        message={t('generate.noPermission')}
        permission="llm_assist"
        docsTo="/docs/ai"
        docsTestIdSuffix="generate"
      />
    )
  }

  const caseProvider =
    resolveLlmConfig(configs, projectId, caseConfigId)?.provider ?? null
  const codeProvider =
    resolveLlmConfig(configs, projectId, codeConfigId)?.provider ?? null
  // Prefer whichever selected model is cloud so the banner stays visible.
  const activeProvider =
    (isCloudLlmProvider(caseProvider) ? caseProvider : null) ??
    (isCloudLlmProvider(codeProvider) ? codeProvider : null) ??
    caseProvider ??
    codeProvider

  return (
    <div className="generate-page" {...testIdProps(TestIds.generatePage)}>
      <header className="panel-header">
        <h2>{t('generate.title')}</h2>
        <p className="muted">
          {t('generate.subtitle')}{' '}
          <DocsLink to="/docs/ai" testIdSuffix="generate" />
        </p>
      </header>

      <LlmCloudDisclosure
        provider={activeProvider}
        showProvider={canManageLlm}
      />

      <div
        className="generate-status"
        role="status"
        aria-live="polite"
        aria-atomic="true"
        {...testIdProps(TestIds.generateStatus)}
      >
        {busy && <p className="muted">{t('generate.busy')}</p>}
        {error && (
          <p className="error" {...testIdProps(TestIds.generateError)}>
            {error}
          </p>
        )}
        {notice && !error && (
          <p className="notice" {...testIdProps(TestIds.generateNotice)}>
            {notice}
          </p>
        )}
        {persistedDraftCount > 0 && (
          <p className="notice">
            <Link
              to="/review"
              {...testIdProps(TestIds.generateReviewQueueLink)}
            >
              {t('generate.reviewDraftsLink', {
                count: String(persistedDraftCount),
              })}
            </Link>
          </p>
        )}
      </div>

      <nav
        className="generate-section-nav"
        aria-label={t('generate.sectionNav')}
        {...testIdProps(TestIds.generateSectionNav)}
      >
        <button
          type="button"
          className="btn secondary tiny"
          onClick={() => scrollToSection('generate-section-context')}
          {...testIdProps(TestIds.generateSectionNavContext)}
        >
          {t('generate.casesFromRequirements')}
        </button>
        <button
          type="button"
          className="btn secondary tiny"
          onClick={() => scrollToSection('generate-section-diff')}
          {...testIdProps(TestIds.generateSectionNavDiff)}
        >
          {t('generate.casesFromDiff')}
        </button>
        <button
          type="button"
          className="btn secondary tiny"
          onClick={() => scrollToSection('generate-section-code')}
          {...testIdProps(TestIds.generateSectionNavCode)}
        >
          {t('generate.automationCode')}
        </button>
      </nav>

      <section
        id="generate-section-context"
        className="admin-section"
        {...testIdProps(TestIds.generateContextSection)}
      >
        <h3>{t('generate.casesFromRequirements')}</h3>
        <p className="muted">{t('generate.contextHelp')}</p>
        <form className="stack-form" onSubmit={(e) => void onGenerateCases(e)}>
          <label className="field">
            <span>{t('generate.model')}</span>
            <select
              value={caseConfigId}
              onChange={(e) => setCaseConfigId(e.target.value)}
              aria-label={t('generate.model')}
              {...testIdProps(TestIds.generateModelSelect)}
            >
              {modelOptions.length === 0 && (
                <option value="">{t('generate.mockFallback')}</option>
              )}
              {modelOptions.map((c) => (
                <option key={c.id} value={c.id}>
                  {configLabel(c, t)}
                </option>
              ))}
            </select>
          </label>

          <div className="form-row">
            <label className="field">
              <span>{t('generate.presetSelect')}</span>
              <select
                value={presetId}
                onChange={(e) => setPresetId(e.target.value)}
                {...testIdProps(TestIds.generatePresetSelect)}
              >
                <option value="">{t('generate.presetNone')}</option>
                {presets.map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.name}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>{t('generate.presetName')}</span>
              <input
                value={presetName}
                onChange={(e) => setPresetName(e.target.value)}
                placeholder={t('generate.presetNamePlaceholder')}
                {...testIdProps(TestIds.generatePresetNameInput)}
              />
            </label>
          </div>
          <div className="form-row">
            <button
              type="button"
              className="btn secondary"
              disabled={busy || !presetId}
              onClick={() => void onLoadPreset()}
              {...testIdProps(TestIds.generatePresetLoadButton)}
            >
              {t('generate.presetLoad')}
            </button>
            <button
              type="button"
              className="btn secondary"
              disabled={busy}
              onClick={() => void onSavePreset()}
              {...testIdProps(TestIds.generatePresetSaveButton)}
            >
              {t('generate.presetSave')}
            </button>
            <button
              type="button"
              className="btn secondary"
              disabled={busy || !presetId}
              onClick={() => void onDeletePreset()}
              {...testIdProps(TestIds.generatePresetDeleteButton)}
            >
              {t('generate.presetDelete')}
            </button>
          </div>

          <label className="field">
            <span>{t('generate.requirementsText')}</span>
            <textarea
              rows={5}
              value={requirements}
              onChange={(e) => {
                setRequirements(e.target.value)
                setContextPreview(null)
              }}
              placeholder={t('generate.requirementsPlaceholder')}
              {...testIdProps(TestIds.generateRequirementsInput)}
            />
          </label>

          <div className="field">
            <span className="field-label">
              {t('generate.pickRequirements')}
            </span>
            {projectRequirements.length === 0 ? (
              <p className="muted">{t('generate.requirementsNone')}</p>
            ) : (
              <ul
                className="plain-list"
                {...testIdProps(TestIds.generateRequirementList)}
              >
                {projectRequirements.map((req, index) => (
                  <li key={req.id}>
                    <label className="check-row">
                      <input
                        type="checkbox"
                        checked={selectedRequirementIds.includes(req.id)}
                        onChange={() => toggleRequirement(req.id)}
                        {...listItemProps(TestIds.generateRequirementCheckbox, {
                          entityId: req.id,
                          entityKey: req.external_key ?? req.id,
                          index,
                        })}
                      />
                      <span>
                        {req.external_key ? (
                          <code>{req.external_key}</code>
                        ) : null}{' '}
                        {req.title}
                      </span>
                    </label>
                  </li>
                ))}
              </ul>
            )}
          </div>

          <div
            className="generate-case-picker"
            {...testIdProps(TestIds.generateContextCasePicker)}
          >
            <span className="field-label">
              {t('generate.pickExampleCases')}
            </span>
            <CasePicker
              projectId={projectId}
              selected={contextCases}
              onChange={(next) => {
                setContextCases(next)
                setContextPreview(null)
              }}
              rootTestId={TestIds.generateContextCasesPicker}
            />
          </div>

          <label className="field">
            <span>{t('generate.contextRepo')}</span>
            <select
              value={contextRepoId}
              onChange={(e) => {
                setContextRepoId(e.target.value)
                setContextPreview(null)
              }}
              {...testIdProps(TestIds.generateContextRepoSelect)}
            >
              <option value="">{t('generate.contextRepoNone')}</option>
              {linkedRepos.map((repo) => (
                <option key={repo.id} value={repo.id}>
                  {repoOptionLabel(repo)}
                </option>
              ))}
            </select>
            <span className="muted" style={{ fontSize: '0.85rem' }}>
              {t('generate.contextRepoHint')}
            </span>
          </label>

          {contextRepoId ? (
            <>
              <label className="field">
                <span>{t('generate.contextFilePaths')}</span>
                <textarea
                  rows={3}
                  value={filePathsText}
                  onChange={(e) => {
                    setFilePathsText(e.target.value)
                    setContextPreview(null)
                  }}
                  placeholder={t('generate.contextPathsPlaceholder')}
                  {...testIdProps(TestIds.generateContextFilePaths)}
                />
              </label>
              <div className="form-row">
                <label className="field">
                  <span>{t('generate.contextIncludePaths')}</span>
                  <textarea
                    rows={3}
                    value={includePathsText}
                    onChange={(e) => {
                      setIncludePathsText(e.target.value)
                      setContextPreview(null)
                    }}
                    placeholder={t('generate.contextPathsPlaceholder')}
                    disabled={linesToPaths(filePathsText).length > 0}
                    {...testIdProps(TestIds.generateContextIncludePaths)}
                  />
                </label>
                <label className="field">
                  <span>{t('generate.contextExcludePaths')}</span>
                  <textarea
                    rows={3}
                    value={excludePathsText}
                    onChange={(e) => {
                      setExcludePathsText(e.target.value)
                      setContextPreview(null)
                    }}
                    placeholder={t('generate.contextPathsPlaceholder')}
                    disabled={linesToPaths(filePathsText).length > 0}
                    {...testIdProps(TestIds.generateContextExcludePaths)}
                  />
                </label>
              </div>
              <label className="field">
                <span>{t('generate.contextRepoQuery')}</span>
                <input
                  value={repoQuery}
                  onChange={(e) => {
                    setRepoQuery(e.target.value)
                    setContextPreview(null)
                  }}
                  placeholder={t('generate.contextRepoQueryPlaceholder')}
                  {...testIdProps(TestIds.generateContextRepoQuery)}
                />
              </label>
            </>
          ) : null}

          <div className="field">
            <span className="field-label">{t('generate.documents')}</span>
            <p className="muted">{t('generate.documentsHelp')}</p>
            <ul
              className="plain-list"
              {...testIdProps(TestIds.generateDocumentList)}
            >
              {documents.map((doc, index) => (
                <li key={doc.id}>
                  <label className="check-row">
                    <input
                      type="checkbox"
                      checked={selectedDocumentIds.includes(doc.id)}
                      onChange={() => toggleDocument(doc.id)}
                      {...listItemProps(TestIds.generateDocumentCheckbox, {
                        entityId: doc.id,
                        entityKey: doc.name,
                        index,
                      })}
                    />
                    <span>
                      {doc.name}{' '}
                      <span className="muted">
                        · {doc.content_type} · {doc.size_bytes} B
                      </span>
                    </span>
                  </label>
                  <button
                    type="button"
                    className="btn secondary tiny"
                    disabled={busy}
                    onClick={() => void onDeleteDocument(doc.id)}
                    {...listItemProps(TestIds.generateDocumentDeleteButton, {
                      entityId: doc.id,
                      index,
                    })}
                  >
                    {t('common.delete')}
                  </button>
                </li>
              ))}
              {documents.length === 0 && (
                <li className="muted">{t('generate.documentsEmpty')}</li>
              )}
            </ul>
            <div className="form-row">
              <label className="field">
                <span>{t('generate.documentName')}</span>
                <input
                  value={docName}
                  onChange={(e) => setDocName(e.target.value)}
                  {...testIdProps(TestIds.generateDocumentUploadName)}
                />
              </label>
              <label className="field">
                <span>{t('generate.documentFile')}</span>
                <input
                  type="file"
                  accept=".txt,.md,text/plain,text/markdown"
                  onChange={(e) =>
                    void onDocumentFile(e.target.files?.[0] ?? null)
                  }
                  {...testIdProps(TestIds.generateDocumentFileInput)}
                />
              </label>
            </div>
            <label className="field">
              <span>{t('generate.documentContent')}</span>
              <textarea
                rows={4}
                value={docContent}
                onChange={(e) => setDocContent(e.target.value)}
                placeholder={t('generate.documentContentPlaceholder')}
                {...testIdProps(TestIds.generateDocumentUploadContent)}
              />
            </label>
            <button
              type="button"
              className="btn secondary"
              disabled={busy}
              onClick={() => void onUploadDocument()}
              {...testIdProps(TestIds.generateDocumentUploadButton)}
            >
              {t('generate.documentUpload')}
            </button>
          </div>

          <label className="field">
            <span>{t('generate.tokenBudget')}</span>
            <input
              type="number"
              min={500}
              step={500}
              value={tokenBudget}
              onChange={(e) => {
                setTokenBudget(e.target.value)
                setContextPreview(null)
              }}
              {...testIdProps(TestIds.generateContextTokenBudget)}
            />
          </label>

          <div className="form-row">
            <button
              type="button"
              className="btn secondary"
              disabled={busy}
              onClick={() => void onPreviewContext()}
              {...testIdProps(TestIds.generateContextPreviewButton)}
            >
              {t('generate.contextPreview')}
            </button>
            <button
              type="submit"
              disabled={busy}
              {...testIdProps(TestIds.generateSubmitButton)}
            >
              {t('generate.generateDrafts')}
            </button>
          </div>

          {contextPreview && (
            <>
              <p
                className="muted"
                {...testIdProps(TestIds.generateContextBudget)}
              >
                {t('generate.contextBudget', {
                  selected: String(contextPreview.selected_approx_tokens),
                  total: String(contextPreview.total_approx_tokens),
                  budget: String(contextPreview.token_budget),
                })}
              </p>
              <ul
                className="plain-list"
                {...testIdProps(TestIds.generateContextItemList)}
              >
                {contextPreview.items.map((item, index) => (
                  <li key={previewItemKey(item)}>
                    <label className="check-row">
                      <input
                        type="checkbox"
                        checked={item.selected}
                        onChange={() => togglePreviewItem(item)}
                        {...listItemProps(TestIds.generateContextItemCheckbox, {
                          entityId: item.id ?? item.path ?? item.kind,
                          entityKey: item.path ?? item.kind,
                          index,
                        })}
                      />
                      <span>
                        <code>{item.kind}</code>
                        {item.path ? (
                          <>
                            {' '}
                            · <code>{item.path}</code>
                          </>
                        ) : null}
                        {item.title ? <> — {item.title}</> : null}
                        <span className="muted">
                          {' '}
                          · ~{item.approx_tokens} tok
                          {item.truncated
                            ? ` · ${t('generate.truncated')}`
                            : ''}
                        </span>
                      </span>
                    </label>
                  </li>
                ))}
              </ul>
            </>
          )}
        </form>
        {drafts.length > 0 && (
          <div
            ref={casesResultsRef}
            className="generate-results"
            tabIndex={-1}
            aria-label={t('generate.resultsHeading')}
            {...testIdProps(TestIds.generateCasesResults)}
          >
            <h4>{t('generate.resultsHeading')}</h4>
            <ul className="plain-list">
              {drafts.map((d) => (
                <li key={d.key}>
                  <strong>{d.key}</strong> — {d.title}
                </li>
              ))}
            </ul>
          </div>
        )}
      </section>

      <section
        id="generate-section-diff"
        className="admin-section"
        {...testIdProps(TestIds.generateDiffSection)}
      >
        <h3>{t('generate.casesFromDiff')}</h3>
        <p className="muted">{t('generate.casesFromDiffHelp')}</p>
        {restDiffRepos.length === 0 ? (
          <p className="muted">{t('generate.diffRepoNone')}</p>
        ) : (
          <form
            className="stack-form"
            onSubmit={(e) => void onGenerateFromDiff(e)}
          >
            <label className="field">
              <span>{t('generate.repoPicker')}</span>
              <select
                value={diffRepoId}
                onChange={(e) => {
                  setDiffRepoId(e.target.value)
                  setDiffPreview(null)
                  setExcludedPaths([])
                }}
                {...testIdProps(TestIds.generateDiffRepoSelect)}
              >
                {restDiffRepos.map((repo) => (
                  <option key={repo.id} value={repo.id}>
                    {repoOptionLabel(repo)}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>{t('generate.diffMode')}</span>
              <select
                value={diffMode}
                onChange={(e) => {
                  setDiffMode(e.target.value as 'pull' | 'branch')
                  setDiffPreview(null)
                }}
                {...testIdProps(TestIds.generateDiffModeSelect)}
              >
                <option value="pull">{t('generate.diffModePull')}</option>
                <option value="branch">{t('generate.diffModeBranch')}</option>
              </select>
            </label>
            {diffMode === 'pull' ? (
              <label className="field">
                <span>{t('generate.diffPull')}</span>
                <select
                  value={pullNumber}
                  onChange={(e) => {
                    setPullNumber(e.target.value)
                    setDiffPreview(null)
                  }}
                  required
                  {...testIdProps(TestIds.generateDiffPullSelect)}
                >
                  {pulls.length === 0 && (
                    <option value="">{t('generate.diffPullEmpty')}</option>
                  )}
                  {pulls.map((p) => (
                    <option key={p.number} value={p.number}>
                      #{p.number} {p.title} ({p.source_branch} →{' '}
                      {p.target_branch})
                    </option>
                  ))}
                </select>
              </label>
            ) : (
              <div className="form-row">
                <label className="field">
                  <span>{t('generate.diffBase')}</span>
                  <input
                    value={baseRef}
                    onChange={(e) => setBaseRef(e.target.value)}
                    required
                    {...testIdProps(TestIds.generateDiffBaseInput)}
                  />
                </label>
                <label className="field">
                  <span>{t('generate.diffHead')}</span>
                  <input
                    value={headRef}
                    onChange={(e) => setHeadRef(e.target.value)}
                    required
                    {...testIdProps(TestIds.generateDiffHeadInput)}
                  />
                </label>
              </div>
            )}
            <div className="form-row">
              <button
                type="button"
                className="btn secondary"
                disabled={
                  busy ||
                  !diffRepoId ||
                  (diffMode === 'pull' ? !pullNumber : !headRef.trim())
                }
                onClick={() => void onPreviewDiff()}
                {...testIdProps(TestIds.generateDiffPreviewButton)}
              >
                {t('generate.diffPreview')}
              </button>
              <button
                type="submit"
                disabled={
                  busy ||
                  !diffRepoId ||
                  (diffMode === 'pull' ? !pullNumber : !headRef.trim())
                }
                {...testIdProps(TestIds.generateDiffSubmitButton)}
              >
                {t('generate.diffGenerate')}
              </button>
            </div>
            {diffPreview && (
              <>
                <p
                  className="muted"
                  {...testIdProps(TestIds.generateDiffBudget)}
                >
                  {t('generate.diffBudget', {
                    selected: String(diffPreview.selected_approx_tokens),
                    total: String(diffPreview.total_approx_tokens),
                    budget: String(diffPreview.token_budget),
                    sha: diffPreview.head_sha
                      ? diffPreview.head_sha.slice(0, 8)
                      : '—',
                  })}
                </p>
                <ul
                  className="plain-list"
                  {...testIdProps(TestIds.generateDiffFileList)}
                >
                  {diffPreview.files.map((f: DiffFileEntry, index) => (
                    <li key={f.path}>
                      <label className="check-row">
                        <input
                          type="checkbox"
                          checked={!excludedPaths.includes(f.path)}
                          onChange={() => toggleExcludePath(f.path)}
                          {...listItemProps(TestIds.generateDiffFileCheckbox, {
                            entityId: f.path,
                            entityKey: f.path,
                            index,
                          })}
                        />
                        <code>{f.path}</code>
                        <span className="muted">
                          {' '}
                          · {f.status} · +{f.additions}/-{f.deletions} · ~
                          {f.approx_tokens} tok
                        </span>
                      </label>
                    </li>
                  ))}
                </ul>
              </>
            )}
          </form>
        )}
        {diffDrafts.length > 0 && (
          <div
            ref={diffResultsRef}
            className="generate-results"
            tabIndex={-1}
            aria-label={t('generate.resultsHeading')}
            {...testIdProps(TestIds.generateDiffResults)}
          >
            <h4>{t('generate.resultsHeading')}</h4>
            <ul className="plain-list">
              {diffDrafts.map((d) => (
                <li key={d.key}>
                  <strong>{d.key}</strong> — {d.title}
                </li>
              ))}
            </ul>
          </div>
        )}
      </section>

      <section id="generate-section-code" className="admin-section">
        <h3>{t('generate.automationCode')}</h3>
        <form className="stack-form" onSubmit={(e) => void onGenerateCode(e)}>
          <label className="field">
            <span>{t('generate.model')}</span>
            <select
              value={codeConfigId}
              onChange={(e) => setCodeConfigId(e.target.value)}
              aria-label={t('generate.modelAutomation')}
              {...testIdProps(TestIds.generateCodeModelSelect)}
            >
              {modelOptions.length === 0 && (
                <option value="">{t('generate.mockFallback')}</option>
              )}
              {modelOptions.map((c) => (
                <option key={c.id} value={c.id}>
                  {configLabel(c, t)}
                </option>
              ))}
            </select>
          </label>
          <div
            className="generate-case-picker"
            {...testIdProps(TestIds.generateCasePicker)}
          >
            <span className="field-label">{t('generate.pickCases')}</span>
            <CasePicker
              projectId={projectId}
              selected={picked}
              onChange={setPicked}
            />
          </div>
          <label className="field">
            <span>{t('generate.framework')}</span>
            <select
              value={framework}
              onChange={(e) =>
                setFramework(e.target.value as 'playwright' | 'pytest')
              }
              {...testIdProps(TestIds.generateFrameworkSelect)}
            >
              <option value="playwright">Playwright</option>
              <option value="pytest">pytest</option>
            </select>
          </label>
          {linkedRepos.length > 1 ? (
            <label className="field">
              <span>{t('generate.repoPicker')}</span>
              <select
                value={repoId}
                onChange={(e) => setRepoId(e.target.value)}
                aria-label={t('generate.repoPicker')}
                {...testIdProps(TestIds.generateRepoSelect)}
              >
                {linkedRepos.map((repo) => (
                  <option key={repo.id} value={repo.id}>
                    {repoOptionLabel(repo)}
                  </option>
                ))}
              </select>
              <span className="muted" style={{ fontSize: '0.85rem' }}>
                {t('generate.repoPickerHint')}
              </span>
            </label>
          ) : linkedRepos.length === 0 ? (
            <p className="muted">{t('generate.repoNone')}</p>
          ) : null}
          <button
            type="submit"
            disabled={busy || picked.length === 0}
            {...testIdProps(TestIds.generateCodeSubmitButton)}
          >
            {t('generate.generateCode')}
          </button>
        </form>

        {contextFiles.length > 0 && (
          <div className="context-files">
            <h4>{t('generate.contextFiles')}</h4>
            <ul className="plain-list">
              {contextFiles.map((f) => (
                <li key={f.path}>
                  <code>{f.path}</code>
                  <span className="muted">
                    {' '}
                    · {f.language} · {f.reason} · {f.score.toFixed(2)}
                  </span>
                </li>
              ))}
            </ul>
          </div>
        )}

        {code && (
          <div
            ref={codeResultsRef}
            className="generated-code generate-results"
            tabIndex={-1}
            aria-label={t('generate.resultsHeading')}
            {...testIdProps(TestIds.generateOutput)}
          >
            <div className="generated-code-actions">
              <button
                type="button"
                className="btn secondary"
                onClick={downloadCode}
                {...testIdProps(TestIds.generateCopyButton)}
              >
                {t('generate.download')}
              </button>
            </div>
            <pre className="code-block">{code}</pre>
          </div>
        )}
      </section>
    </div>
  )
}
