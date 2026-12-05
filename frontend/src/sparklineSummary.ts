/** Count sparkline bar statuses for the accessible text alternative. */
export function countSparklineStatuses(statuses: string[]): {
  total: number
  passed: number
  failed: number
  other: number
} {
  let passed = 0
  let failed = 0
  let other = 0
  for (const status of statuses) {
    const lo = status.toLowerCase()
    if (lo === 'passed') passed += 1
    else if (lo === 'failed') failed += 1
    else other += 1
  }
  return { total: statuses.length, passed, failed, other }
}
