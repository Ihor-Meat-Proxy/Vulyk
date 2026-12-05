import { useEffect, useMemo, useRef, useState } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import {
  api,
  isAbortError,
  type ConfigurationGroupDetail,
  type ConfigurationGroupSummary,
  type Milestone,
  type Suite,
  type TestPlan,
  type TestRun,
} from '../api'
import { useAuth } from '../auth'
import { DocsLink } from '../components/DocsLink'
import { FileDropZone } from '../components/FileDropZone'
import { RunsSectionNav } from '../components/RunsSectionNav'
import { StatusBadge } from '../components/StatusBadge'
import { useConfirmDialog } from '../hooks/useConfirmDialog'
import { useProjectPermissions } from '../hooks/useProjectPermissions'
import { useI18n } from '../i18n'
import { hasLiveRuns, LIVE_RUN_POLL_MS } from '../lib/liveRun'
import { matrixComboCount } from '../lib/runConfigurationLabels'
import { runPath } from '../lib/runUrls'
import { applyUnlessCancelled, createStaleGuard } from '../lib/staleGuard'
import { TestIds, listChildProps, listItemProps, testIdProps } from '../testing'
import { formatTimestamp } from '../timezone'

/** Page size for runs list + load-more (review #46). */
export const RUNS_PAGE_SIZE = 50

/**
 * Eager `getConfigurationGroup` calls during Runs page bootstrap (#433).
 * Details load only when the matrix picker is opened.
 */
export const RUNS_BOOTSTRAP_CONFIG_DETAIL_FETCHES = 0 as const

/** Live / in-progress runs that admins may abandon from the list. */
export function isAbandonableRunStatus(status: string): boolean {
  const v = status.toLowerCase()
  return v === 'in_progress' || v === 'running'
}

type RunsBootstrapApis = {
  listRuns: typeof api.listRuns
  listPlans: typeof api.listPlans
  listConfigurationGroups: typeof api.listConfigurationGroups
  listMilestones: typeof api.listMilestones
  getConfigurationGroup?: typeof api.getConfigurationGroup
}

/** Initial Runs page fetches — summaries only for configuration groups (#433). */
export async function fetchRunsPageBootstrap(
  projectId: string,
  signal: AbortSignal | undefined,
  apis: RunsBootstrapApis = api,
) {
  const [runPage, plans, configSummaries, milestones] = await Promise.all([
    apis.listRuns(projectId, RUNS_PAGE_SIZE, 0, { signal }),
    apis.listPlans(projectId),
    apis.listConfigurationGroups(projectId),
    apis.listMilestones(projectId),
  ])
  return { runPage, plans, configSummaries, milestones }
}

export async function fetchConfigurationGroupDetails(
  projectId: string,
  summaries: ConfigurationGroupSummary[],
  getDetail: typeof api.getConfigurationGroup = api.getConfigurationGroup,
): Promise<ConfigurationGroupDetail[]> {
  return Promise.all(summaries.map((g) => getDetail(projectId, g.id)))
}

type Props = {
  projectId: string | null
  suites: Suite[]
}

