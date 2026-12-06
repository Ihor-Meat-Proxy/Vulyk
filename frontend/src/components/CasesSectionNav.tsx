import { useMemo } from 'react'
import { useLocation, type To } from 'react-router-dom'
import { useI18n } from '../i18n'
import { PROJECT_QUERY } from '../lib/projectFromUrl'
import { TestIds } from '../testing'
import { SectionSubnav, type SectionSubnavItem } from './SectionSubnav'

type Props = {
  /** Show Datasets / Shared steps links (same gate as the old sidebar items). */
  showLibraries: boolean
}

export function casesSectionNavItems(
  t: (key: string) => string,
  showLibraries: boolean,
  casesHomeTo: To = '/',
): SectionSubnavItem[] {
  const items: SectionSubnavItem[] = [
    {
      to: casesHomeTo,
      label: t('nav.cases'),
      testId: TestIds.sectionSubnavCases,
      end: true,
    },
  ]
  if (showLibraries) {
    items.push(
      {
        to: '/shared-steps',
        label: t('nav.sharedSteps'),
        testId: TestIds.navLinkSharedSteps,
      },
      {
        to: '/datasets',
        label: t('nav.datasets'),
        testId: TestIds.navLinkDatasets,
      },
    )
  }
  return items
}

/** Cases › Shared steps / Datasets sub-navigation (reusable pattern for Runs). */
export function CasesSectionNav({ showLibraries }: Props) {
  const { t } = useI18n()
  const location = useLocation()
  const casesHomeTo = useMemo((): To => {
    // Stay on the case list: keep filters/sort/suite in the URL.
    if (location.pathname === '/') {
      return { pathname: '/', search: location.search }
    }
    const params = new URLSearchParams(location.search)
    const next = new URLSearchParams()
    const project = params.get(PROJECT_QUERY)
    if (project) next.set(PROJECT_QUERY, project)
    const s = next.toString()
    return { pathname: '/', search: s ? `?${s}` : '' }
  }, [location.pathname, location.search])

  return (
    <SectionSubnav
      ariaLabel={t('a11y.casesSectionNav')}
      testId={TestIds.casesSectionSubnav}
      items={casesSectionNavItems(t, showLibraries, casesHomeTo)}
    />
  )
}
