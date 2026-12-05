import { useEffect } from 'react'
import { useLocation } from 'react-router-dom'
import { useI18n } from '../i18n'
import {
  formatDocumentTitle,
  resolveRouteTitle,
} from '../lib/documentTitle'

/**
 * Keep `document.title` in sync with route, project, locale, and auth screens
 * that render outside the main `<Routes>` tree.
 */
export function useDocumentTitle(opts: {
  projectName?: string | null
  /** When set, ignore the pathname page key (setup / login / password / MFA). */
  overridePageKey?: string | null
}) {
  const { pathname } = useLocation()
  const { t, locale } = useI18n()
  const { projectName, overridePageKey } = opts

  useEffect(() => {
    const route = overridePageKey
      ? { pageKey: overridePageKey, entityKey: undefined as string | undefined }
      : resolveRouteTitle(pathname)
    const includeProject = !overridePageKey
    document.title = formatDocumentTitle({
      pageName: t(route.pageKey),
      projectName: includeProject ? projectName : null,
      entityKey: route.entityKey,
    })
  }, [pathname, projectName, overridePageKey, t, locale])
}
