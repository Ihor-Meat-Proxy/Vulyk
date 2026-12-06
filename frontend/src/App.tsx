import { lazy, useCallback, useEffect, useState } from 'react'
import {
  Navigate,
  Route,
  Routes,
  useLocation,
  useNavigate,
  useSearchParams,
} from 'react-router-dom'
import { ApiError, api, type Project, type Suite } from './api'
import { useAuth } from './auth'
import { Layout } from './components/Layout'
import { useI18n } from './i18n'
import { PROJECT_QUERY, resolveProjectId } from './lib/projectFromUrl'
import { seedDemoProject } from './lib/seedDemoProject'
import { CaseList } from './pages/CaseList'
import { ChangePassword } from './pages/ChangePassword'
import { Login } from './pages/Login'
import { NotFound } from './pages/NotFound'
import { Settings } from './pages/Settings'
import { SetupWizard } from './pages/SetupWizard'
import { DocumentTitleProvider } from './documentTitle'

// Eager: login / setup / password / MFA settings / primary cases shell.
// Lazy: secondary pages so first paint does not download the whole app.
const Admin = lazy(() =>
  import('./pages/Admin').then((m) => ({ default: m.Admin })),
)
const Appearance = lazy(() =>
  import('./pages/Appearance').then((m) => ({ default: m.Appearance })),
)
const CaseDetail = lazy(() =>
  import('./pages/CaseDetail').then((m) => ({ default: m.CaseDetail })),
)
const Chat = lazy(() =>
  import('./pages/Chat').then((m) => ({ default: m.Chat })),
)
const ConfigurationsPage = lazy(() =>
  import('./pages/ConfigurationsPage').then((m) => ({
    default: m.ConfigurationsPage,
  })),
)
const CoverageDetail = lazy(() =>
  import('./pages/CoverageDetail').then((m) => ({
    default: m.CoverageDetail,
  })),
)
const DatasetsPage = lazy(() =>
  import('./pages/DatasetsPage').then((m) => ({ default: m.DatasetsPage })),
)
const DefectsPage = lazy(() =>
  import('./pages/DefectsPage').then((m) => ({ default: m.DefectsPage })),
)
const Docs = lazy(() =>
  import('./pages/Docs').then((m) => ({ default: m.Docs })),
)
const ExecutionPage = lazy(() =>
  import('./pages/ExecutionPage').then((m) => ({ default: m.ExecutionPage })),
)
const ExecutionsPage = lazy(() =>
  import('./pages/ExecutionsPage').then((m) => ({
    default: m.ExecutionsPage,
  })),
)
const Generate = lazy(() =>
  import('./pages/Generate').then((m) => ({ default: m.Generate })),
)
const ImportPage = lazy(() =>
  import('./pages/ImportPage').then((m) => ({ default: m.ImportPage })),
)
const MilestonesPage = lazy(() =>
  import('./pages/MilestonesPage').then((m) => ({
    default: m.MilestonesPage,
  })),
)
const Reports = lazy(() =>
  import('./pages/Reports').then((m) => ({ default: m.Reports })),
)
const RequirementsPage = lazy(() =>
  import('./pages/RequirementsPage').then((m) => ({
    default: m.RequirementsPage,
  })),
)
const ReviewQueue = lazy(() =>
  import('./pages/ReviewQueue').then((m) => ({ default: m.ReviewQueue })),
)
const RunDetail = lazy(() =>
  import('./pages/RunDetail').then((m) => ({ default: m.RunDetail })),
)
const RunReportDetail = lazy(() =>
  import('./pages/RunReportDetail').then((m) => ({
    default: m.RunReportDetail,
  })),
)
const Runs = lazy(() =>
  import('./pages/Runs').then((m) => ({ default: m.Runs })),
)
const RunsPage = lazy(() =>
  import('./pages/RunsPage').then((m) => ({ default: m.RunsPage })),
)
const SharedStepsPage = lazy(() =>
  import('./pages/SharedStepsPage').then((m) => ({
    default: m.SharedStepsPage,
  })),
)
const TagsPage = lazy(() =>
  import('./pages/TagsPage').then((m) => ({ default: m.TagsPage })),
)

const PROJECT_KEY = 'vulyk.selectedProjectId'

