import {
  createContext,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from 'react'
import { matchPath, useLocation } from 'react-router-dom'
import { useI18n } from './i18n'

const BRAND = 'Vulyk'

/** Join non-empty title segments with middle dots; always end with the brand. */
export function formatDocumentTitle(
  ...parts: Array<string | null | undefined>
): string {
  const cleaned = parts
    .map((p) => p?.trim())
    .filter((p): p is string => Boolean(p && p.length > 0))
  const withoutBrand = cleaned.filter(
    (p) => p.toLowerCase() !== BRAND.toLowerCase(),
  )
  return [...withoutBrand, BRAND].join(' · ')
}

type EntityCtx = {
  entityLabel: string | null
  setEntityLabel: (label: string | null) => void
}

const DocumentTitleEntityContext = createContext<EntityCtx | null>(null)

/** Detail pages call this so the shared title owner can include the entity key/name. */
export function useDocumentTitleEntity(label: string | null | undefined) {
  const ctx = useContext(DocumentTitleEntityContext)
  useEffect(() => {
    if (!ctx) return
    ctx.setEntityLabel(label?.trim() ? label.trim() : null)
    return () => ctx.setEntityLabel(null)
  }, [ctx, label])
}

/** Nav / document-title page label for a pathname (null if unknown). */
export function pageLabelForPath(
  pathname: string,
  t: (key: string) => string,
): string | null {
  if (matchPath('/login', pathname)) return t('nav.signIn')
  if (matchPath('/cases/:caseId', pathname)) return t('nav.cases')
  if (matchPath('/runs/:runId', pathname)) return t('nav.runs')
  if (matchPath('/reports/runs/:runId', pathname)) return t('nav.reports')
  if (matchPath('/reports/coverage', pathname)) return t('nav.reports')
  if (matchPath('/reports', pathname)) return t('nav.reports')
  if (matchPath('/executions/*', pathname) || matchPath('/executions', pathname))
    return t('nav.executions')
  if (matchPath('/requirements', pathname)) return t('nav.requirements')
  if (matchPath('/shared-steps', pathname)) return t('nav.sharedSteps')
  if (matchPath('/datasets', pathname)) return t('nav.datasets')
  if (matchPath('/configurations', pathname)) return t('nav.configurations')
  if (matchPath('/milestones', pathname)) return t('nav.milestones')
  if (matchPath('/defects', pathname)) return t('nav.defects')
  if (matchPath('/tags', pathname)) return t('nav.tags')
  if (matchPath('/import', pathname)) return t('nav.import')
  if (matchPath('/generate', pathname)) return t('nav.generate')
  if (matchPath('/review', pathname)) return t('nav.review')
  if (matchPath('/chat', pathname)) return t('nav.chat')
  if (matchPath('/runs', pathname)) return t('nav.runs')
  if (matchPath('/ci', pathname)) return t('nav.ci')
  if (matchPath('/admin', pathname)) return t('nav.admin')
  if (matchPath('/appearance', pathname)) return t('nav.appearance')
  if (matchPath('/settings', pathname)) return t('nav.mySettings')
  if (matchPath('/docs/:docId', pathname) || matchPath('/docs', pathname))
    return t('nav.docs')
  if (pathname === '/' || pathname === '') return t('nav.cases')
  return null
}

type ProviderProps = {
  projectName?: string | null
  /** Auth screens rendered outside <Routes> (login / setup / password). */
  authPageLabel?: string | null
  children: ReactNode
}

/**
 * Owns `document.title` for the app. Primary routes get page · project · Vulyk;
 * detail pages register an entity label (case key / run id) via
 * `useDocumentTitleEntity`.
 */
export function DocumentTitleProvider({
  projectName,
  authPageLabel,
  children,
}: ProviderProps) {
  const { t, locale } = useI18n()
  const location = useLocation()
  const [entityLabel, setEntityLabel] = useState<string | null>(null)
  const ctx = useMemo(
    () => ({ entityLabel, setEntityLabel }),
    [entityLabel],
  )

  useEffect(() => {
    if (authPageLabel) {
      document.title = formatDocumentTitle(authPageLabel)
      return
    }
    const page = pageLabelForPath(location.pathname, t)
    document.title = formatDocumentTitle(
      entityLabel,
      page,
      projectName,
    )
  }, [
    authPageLabel,
    entityLabel,
    locale,
    location.pathname,
    projectName,
    t,
  ])

  return (
    <DocumentTitleEntityContext.Provider value={ctx}>
      {children}
    </DocumentTitleEntityContext.Provider>
  )
}
