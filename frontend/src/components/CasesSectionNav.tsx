import { useI18n } from '../i18n'
import { TestIds } from '../testing'
import { SectionSubnav, type SectionSubnavItem } from './SectionSubnav'

type Props = {
  /** Show Datasets / Shared steps links (same gate as the old sidebar items). */
  showLibraries: boolean
}

export function casesSectionNavItems(
  t: (key: string) => string,
  showLibraries: boolean,
): SectionSubnavItem[] {
  const items: SectionSubnavItem[] = [
    {
      to: '/',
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
  return (
    <SectionSubnav
      ariaLabel={t('a11y.casesSectionNav')}
      testId={TestIds.casesSectionSubnav}
      items={casesSectionNavItems(t, showLibraries)}
    />
  )
}
