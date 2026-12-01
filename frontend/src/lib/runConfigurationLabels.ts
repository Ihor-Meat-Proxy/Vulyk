import { api, type RunConfigurationView } from '../api'

/**
 * Resolve run_configurations.id → label for matrix cell display (#238).
 */
export async function resolveRunConfigurationLabels(
  projectId: string,
  runId: string,
): Promise<Record<string, string>> {
  const cells = await api.listRunConfigurations(projectId, runId)
  return labelsFromRunConfigurations(cells)
}

export function labelsFromRunConfigurations(
  cells: RunConfigurationView[],
): Record<string, string> {
  const out: Record<string, string> = {}
  for (const cell of cells) {
    out[cell.id] = cell.label?.trim() || cell.id
  }
  return out
}

/**
 * Cartesian product size for selected library configurations grouped by
 * group (matches CreateRun matrix expansion).
 */
export function matrixComboCount(
  groups: { id: string; configurationIds: string[] }[],
  selectedIds: Iterable<string>,
): number {
  const selected = new Set(
    [...selectedIds].filter((id) => Boolean(id && id.trim())),
  )
  if (selected.size === 0) return 0
  let product = 1
  let anyGroup = false
  for (const group of groups) {
    const n = group.configurationIds.filter((id) => selected.has(id)).length
    if (n > 0) {
      product *= n
      anyGroup = true
    }
  }
  return anyGroup ? product : 0
}
