import { isEntityUuid } from './runUrls'

/** Product name — always last segment of `document.title` (not translated). */
export const DOCUMENT_TITLE_APP = 'Vulyk'

const SEP = ' · '

export type RouteTitleSpec = {
  /** i18n key for the page name (nav.*, login.title, …). */
  pageKey: string
  /** Human entity key from the URL when viewing a single record. */
  entityKey?: string
}

/**
 * Map a pathname to page i18n key + optional entity key.
 * Entity keys that are bare UUIDs are omitted (slug/display_id preferred after redirect).
 */
export function resolveRouteTitle(pathname: string): RouteTitleSpec {
  const path = pathname.replace(/\/+$/, '') || '/'
  const segments = path === '/' ? [] : path.slice(1).split('/')

  const entity = (raw: string | undefined): string | undefined => {
    if (!raw) return undefined
    let decoded = raw
    try {
      decoded = decodeURIComponent(raw)
    } catch {
      /* keep raw */
    }
    const trimmed = decoded.trim()
    if (!trimmed || isEntityUuid(trimmed)) return undefined
    return trimmed
  }

  if (path === '/' || path === '') {
    return { pageKey: 'nav.cases' }
  }

  const head = segments[0]

  if (head === 'cases' && segments[1]) {
    return { pageKey: 'nav.cases', entityKey: entity(segments[1]) }
  }
  if (head === 'runs' && segments[1]) {
    return { pageKey: 'nav.runs', entityKey: entity(segments[1]) }
  }
  if (head === 'reports' && segments[1] === 'runs' && segments[2]) {
    return { pageKey: 'nav.reports', entityKey: entity(segments[2]) }
  }
  if (head === 'reports') {
    return { pageKey: 'nav.reports' }
  }
  if (head === 'executions' && segments[1] === 'runs' && segments[2]) {
    const caseEntity = segments[3] === 'cases' ? entity(segments[4]) : undefined
    return {
      pageKey: 'nav.executions',
      entityKey: caseEntity ?? entity(segments[2]),
    }
  }
  if (head === 'executions' && segments[1] === 'iterations' && segments[2]) {
    return { pageKey: 'nav.executions', entityKey: entity(segments[2]) }
  }
  if (head === 'executions') {
    return { pageKey: 'nav.executions' }
  }
  if (head === 'docs') {
    return { pageKey: 'nav.docs' }
  }

  const exact: Record<string, string> = {
    requirements: 'nav.requirements',
    'shared-steps': 'nav.sharedSteps',
    datasets: 'nav.datasets',
    configurations: 'nav.configurations',
    milestones: 'nav.milestones',
    defects: 'nav.defects',
    tags: 'nav.tags',
    import: 'nav.import',
    generate: 'nav.generate',
    review: 'nav.review',
    chat: 'nav.chat',
    ci: 'nav.ci',
    admin: 'nav.admin',
    appearance: 'nav.appearance',
    settings: 'nav.mySettings',
    login: 'login.title',
    runs: 'nav.runs',
  }

  if (segments.length === 1 && exact[head]) {
    return { pageKey: exact[head] }
  }

  return { pageKey: 'notFound.title' }
}

/** `entity · page · project · Vulyk` (omit empty parts). */
export function formatDocumentTitle(opts: {
  pageName: string
  projectName?: string | null
  entityKey?: string | null
}): string {
  const parts = [opts.entityKey, opts.pageName, opts.projectName]
    .map((p) => (typeof p === 'string' ? p.trim() : ''))
    .filter(Boolean)
  parts.push(DOCUMENT_TITLE_APP)
  return parts.join(SEP)
}