export function RunsPage({ projectId, suites }: Props) {
  const navigate = useNavigate()
  const { t } = useI18n()
  const { confirmAsync, confirmDialog } = useConfirmDialog()
  const { user, status } = useAuth()
  const { can } = useProjectPermissions(projectId)
  const canExecute = can('execute_runs')
  const canUpload = can('upload_results')
  const canPlans = can('manage_plans')
  const canAbandon = can('delete_project')
  const fmt = (value: string | null | undefined) =>
    formatTimestamp(value, {
      timeZone: user?.timezone,
      instanceTimeZone: status?.default_timezone,
      locale: user?.locale ?? status?.default_locale,
    })

  const [runs, setRuns] = useState<TestRun[]>([])
  const [runsTotal, setRunsTotal] = useState(0)
  const [plans, setPlans] = useState<TestPlan[]>([])
  const [error, setError] = useState<string | null>(null)
  const [loading, setLoading] = useState(false)
  const [loadingMore, setLoadingMore] = useState(false)
  const [name, setName] = useState('')
  const [planId, setPlanId] = useState('')
  const [suiteId, setSuiteId] = useState('')
  const [creating, setCreating] = useState(false)
  const [planName, setPlanName] = useState('')
  const [uploadRunId, setUploadRunId] = useState('')
  const [uploadFormat, setUploadFormat] = useState<'junit' | 'cucumber_json'>(
    'junit',
  )
  const [uploading, setUploading] = useState(false)
  const [uploadMessage, setUploadMessage] = useState<string | null>(null)
  const [abandoningId, setAbandoningId] = useState<string | null>(null)
  const [configSummaries, setConfigSummaries] = useState<
    ConfigurationGroupSummary[]
  >([])
  const [configGroups, setConfigGroups] = useState<ConfigurationGroupDetail[]>(
    [],
  )
  const [configMatrixOpen, setConfigMatrixOpen] = useState(false)
  const [configDetailsLoading, setConfigDetailsLoading] = useState(false)
  const [selectedConfigIds, setSelectedConfigIds] = useState<string[]>([])
  const [milestones, setMilestones] = useState<Milestone[]>([])
  const [milestoneId, setMilestoneId] = useState('')
  const [planMilestoneId, setPlanMilestoneId] = useState('')
  const hasConfigurableGroups = configSummaries.some(
    (g) => g.configuration_count > 0,
  )

  const abandonRun = async (runId: string) => {
    if (!projectId) return
    const ok = await confirmAsync({
      title: t('runs.abandon'),
      message: t('runs.abandonConfirm'),
      confirmLabel: t('runs.abandon'),
      variant: 'danger',
    })
    if (!ok) return
    setAbandoningId(runId)
    try {
      const updated = await api.abandonRun(projectId, runId, {
        message: t('runs.abandonedFromList'),
      })
      setRuns((prev) => prev.map((r) => (r.id === runId ? updated : r)))
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setAbandoningId(null)
    }
  }

  const applyRunsPage = (
    runPage: { items: TestRun[]; total: number },
    append: boolean,
  ) => {
    setRuns((prev) => (append ? [...prev, ...runPage.items] : runPage.items))
    setRunsTotal(runPage.total)
  }

  useEffect(() => {
    if (!projectId) {
      setRuns([])
      setRunsTotal(0)
      setPlans([])
      setConfigSummaries([])
      setConfigGroups([])
      setConfigMatrixOpen(false)
      setSelectedConfigIds([])
      setMilestones([])
      setMilestoneId('')
      setPlanMilestoneId('')
      return
    }
    const ac = new AbortController()
    setLoading(true)
    // #433: do not GET each group detail up front — summaries only.
    void fetchRunsPageBootstrap(projectId, ac.signal)
      .then(
        ({
          runPage,
          plans: planList,
          configSummaries: summaries,
          milestones: milestoneList,
        }) => {
          if (ac.signal.aborted) return
          applyRunsPage(runPage, false)
          setPlans(planList)
          setConfigSummaries(summaries)
          setConfigGroups([])
          setConfigMatrixOpen(false)
          setSelectedConfigIds([])
          setMilestones(milestoneList)
          setError(null)
        },
      )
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
  }, [projectId])

  const openConfigMatrix = async () => {
    if (!projectId) return
    setConfigMatrixOpen(true)
    if (configGroups.length > 0 || configDetailsLoading) return
    setConfigDetailsLoading(true)
    try {
      const details = await fetchConfigurationGroupDetails(
        projectId,
        configSummaries,
      )
      setConfigGroups(details)
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
      setConfigMatrixOpen(false)
    } finally {
      setConfigDetailsLoading(false)
    }
  }

  const matrixCombos = useMemo(
    () =>
      matrixComboCount(
        configGroups.map((g) => ({
          id: g.id,
          configurationIds: g.configurations.map((c) => c.id),
        })),
        selectedConfigIds,
      ),
    [configGroups, selectedConfigIds],
  )

  const toggleConfigId = (id: string) => {
    setSelectedConfigIds((prev) =>
      prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id],
    )
  }

  // Keep StatusBadges fresh while any listed run is still live.
  const liveList = hasLiveRuns(runs)
  const loadedCountRef = useRef(runs.length)
  loadedCountRef.current = runs.length
  useEffect(() => {
    if (!projectId || !liveList) return
    const guard = createStaleGuard()
    const id = window.setInterval(() => {
      void (async () => {
        try {
          const limit = Math.max(loadedCountRef.current, RUNS_PAGE_SIZE)
          const runPage = await api.listRuns(projectId, limit, 0, {
            signal: guard.signal,
          })
          applyUnlessCancelled(guard, () => {
            applyRunsPage(runPage, false)
          })
        } catch (err) {
          if (isAbortError(err) || guard.isCancelled()) return
          /* ignore transient poll errors */
        }
      })()
    }, LIVE_RUN_POLL_MS)
    return () => {
      guard.cancel()
      window.clearInterval(id)
    }
  }, [projectId, liveList])

  const loadMoreRuns = async () => {
    if (!projectId || loadingMore || runs.length >= runsTotal) return
    setLoadingMore(true)
    try {
      const runPage = await api.listRuns(projectId, RUNS_PAGE_SIZE, runs.length)
      applyRunsPage(runPage, true)
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setLoadingMore(false)
    }
  }

  const createRun = async () => {
    if (!projectId || !name.trim()) return
    setCreating(true)
    try {
      const body: Record<string, unknown> = {
        name: name.trim(),
        start: true,
      }
      if (planId) body.plan_id = planId
      if (suiteId) body.suite_ids = [suiteId]
      if (!planId && !suiteId) body.include_all_cases = true
      if (selectedConfigIds.length > 0) {
        body.configuration_ids = selectedConfigIds
      }
      if (milestoneId) body.milestone_id = milestoneId
      const detail = await api.createRun(projectId, body)
      setName('')
      setSelectedConfigIds([])
      setMilestoneId('')
      const runPage = await api.listRuns(projectId, RUNS_PAGE_SIZE, 0)
      applyRunsPage(runPage, false)
      navigate(runPath(detail.run))
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setCreating(false)
    }
  }

  const uploadResults = async (file: File) => {
    if (!projectId || !uploadRunId) return
    setUploading(true)
    setUploadMessage(null)
    try {
      const content = await file.text()
      const result = await api.ingestRun(uploadRunId, {
        format: uploadFormat,
        content,
        source: 'ui',
      })
      setUploadMessage(
        t('runs.ingestedResults', {
          parsed: result.parsed,
          inserted: result.inserted,
        }),
      )
      const runPage = await api.listRuns(projectId, RUNS_PAGE_SIZE, 0)
      applyRunsPage(runPage, false)
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setUploading(false)
    }
  }

  const createPlan = async () => {
    if (!projectId || !planName.trim()) return
    try {
      await api.createPlan(projectId, {
        name: planName.trim(),
        ...(planMilestoneId ? { milestone_id: planMilestoneId } : {}),
      })
      setPlanName('')
      setPlanMilestoneId('')
      setPlans(await api.listPlans(projectId))
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  if (!projectId) {
    return (
      <div className="runs-page empty" {...testIdProps(TestIds.runsPage)}>
        <h1 {...testIdProps(TestIds.pageHeading)}>{t('nav.runs')}</h1>
        {t('runs.selectProject')}
      </div>
    )
  }

  return (
    <div className="runs-page" {...testIdProps(TestIds.runsPage)}>
      <h1 className="page-heading" {...testIdProps(TestIds.pageHeading)}>
        {t('nav.runs')}
      </h1>
      <RunsSectionNav
        showLibraries={can('create_edit_cases') || can('view_project')}
      />
      {canExecute && (
        <section className="panel" style={{ marginBottom: '1rem' }}>
          <h2 style={{ marginTop: 0 }}>{t('runs.startTitle')}</h2>
          <p className="muted" style={{ marginTop: 0 }}>
            {t('runs.startHelp')}{' '}
            <DocsLink to="/docs/runs" testIdSuffix="runs-start" />
          </p>
          <div className="form-row">
            <input
              className="search-input"
              placeholder={t('runs.namePlaceholder')}
              value={name}
              onChange={(e) => setName(e.target.value)}
              {...testIdProps(TestIds.runsCreateNameInput)}
            />
            <select
              className="filter-input"
              value={planId}
              onChange={(e) => setPlanId(e.target.value)}
              aria-label={t('a11y.runsPlanSelect')}
              {...testIdProps(TestIds.runsPlanSelect)}
            >
              <option value="">{t('runs.noPlan')}</option>
              {plans.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
            </select>
            <select
              className="filter-input"
              value={suiteId}
              onChange={(e) => setSuiteId(e.target.value)}
              aria-label={t('a11y.runsSuiteSelect')}
              {...testIdProps(TestIds.runsSuiteSelect)}
            >
              <option value="">{t('runs.allSuites')}</option>
              {suites.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.name}
                </option>
              ))}
            </select>
            <select
              className="filter-input"
              value={milestoneId}
              onChange={(e) => setMilestoneId(e.target.value)}
              aria-label={t('runs.milestone')}
              {...testIdProps(TestIds.runsMilestoneSelect)}
            >
              <option value="">{t('runs.noMilestone')}</option>
              {milestones.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.name}
                </option>
              ))}
            </select>
            <button
              type="button"
              className="btn"
              disabled={creating || !name.trim()}
              onClick={() => void createRun()}
              {...testIdProps(TestIds.runsCreateButton)}
            >
              {creating ? t('runs.creating') : t('runs.create')}
            </button>
          </div>
          {hasConfigurableGroups && (
            <div style={{ marginTop: '0.85rem' }}>
              {!configMatrixOpen ? (
                <button
                  type="button"
                  className="btn"
                  disabled={configDetailsLoading}
                  onClick={() => void openConfigMatrix()}
                  {...testIdProps(TestIds.runsConfigMatrixToggle)}
                >
                  {configDetailsLoading
                    ? t('runs.configurationsLoading')
                    : t('runs.configurationsShow')}
                </button>
              ) : (
                <div {...testIdProps(TestIds.runsConfigPicker)}>
                  <div className="muted" style={{ marginBottom: '0.35rem' }}>
                    {t('runs.configurationsHelp')}
                  </div>
                  {configDetailsLoading && configGroups.length === 0 ? (
                    <p className="muted">{t('runs.configurationsLoading')}</p>
                  ) : (
                    <div style={{ display: 'grid', gap: '0.65rem' }}>
                      {configGroups.map((group, groupIndex) =>
                        group.configurations.length === 0 ? null : (
                          <fieldset
                            key={group.id}
                            style={{
                              margin: 0,
                              border: '1px solid var(--border, #ddd)',
                              borderRadius: '6px',
                              padding: '0.5rem 0.75rem',
                            }}
                            {...listItemProps(TestIds.runsConfigGroup, {
                              entityId: group.id,
                              index: groupIndex,
                            })}
                          >
                            <legend style={{ padding: '0 0.25rem' }}>
                              {group.name}
                            </legend>
                            <div
                              style={{
                                display: 'flex',
                                flexWrap: 'wrap',
                                gap: '0.5rem 1rem',
                              }}
                            >
                              {group.configurations.map((cfg, cfgIndex) => (
                                <label
                                  key={cfg.id}
                                  style={{
                                    display: 'inline-flex',
                                    alignItems: 'center',
                                    gap: '0.35rem',
                                  }}
                                >
                                  <input
                                    type="checkbox"
                                    checked={selectedConfigIds.includes(cfg.id)}
                                    onChange={() => toggleConfigId(cfg.id)}
                                    {...listItemProps(
                                      TestIds.runsConfigOption,
                                      {
                                        entityId: cfg.id,
                                        index: cfgIndex,
                                      },
                                    )}
                                  />
                                  <span>{cfg.name}</span>
                                </label>
                              ))}
                            </div>
                          </fieldset>
                        ),
                      )}
                    </div>
                  )}
                  {matrixCombos > 0 && (
                    <p
                      className="muted"
                      style={{ margin: '0.5rem 0 0' }}
                      {...testIdProps(TestIds.runsConfigMatrixPreview)}
                    >
                      {t('runs.matrixPreview', { count: matrixCombos })}
                    </p>
                  )}
                </div>
              )}
            </div>
          )}
        </section>
      )}

      {canUpload && (
        <section className="panel" style={{ marginBottom: '1rem' }}>
          <h3 style={{ marginTop: 0 }}>{t('runs.uploadResults')}</h3>
          <p className="muted" style={{ marginTop: 0 }}>
            {t('runs.uploadHelp')}{' '}
            <DocsLink to="/docs/cicd" testIdSuffix="runs-upload" />
          </p>
          <div className="form-row">
            <select
              className="filter-input"
              value={uploadRunId}
              onChange={(e) => setUploadRunId(e.target.value)}
              aria-label={t('a11y.uploadTargetRun')}
              {...testIdProps(TestIds.runsUploadRunSelect)}
            >
              <option value="">{t('runs.selectRun')}</option>
              {runs.map((r) => (
                <option key={r.id} value={r.id}>
                  {r.name}
                </option>
              ))}
            </select>
            <select
              className="filter-input"
              value={uploadFormat}
              onChange={(e) =>
                setUploadFormat(e.target.value as 'junit' | 'cucumber_json')
              }
              aria-label={t('a11y.uploadResultFormat')}
              {...testIdProps(TestIds.runsUploadFormatSelect)}
            >
              <option value="junit">{t('runs.formatJunit')}</option>
              <option value="cucumber_json">{t('runs.formatCucumber')}</option>
            </select>
          </div>
          <div className="field" style={{ marginTop: '0.5rem' }}>
            <span {...testIdProps(TestIds.runsUploadFileLabel)}>
              {uploadFormat === 'cucumber_json'
                ? t('runs.uploadCucumberJson')
                : t('runs.uploadJunitXml')}
            </span>
            <FileDropZone
              accept={
                uploadFormat === 'cucumber_json'
                  ? '.json,application/json,text/json'
                  : '.xml,text/xml,application/xml'
              }
              disabled={!uploadRunId || uploading}
              aria-label={
                uploadFormat === 'cucumber_json'
                  ? t('runs.uploadCucumberJson')
                  : t('runs.uploadJunitXml')
              }
              aria-describedby={
                !uploadRunId ? TestIds.runsUploadDisabledHint : undefined
              }
              dropZoneTestId={TestIds.runsUploadDropZone}
              inputTestId={TestIds.runsUploadFileInput}
              onFiles={(files) => {
                const file = files[0]
                if (file) void uploadResults(file)
              }}
            >
              <button
                type="button"
                className="btn secondary"
                disabled={!uploadRunId || uploading}
                aria-describedby={
                  !uploadRunId ? TestIds.runsUploadDisabledHint : undefined
                }
                onClick={(e) => {
                  e.preventDefault()
                  e.stopPropagation()
                  const input = e.currentTarget
                    .closest('.file-drop-zone')
                    ?.querySelector<HTMLInputElement>('input[type="file"]')
                  input?.click()
                }}
                {...testIdProps(TestIds.runsUploadChooseButton)}
              >
                {uploadFormat === 'cucumber_json'
                  ? t('runs.chooseCucumberFile')
                  : t('runs.chooseJunitFile')}
              </button>
            </FileDropZone>
          </div>
          {!uploadRunId && (
            <p
              id={TestIds.runsUploadDisabledHint}
              className="muted"
              {...testIdProps(TestIds.runsUploadDisabledHint)}
            >
              {t('runs.uploadSelectRunHint')}
            </p>
          )}
          {uploadMessage && <p className="muted">{uploadMessage}</p>}
        </section>
      )}

      <section className="panel" style={{ marginBottom: '1rem' }}>
        <h3 style={{ marginTop: 0 }}>{t('runs.plans')}</h3>
        {canPlans && (
          <div className="form-row">
            <input
              className="search-input"
              placeholder={t('runs.planNamePlaceholder')}
              value={planName}
              onChange={(e) => setPlanName(e.target.value)}
              {...testIdProps(TestIds.runsPlanNameInput)}
            />
            <select
              className="filter-input"
              value={planMilestoneId}
              onChange={(e) => setPlanMilestoneId(e.target.value)}
              aria-label={t('runs.milestone')}
              {...testIdProps(TestIds.runsPlanMilestoneSelect)}
            >
              <option value="">{t('runs.noMilestone')}</option>
              {milestones.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.name}
                </option>
              ))}
            </select>
            <button
              type="button"
              className="btn secondary"
              onClick={() => void createPlan()}
              {...testIdProps(TestIds.runsPlanAddButton)}
            >
              {t('runs.addPlan')}
            </button>
          </div>
        )}
        {plans.length === 0 ? (
          <p className="muted">{t('runs.noPlans')}</p>
        ) : (
          <ul className="history-list">
            {plans.map((p) => (
              <li key={p.id}>
                <strong>{p.name}</strong>{' '}
                <span className="muted">· {fmt(p.updated_at)}</span>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="panel">
        <h3 style={{ marginTop: 0 }}>
          {t('runs.recent')}
          {liveList && (
            <span
              className="badge run-live-badge"
              style={{ marginLeft: '0.5rem', fontWeight: 500 }}
              {...testIdProps(TestIds.runsLiveBadge)}
            >
              {t('runs.live')}
            </span>
          )}
        </h3>
        {error && (
          <p className="error" {...testIdProps(TestIds.runsError)}>
            {error}
          </p>
        )}
        {loading && (
          <p className="muted" {...testIdProps(TestIds.runsLoading)}>
            {t('common.loading')}
          </p>
        )}
        {!loading && runs.length === 0 && (
          <div className="empty" {...testIdProps(TestIds.runsEmpty)}>
            {t('runs.empty')}
          </div>
        )}
        {runs.length > 0 && (
          <>
            <table className="table" {...testIdProps(TestIds.runsList)}>
              <thead>
                <tr>
                  <th>{t('runs.colName')}</th>
                  <th>{t('runs.colStatus')}</th>
                  <th>{t('runs.colStarted')}</th>
                  {canAbandon && <th />}
                </tr>
              </thead>
              <tbody>
                {runs.map((r, index) => (
                  <tr
                    key={r.id}
                    {...listItemProps(TestIds.runRow, {
                      // UUID only — run names are freeform (spaces) and must not be entity keys
                      entityId: r.id,
                      index,
                    })}
                  >
                    <td {...testIdProps(TestIds.runRowName)}>
                      <Link
                        to={runPath(r)}
                        {...listChildProps(TestIds.runRow, 'link')}
                      >
                        {r.name}
                      </Link>
                      {r.display_id ? (
                        <div
                          className="muted"
                          {...testIdProps(TestIds.runRowDisplayId)}
                        >
                          {r.display_id}
                        </div>
                      ) : null}
                    </td>
                    <td {...testIdProps(TestIds.runRowStatus)}>
                      <StatusBadge
                        status={r.status}
                        testId="runs-page-status-badge"
                      />
                    </td>
                    <td className="muted">{fmt(r.started_at)}</td>
                    {canAbandon && (
                      <td>
                        {isAbandonableRunStatus(r.status) ? (
                          <button
                            type="button"
                            className="btn secondary"
                            disabled={abandoningId === r.id}
                            onClick={() => void abandonRun(r.id)}
                            {...listChildProps(TestIds.runRow, 'abandon')}
                          >
                            {abandoningId === r.id
                              ? t('runs.abandoning')
                              : t('runs.abandon')}
                          </button>
                        ) : null}
                      </td>
                    )}
                  </tr>
                ))}
              </tbody>
            </table>
            {runs.length < runsTotal && (
              <div style={{ marginTop: '0.75rem' }}>
                <button
                  type="button"
                  className="btn secondary"
                  disabled={loadingMore}
                  onClick={() => void loadMoreRuns()}
                  {...testIdProps(TestIds.runsLoadMoreButton)}
                >
                  {loadingMore
                    ? t('common.loading')
                    : `${t('runs.loadMore')} (${runs.length} / ${runsTotal})`}
                </button>
              </div>
            )}
          </>
        )}
      </section>
      {confirmDialog}
    </div>
  )
}
