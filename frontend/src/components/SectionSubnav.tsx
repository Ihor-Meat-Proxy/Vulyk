import { NavLink } from 'react-router-dom'
import { testIdProps } from '../testing'

export type SectionSubnavItem = {
  to: string
  label: string
  testId: string
  end?: boolean
}

type Props = {
  ariaLabel: string
  items: SectionSubnavItem[]
  testId?: string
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
          key={item.to}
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