export default function App() {
  const navigate = useNavigate()
  const location = useLocation()
  const [searchParams, setSearchParams] = useSearchParams()
  const { status, loading: authLoading, user } = useAuth()
  const { t } = useI18n()
  const [projects, setProjects] = useState<Project[]>([])
  const [projectId, setProjectId] = useState<string | null>(() =>
    localStorage.getItem(PROJECT_KEY),
  )
  const [suites, setSuites] = useState<Suite[]>([])
  const [bootError, setBootError] = useState<string | null>(null)

  const project =
    projects.find((p) => p.id === projectId) ?? projects[0] ?? null
  const activeProjectId = project?.id ?? null
  const urlProject = searchParams.get(PROJECT_QUERY)

  const needsSetup = Boolean(status?.setup_required) && !status?.authenticated

  const wantsLoginPage = location.pathname === '/login'

  const needsLogin =
    !needsSetup &&
    (Boolean(status?.bootstrap_available) ||
      (Boolean(status?.auth_required) && !status?.authenticated) ||
      (wantsLoginPage && !status?.authenticated))

  const needsPasswordChange = Boolean(
    status?.authenticated && user?.must_change_password,
  )
  const needsMfaEnrollment = Boolean(
    status?.authenticated &&
    status.mfa_enrollment_required &&
    !user?.must_change_password,
  )

  // Auto-seed uses the active UI locale (user → localStorage → instance default → en).
  // Suite/case POSTs go through `api` so cookie-only SSO sessions send X-Vulyk-Csrf.
  const refreshProjects = useCallback(async () => {
    let list = await api.listProjects()
    if (list.length === 0 && (!status?.auth_required || status.authenticated)) {
      await seedDemoProject({
        projectName: t('demo.projectName'),
        projectDescription: t('demo.projectDescription'),
        suiteName: t('demo.suiteName'),
        caseTitle: t('demo.caseTitle'),
        caseDescription: t('demo.caseDescription'),
        stepAction: t('demo.stepAction'),
        stepExpected: t('demo.stepExpected'),
      })
      list = await api.listProjects()
    }
    setProjects(list)
    // URL ?project= wins over localStorage (share / bookmark).
    const fromUrl = new URLSearchParams(window.location.search).get(
      PROJECT_QUERY,
    )
    const stored = localStorage.getItem(PROJECT_KEY)
    setProjectId(resolveProjectId(list, fromUrl, stored))
  }, [status?.auth_required, status?.authenticated, t])

  useEffect(() => {
    if (
      authLoading ||
      needsSetup ||
      needsLogin ||
      needsPasswordChange ||
      needsMfaEnrollment
    )
      return
    let cancelled = false
    ;(async () => {
      try {
        await refreshProjects()
        if (!cancelled) setBootError(null)
      } catch (err) {
        if (cancelled) return
        // 401 clears the session and redirects to /login — never "API unavailable".
        if (err instanceof ApiError && err.status === 401) {
          setBootError(null)
          return
        }
        setBootError(err instanceof Error ? err.message : String(err))
      }
    })()
    return () => {
      cancelled = true
    }
  }, [
    authLoading,
    needsSetup,
    needsLogin,
    needsPasswordChange,
    needsMfaEnrollment,
    refreshProjects,
    user?.id,
  ])

  useEffect(() => {
    if (activeProjectId) {
      localStorage.setItem(PROJECT_KEY, activeProjectId)
    }
  }, [activeProjectId])

  // Open / back-forward: URL project overrides selection when valid.
  // Depend on urlProject (not projectId) so onEnsureProject deep-links are
  // not reverted before the sync effect rewrites ?project=.
  useEffect(() => {
    if (projects.length === 0 || !urlProject) return
    const match = projects.find(
      (p) => p.key === urlProject || p.id === urlProject,
    )
    if (!match) return
    setProjectId((prev) => (prev === match.id ? prev : match.id))
  }, [urlProject, projects])

  // Keep ?project= in the URL (preserve suite/q/… and #L hash); rewrite invalid/missing.
  useEffect(() => {
    if (!project?.key) return
    if (searchParams.get(PROJECT_QUERY) === project.key) return
    const next = new URLSearchParams(searchParams)
    next.set(PROJECT_QUERY, project.key)
    const qs = next.toString()
    // navigate() keeps location.hash; setSearchParams can drop #L deep links.
    navigate(
      {
        pathname: location.pathname,
        search: qs ? `?${qs}` : '',
        hash: location.hash,
      },
      { replace: true },
    )
  }, [
    project?.key,
    searchParams,
    location.pathname,
    location.hash,
    navigate,
  ])

  const refreshSuites = useCallback(async () => {
    if (!activeProjectId) {
      setSuites([])
      return
    }
    try {
      setSuites(await api.listSuites(activeProjectId))
    } catch {
      setSuites([])
    }
  }, [activeProjectId])

  useEffect(() => {
    void refreshSuites()
  }, [refreshSuites])

  const onSelectProject = (id: string) => {
    // Re-selecting the same project must not navigate — that wipes ?suite=&q=&…
    if (id === projectId) return
    setProjectId(id)
    const key = projects.find((p) => p.id === id)?.key
    // Switching project drops case-list filters (suite/q/status belong to the old project).
    navigate(key ? `/?${PROJECT_QUERY}=${encodeURIComponent(key)}` : '/')
  }

  if (authLoading) {
    return (
      <DocumentTitleProvider authPageLabel={t('common.loading')}>
        <p className="muted" style={{ margin: '2rem' }}>
          {t('common.loading')}
        </p>
      </DocumentTitleProvider>
    )
  }

  if (needsSetup) {
    return (
      <DocumentTitleProvider authPageLabel={t('setup.title')}>
        <SetupWizard />
      </DocumentTitleProvider>
    )
  }

  if (needsLogin) {
    return (
      <DocumentTitleProvider authPageLabel={t('nav.signIn')}>
        <Login />
      </DocumentTitleProvider>
    )
  }

  if (needsPasswordChange) {
    return (
      <DocumentTitleProvider authPageLabel={t('password.title')}>
        <ChangePassword />
      </DocumentTitleProvider>
    )
  }

  if (needsMfaEnrollment) {
    return (
      <DocumentTitleProvider authPageLabel={t('nav.mySettings')}>
        <Settings activeProjectId={null} forceMfaEnrollment />
      </DocumentTitleProvider>
    )
  }

  if (wantsLoginPage && status?.authenticated) {
    return <Navigate to="/" replace />
  }

  return (
    <DocumentTitleProvider projectName={project?.name}>
      {bootError && (
        <p className="error" style={{ margin: '0.75rem 1rem' }}>
          {t('common.apiUnavailable', { error: bootError })}
        </p>
      )}
      <Routes>
        <Route
          element={
            <Layout
              projects={projects}
              project={project}
              onSelectProject={onSelectProject}
            />
          }
        >
          <Route
            index
            element={
              <CaseList
                projectId={activeProjectId}
                suites={suites}
                onSuitesChanged={() => {
                  void refreshSuites()
                }}
              />
            }
          />
          <Route
            path="cases/:caseId"
            element={
              <CaseDetail
                projectId={activeProjectId}
                projectName={project?.name ?? ''}
                suites={suites}
                onEnsureProject={(id) => {
                  if (id !== projectId) setProjectId(id)
                }}
                onBackToList={(suiteId) => {
                  navigate(
                    suiteId ? `/?suite=${encodeURIComponent(suiteId)}` : '/',
                  )
                }}
              />
            }
          />
          <Route
            path="requirements"
            element={<RequirementsPage projectId={activeProjectId} />}
          />
          <Route
            path="shared-steps"
            element={<SharedStepsPage projectId={activeProjectId} />}
          />
          <Route
            path="datasets"
            element={<DatasetsPage projectId={activeProjectId} />}
          />
          <Route
            path="configurations"
            element={<ConfigurationsPage projectId={activeProjectId} />}
          />
          <Route
            path="milestones"
            element={<MilestonesPage projectId={activeProjectId} />}
          />
          <Route
            path="defects"
            element={<DefectsPage projectId={activeProjectId} />}
          />
          <Route
            path="tags"
            element={<TagsPage projectId={activeProjectId} />}
          />
          <Route
            path="import"
            element={<ImportPage projectId={activeProjectId} />}
          />
          <Route
            path="generate"
            element={<Generate projectId={activeProjectId} />}
          />
          <Route
            path="review"
            element={<ReviewQueue projectId={activeProjectId} />}
          />
          <Route path="chat" element={<Chat projectId={activeProjectId} />} />
          <Route
            path="runs"
            element={<RunsPage projectId={activeProjectId} suites={suites} />}
          />
          <Route
            path="runs/:runId"
            element={
              <RunDetail
                projectId={activeProjectId}
                onEnsureProject={(id) => {
                  if (id !== projectId) setProjectId(id)
                }}
              />
            }
          />
          <Route
            path="executions"
            element={<ExecutionsPage projectId={activeProjectId} />}
          />
          <Route
            path="executions/iterations/:iterationId"
            element={<ExecutionsPage projectId={activeProjectId} />}
          />
          <Route
            path="executions/runs/:runId"
            element={
              <ExecutionPage
                projectId={activeProjectId}
                onEnsureProject={(id) => {
                  if (id !== projectId) setProjectId(id)
                }}
              />
            }
          />
          <Route
            path="executions/runs/:runId/cases/:caseId"
            element={
              <ExecutionPage
                projectId={activeProjectId}
                onEnsureProject={(id) => {
                  if (id !== projectId) setProjectId(id)
                }}
              />
            }
          />
          <Route path="ci" element={<Runs projectId={activeProjectId} />} />
          <Route
            path="reports"
            element={<Reports projectId={activeProjectId} />}
          />
          <Route
            path="reports/runs/:runId"
            element={
              <RunReportDetail
                projectId={activeProjectId}
                onEnsureProject={(id) => {
                  if (id !== projectId) setProjectId(id)
                }}
              />
            }
          />
          <Route
            path="reports/coverage"
            element={<CoverageDetail projectId={activeProjectId} />}
          />
          <Route
            path="admin"
            element={
              <Admin
                projects={projects}
                project={project}
                onProjectsChanged={() => {
                  void refreshProjects()
                }}
              />
            }
          />
          <Route path="appearance" element={<Appearance />} />
          <Route
            path="settings"
            element={<Settings activeProjectId={activeProjectId} />}
          />
          <Route path="docs" element={<Docs />} />
          <Route path="docs/:docId" element={<Docs />} />
          <Route path="*" element={<NotFound />} />
        </Route>
      </Routes>
    </DocumentTitleProvider>
  )
}
