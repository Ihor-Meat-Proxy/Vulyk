import { Link } from 'react-router-dom'
import { testIdProps } from '../testing'

type Props = {
  ariaLabel: string
  parentTo: string
  parentLabel: string
  currentLabel: string
  navTestId: string
  parentTestId: string
  currentTestId: string
}

/** Simple parent › current trail for section library pages. */
export function SectionBreadcrumbs({
  ariaLabel,
  parentTo,
  parentLabel,
  currentLabel,
  navTestId,
  parentTestId,
  currentTestId,
}: Props) {
  return (
    <nav
      className="breadcrumbs"
      aria-label={ariaLabel}
      {...testIdProps(navTestId)}
    >
      <Link to={parentTo} {...testIdProps(parentTestId)}>
        {parentLabel}
      </Link>
      <span aria-hidden>/</span>
      <span aria-current="page" {...testIdProps(currentTestId)}>
        {currentLabel}
      </span>
    </nav>
  )
}
