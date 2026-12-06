import { Suspense, useEffect, useId, useMemo, useState } from 'react'
import { NavLink, Outlet, useLocation } from 'react-router-dom'
import type { Project } from '../api'
import { useAuth } from '../auth'
import { shouldOpenCommandPalette } from '../commandPalette'
import { useProjectPermissions } from '../hooks/useProjectPermissions'
import { useI18n } from '../i18n'
import { PROJECT_QUERY } from '../lib/projectFromUrl'
import { isCasesSectionPath, isRunsSectionPath } from '../lib/sectionNav'
import { shouldOpenShortcutCheatSheet } from '../shortcutCheatSheet'
import { TestIds, testIdProps } from '../testing'
import { AppVersion } from './AppVersion'
import { BottomNav } from './BottomNav'
import { CommandPalette, type CommandPaletteItem } from './CommandPalette'
import { LanguageMenu } from './LanguageMenu'
import { PwaToasts } from './PwaToasts'
import { RouteFallback } from './RouteFallback'
import { SampleBadge } from './SampleBadge'
import { ShortcutCheatSheet } from './ShortcutCheatSheet'
import { UserMenu } from './UserMenu'
import { VulykLogo } from './VulykLogo'

type Props = {
  projects: Project[]
  project: Project | null
  onSelectProject: (id: string) => void
}

function apiDocsUrl(): string {
  const base = (import.meta.env.VITE_API_URL as string | undefined) ?? ''
  return `${base.replace(/\/$/, '')}/api/docs`
}

