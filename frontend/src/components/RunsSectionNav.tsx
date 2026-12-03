import { useI18n } from '../i18n'
import { TestIds } from '../testing'
import { SectionSubnav, type SectionSubnavItem } from './SectionSubnav'

type Props = {
  /** Show Configurations link (same gate as the old sidebar item). */
  showLibraries: boolean
}

export function runsSectionNavItems(
  t: (key: string) => string,
  showLibraries: boolean,
): SectionSubnavItem[] {
  const items: SectionSubnavItem[] = [
    {
      to: '/runs',
      label: t('nav.runs'),
      testId: TestIds.sectionSubnavRuns,
      end: true,
    },
  ]
  if (showLibraries) {
    items.push({
      to: '/configurations',
      label: t('nav.configurations'),
      testId: TestIds.navLinkConfigurations,
    })
  }
  return items
}

/** Runs › Configurations sub-navigation (same pattern as CasesSectionNav). */
export function RunsSectionNav({ showLibraries }: Props) {
  const { t } = useI18n()
  return (
    <SectionSubnav
      ariaLabel={t('a11y.runsSectionNav')}
      testId={TestIds.runsSectionSubnav}
      items={runsSectionNavItems(t, showLibraries)}
    />
  )
}
