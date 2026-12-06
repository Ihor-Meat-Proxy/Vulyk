import { NavLink, type To } from 'react-router-dom'
import { testIdProps } from '../testing'

export type SectionSubnavItem = {
  to: To
  label: string
  testId: string
  end?: boolean
}

type Props = {
  ariaLabel: string
  items: SectionSubnavItem[]
  testId?: string
}

function toKey(to: To): string {
  if (typeof to === 'string') return to
  return `${to.pathname ?? ''}${to.search ?? ''}${to.hash ?? ''}`
}

/** Tab-like links under a primary sidebar section (Cases, Runs, …). */
export function SectionSubnav({ ariaLabel, items, testId }: Props) {
  if (items.length === 0) return null

  return (
    <nav
      className="section-subnav"
      aria-label={ariaLabel}
      {...(testId ? testIdProps(testId) : {})}
    >
      {items.map((item) => (
        <NavLink
          key={toKey(item.to)}
          to={item.to}
          end={item.end}
          className={({ isActive }) => (isActive ? 'active' : undefined)}
          {...testIdProps(item.testId)}
        >
          {item.label}
        </NavLink>
      ))}
    </nav>
  )
}
