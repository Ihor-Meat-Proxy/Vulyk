/** Paths that belong under the Cases sidebar item (library pages). */
export function isCasesSectionPath(pathname: string): boolean {
  return (
    pathname === '/' ||
    pathname === '/shared-steps' ||
    pathname.startsWith('/shared-steps/') ||
    pathname === '/datasets' ||
    pathname.startsWith('/datasets/')
  )
}

/** Paths that belong under the Runs sidebar item (library pages). */
export function isRunsSectionPath(pathname: string): boolean {
  return (
    pathname === '/runs' ||
    pathname.startsWith('/runs/') ||
    pathname === '/configurations' ||
    pathname.startsWith('/configurations/')
  )
}