export function Layout({ projects, project, onSelectProject }: Props) {
  const { user, status } = useAuth()
  const { t } = useI18n()
  const { can } = useProjectPermissions(project?.id ?? null)
  const location = useLocation()
  const [drawerOpen, setDrawerOpen] = useState(false)
  const [cheatSheetOpen, setCheatSheetOpen] = useState(false)
  const [paletteOpen, setPaletteOpen] = useState(false)
  const drawerTitleId = useId()

  useEffect(() => {
    setDrawerOpen(false)
  }, [location.pathname])

  // Keep case-list URL state (?suite=&q=…) when clicking Cases while already there;
  // from other sections only carry ?project=.
  const casesHomeTo = useMemo(() => {
    const params = new URLSearchParams(location.search)
    if (location.pathname === '/' || isCasesSectionPath(location.pathname)) {
      return { pathname: '/', search: location.search }
    }
    const next = new URLSearchParams()
    const project = params.get(PROJECT_QUERY)
    if (project) next.set(PROJECT_QUERY, project)
    const s = next.toString()
    return { pathname: '/', search: s ? `?${s}` : '' }
  }, [location.pathname, location.search])

  useEffect(() => {
    if (!drawerOpen) return
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setDrawerOpen(false)
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [drawerOpen])

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (shouldOpenCommandPalette(e)) {
        e.preventDefault()
        setCheatSheetOpen(false)
        setPaletteOpen(true)
        return
      }
      if (!shouldOpenShortcutCheatSheet(e)) return
      e.preventDefault()
      setPaletteOpen(false)
      setCheatSheetOpen(true)
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [])

  const showImport = can('import_cases')
  const showGenerate = can('llm_assist')
  const showChat = can('llm_assist')
  const showCi = can('trigger_ci') || can('manage_ci_config')
  const showAdmin =
    Boolean(user?.is_system_admin) ||
    can('manage_memberships') ||
    can('manage_api_tokens') ||
    can('manage_llm_config')
  const showReports = can('view_reports')

  const paletteItems = useMemo((): CommandPaletteItem[] => {
    const items: CommandPaletteItem[] = [
      { id: 'cases', label: t('nav.cases'), path: '/' },
      { id: 'runs', label: t('nav.runs'), path: '/runs' },
      { id: 'executions', label: t('nav.executions'), path: '/executions' },
    ]
    if (can('manage_requirements') || can('view_project')) {
      items.push({
        id: 'requirements',
        label: t('nav.requirements'),
        path: '/requirements',
      })
    }
    if (can('create_edit_cases') || can('view_project')) {
      items.push(
        { id: 'milestones', label: t('nav.milestones'), path: '/milestones' },
        { id: 'defects', label: t('nav.defects'), path: '/defects' },
        { id: 'tags', label: t('nav.tags'), path: '/tags' },
      )
    }
    if (showImport) {
      items.push({ id: 'import', label: t('nav.import'), path: '/import' })
    }
    if (showGenerate) {
      items.push(
        { id: 'generate', label: t('nav.generate'), path: '/generate' },
        { id: 'review', label: t('nav.review'), path: '/review' },
      )
    }
    if (showChat) {
      items.push({ id: 'chat', label: t('nav.chat'), path: '/chat' })
    }
    if (showCi) {
      items.push({ id: 'ci', label: t('nav.ci'), path: '/ci' })
    }
    if (showReports) {
      items.push({ id: 'reports', label: t('nav.reports'), path: '/reports' })
    }
    items.push(
      { id: 'settings', label: t('nav.mySettings'), path: '/settings' },
      { id: 'appearance', label: t('nav.appearance'), path: '/appearance' },
      { id: 'docs', label: t('nav.docs'), path: '/docs' },
    )
    if (showAdmin) {
      items.push({ id: 'admin', label: t('nav.admin'), path: '/admin' })
    }
    return items
  }, [
    t,
    can,
    showImport,
    showGenerate,
    showChat,
    showCi,
    showReports,
    showAdmin,
  ])

  return (
    <div
      className={`app-shell${drawerOpen ? ' drawer-open' : ''}`}
      {...testIdProps(TestIds.appShell)}
    >
      <a
        href="#content"
        className="skip-to-content"
        onClick={(e) => {
          e.preventDefault()
          const main = document.getElementById('content')
          main?.focus()
          main?.scrollIntoView({ block: 'start' })
        }}
        {...testIdProps(TestIds.skipToContent)}
      >
        {t('a11y.skipToContent')}
      </a>
      <PwaToasts />
      <ShortcutCheatSheet
        open={cheatSheetOpen}
        onClose={() => setCheatSheetOpen(false)}
      />
      <CommandPalette
        open={paletteOpen}
        onClose={() => setPaletteOpen(false)}
        items={paletteItems}
      />

      {drawerOpen && (
        <button
          type="button"
          className="drawer-backdrop"
          aria-label={t('nav.closeMenu')}
          onClick={() => setDrawerOpen(false)}
          {...testIdProps(TestIds.navDrawerBackdrop)}
        />
      )}

      <aside
        className="sidebar"
        id="nav-drawer"
        aria-labelledby={drawerTitleId}
        {...testIdProps(TestIds.navDrawer)}
      >
        <div className="brand-row">
          <div className="brand" id={drawerTitleId}>
            <VulykLogo linkHome linkTestId={TestIds.brandLogoLinkSidebar} />
            <span className="brand-tag">{t('layout.tag')}</span>
          </div>
          <button
            type="button"
            className="btn secondary drawer-close"
            onClick={() => setDrawerOpen(false)}
            {...testIdProps(TestIds.navDrawerClose)}
          >
            {t('nav.close')}
          </button>
        </div>

        <nav
          className="nav"
          aria-label={t('a11y.primaryNav')}
          {...testIdProps(TestIds.primaryNav)}
        >
          <NavLink
            to={casesHomeTo}
            end
            onClick={() => setDrawerOpen(false)}
            className={() =>
              isCasesSectionPath(location.pathname) ? 'active' : undefined
            }
            {...testIdProps(TestIds.navLinkCases)}
          >
            {t('nav.cases')}
          </NavLink>
          {can('manage_requirements') || can('view_project') ? (
            <NavLink
              to="/requirements"
              onClick={() => setDrawerOpen(false)}
              {...testIdProps(TestIds.navLinkRequirements)}
            >
              {t('nav.requirements')}
            </NavLink>
          ) : null}
          {can('create_edit_cases') || can('view_project') ? (
            <NavLink
              to="/milestones"
              onClick={() => setDrawerOpen(false)}
              {...testIdProps(TestIds.navLinkMilestones)}
            >
              {t('nav.milestones')}
            </NavLink>
          ) : null}
          {can('create_edit_cases') || can('view_project') ? (
            <NavLink
              to="/defects"
              onClick={() => setDrawerOpen(false)}
              {...testIdProps(TestIds.navLinkDefects)}
            >
              {t('nav.defects')}
            </NavLink>
          ) : null}
          {can('create_edit_cases') || can('view_project') ? (
            <NavLink
              to="/tags"
              onClick={() => setDrawerOpen(false)}
              {...testIdProps(TestIds.navLinkTags)}
            >
              {t('nav.tags')}
            </NavLink>
          ) : null}
          {showImport ? (
            <NavLink
              to="/import"
              onClick={() => setDrawerOpen(false)}
              {...testIdProps(TestIds.navLinkImport)}
            >
              {t('nav.import')}
            </NavLink>
          ) : null}
          {showGenerate ? (
            <NavLink
              to="/generate"
              onClick={() => setDrawerOpen(false)}
              {...testIdProps(TestIds.navLinkGenerate)}
            >
              {t('nav.generate')}
            </NavLink>
          ) : null}
          {showGenerate ? (
            <NavLink
              to="/review"
              onClick={() => setDrawerOpen(false)}
              {...testIdProps(TestIds.navLinkReview)}
            >
              {t('nav.review')}
            </NavLink>
          ) : null}
          {showChat ? (
            <NavLink
              to="/chat"
              onClick={() => setDrawerOpen(false)}
              {...testIdProps(TestIds.navLinkChat)}
            >
              {t('nav.chat')}
            </NavLink>
          ) : null}
          <NavLink
            to="/runs"
            onClick={() => setDrawerOpen(false)}
            className={() =>
              isRunsSectionPath(location.pathname) ? 'active' : undefined
            }
            {...testIdProps(TestIds.navLinkRuns)}
          >
            {t('nav.runs')}
          </NavLink>
          <NavLink
            to="/executions"
            onClick={() => setDrawerOpen(false)}
            {...testIdProps(TestIds.navLinkExecutions)}
          >
            {t('nav.executions')}
          </NavLink>
          {showCi ? (
            <NavLink
              to="/ci"
              onClick={() => setDrawerOpen(false)}
              {...testIdProps(TestIds.navLinkCi)}
            >
              {t('nav.ci')}
            </NavLink>
          ) : null}
          {showReports ? (
            <NavLink
              to="/reports"
              onClick={() => setDrawerOpen(false)}
              {...testIdProps(TestIds.navLinkReports)}
            >
              {t('nav.reports')}
            </NavLink>
          ) : null}
        </nav>
        <AppVersion />
      </aside>

      <div className="main">
        <header className="topbar">
          <div className="topbar-lead">
            <div className="topbar-brand">
              <VulykLogo
                markOnly
                linkHome
                testId={TestIds.headerBrandLogo}
                linkTestId={TestIds.brandLogoLinkTopbar}
              />
            </div>
            <button
              type="button"
              className="btn secondary menu-toggle"
              aria-expanded={drawerOpen}
              aria-controls="nav-drawer"
              onClick={() => setDrawerOpen((v) => !v)}
              {...testIdProps(TestIds.headerMenuToggle)}
            >
              {t('nav.menu')}
            </button>
            <h1>
              {project ? project.name : status?.instance_name || 'Vulyk'}
              {project?.is_sample ? (
                <>
                  {' '}
                  <SampleBadge testId="header-project-sample-badge" />
                </>
              ) : null}
            </h1>
          </div>
          <div className="topbar-actions">
            <label className="project-field">
              <span className="muted project-field-label">
                {t('nav.project')}
              </span>
              <select
                className="project-select"
                aria-label={t('nav.project')}
                value={project?.id ?? ''}
                onChange={(e) => onSelectProject(e.target.value)}
                disabled={projects.length === 0}
                {...testIdProps(TestIds.headerProjectSelect)}
              >
                {projects.length === 0 && (
                  <option value="">{t('layout.noProjects')}</option>
                )}
                {projects.map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.key} — {p.name}
                    {p.is_sample ? ` ${t('layout.sampleBadge')}` : ''}
                  </option>
                ))}
              </select>
            </label>
            <div className="topbar-icons">
              <LanguageMenu />
              <UserMenu showAdmin={showAdmin} apiDocsUrl={apiDocsUrl()} />
            </div>
          </div>
        </header>
        <main id="content" className="content" tabIndex={-1}>
          <Suspense fallback={<RouteFallback />}>
            <Outlet />
          </Suspense>
        </main>
        <BottomNav showReports={showReports} />
      </div>
    </div>
  )
}
