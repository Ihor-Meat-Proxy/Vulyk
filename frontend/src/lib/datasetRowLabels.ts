import { api, type DatasetRowView } from '../api'

export type DatasetRowLabelInfo = {
  label: string | null
  values: Record<string, string>
  valuesSummary: string
}

export function summarizeDatasetValues(
  values: Record<string, string> | null | undefined,
): string {
  if (!values) return ''
  return Object.entries(values)
    .map(([key, value]) => `${key}=${value}`)
    .join(', ')
}

export function displayDatasetRow(
  info: DatasetRowLabelInfo | null | undefined,
): string {
  if (!info) return ''
  const label = info.label?.trim()
  if (label) return label
  return info.valuesSummary
}

function infoFromRow(row: DatasetRowView): DatasetRowLabelInfo {
  return {
    label: row.label,
    values: row.values,
    valuesSummary: summarizeDatasetValues(row.values),
  }
}

/**
 * Resolve dataset_row_id → label / values for run queue display.
 * Walks project datasets until every requested id is found (or exhausted).
 */
export async function resolveDatasetRowLabels(
  projectId: string,
  rowIds: Iterable<string | null | undefined>,
): Promise<Record<string, DatasetRowLabelInfo>> {
  const needed = new Set(
    [...rowIds].filter((id): id is string => Boolean(id && id.trim())),
  )
  const out: Record<string, DatasetRowLabelInfo> = {}
  if (needed.size === 0) return out

  const summaries = await api.listDatasets(projectId)
  for (const summary of summaries) {
    if (needed.size === 0) break
    const detail = await api.getDataset(projectId, summary.id)
    for (const row of detail.rows) {
      if (!needed.has(row.id)) continue
      out[row.id] = infoFromRow(row)
      needed.delete(row.id)
    }
  }
  return out
}
