import type { DraftStep } from '../draftSteps'
import { draftStepsFromApi, stepsForApi } from '../draftSteps'
import type { TestCaseDetail } from '../api'

/** Editable case fields compared on a 409 conflict. */
export type CaseConflictSnapshot = {
  title: string
  description: string
  precondition: string
  automationId: string
  priority: string
  status: string
  tagInput: string
  steps: DraftStep[]
  fieldValues: Record<string, unknown>
}

export type ConflictFieldId =
  | 'title'
  | 'description'
  | 'precondition'
  | 'automationId'
  | 'priority'
  | 'status'
  | 'tagInput'
  | 'steps'
  | `cf:${string}`

export type ConflictFieldDiff = {
  id: ConflictFieldId
  /** i18n key when set; otherwise `label` is plain text (custom fields). */
  labelKey?: string
  label?: string
  local: string
  server: string
}

export type ConflictChoice = 'local' | 'server'

function displayValue(value: unknown): string {
  if (value == null) return ''
  if (typeof value === 'string') return value
  try {
    return JSON.stringify(value)
  } catch {
    return String(value)
  }
}

function stepsPreview(steps: DraftStep[]): string {
  if (steps.length === 0) return ''
  const lines = steps.map((s, i) => {
    if (s.called_case_id) return `${i + 1}. [call ${s.called_case_id}]`
    if (s.shared_step_id) return `${i + 1}. [shared ${s.shared_step_id}]`
    const action = s.action.trim() || '—'
    const expected = s.expected_result.trim()
    return expected
      ? `${i + 1}. ${action} → ${expected}`
      : `${i + 1}. ${action}`
  })
  return lines.join('\n')
}

function stepsEqual(a: DraftStep[], b: DraftStep[]): boolean {
  return JSON.stringify(stepsForApi(a)) === JSON.stringify(stepsForApi(b))
}

export function snapshotFromDetail(data: TestCaseDetail): CaseConflictSnapshot {
  const fieldValues: Record<string, unknown> = {}
  for (const cf of data.custom_fields) {
    fieldValues[cf.field_id] = cf.value ?? null
  }
  return {
    title: data.case.title,
    description: data.case.description,
    precondition: data.case.precondition,
    automationId: data.case.automation_id ?? '',
    priority: data.case.priority,
    status: data.case.status,
    tagInput: data.tags.map((tag) => tag.name).join(', '),
    steps: draftStepsFromApi(data.steps),
    fieldValues,
  }
}

/** Fields that differ between local edits and the server copy. */
export function conflictDiffs(
  local: CaseConflictSnapshot,
  server: CaseConflictSnapshot,
  fieldNames?: Record<string, string>,
): ConflictFieldDiff[] {
  const out: ConflictFieldDiff[] = []
  const scalar: Array<{
    id: Exclude<ConflictFieldId, 'steps' | `cf:${string}`>
    labelKey: string
    local: string
    server: string
  }> = [
    {
      id: 'title',
      labelKey: 'cases.title',
      local: local.title,
      server: server.title,
    },
    {
      id: 'description',
      labelKey: 'cases.description',
      local: local.description,
      server: server.description,
    },
    {
      id: 'precondition',
      labelKey: 'cases.preconditions',
      local: local.precondition,
      server: server.precondition,
    },
    {
      id: 'automationId',
      labelKey: 'cases.automationId',
      local: local.automationId,
      server: server.automationId,
    },
    {
      id: 'priority',
      labelKey: 'cases.colPriority',
      local: local.priority,
      server: server.priority,
    },
    {
      id: 'status',
      labelKey: 'cases.colStatus',
      local: local.status,
      server: server.status,
    },
    {
      id: 'tagInput',
      labelKey: 'cases.colTags',
      local: local.tagInput,
      server: server.tagInput,
    },
  ]
  for (const row of scalar) {
    if (row.local !== row.server) out.push(row)
  }
  if (!stepsEqual(local.steps, server.steps)) {
    out.push({
      id: 'steps',
      labelKey: 'cases.steps',
      local: stepsPreview(local.steps),
      server: stepsPreview(server.steps),
    })
  }
  const fieldIds = new Set([
    ...Object.keys(local.fieldValues),
    ...Object.keys(server.fieldValues),
  ])
  for (const fieldId of [...fieldIds].sort()) {
    const lv = displayValue(local.fieldValues[fieldId])
    const sv = displayValue(server.fieldValues[fieldId])
    if (lv === sv) continue
    out.push({
      id: `cf:${fieldId}`,
      label: fieldNames?.[fieldId] ?? fieldId,
      local: lv,
      server: sv,
    })
  }
  return out
}

/** Build a merged snapshot from per-field local/server choices. */
export function applyConflictChoices(
  local: CaseConflictSnapshot,
  server: CaseConflictSnapshot,
  choices: Partial<Record<ConflictFieldId, ConflictChoice>>,
): CaseConflictSnapshot {
  const pick = <K extends keyof CaseConflictSnapshot>(
    key: K,
    fieldId: ConflictFieldId,
  ): CaseConflictSnapshot[K] =>
    (choices[fieldId] ?? 'local') === 'server' ? server[key] : local[key]

  const fieldValues: Record<string, unknown> = { ...local.fieldValues }
  for (const fieldId of new Set([
    ...Object.keys(local.fieldValues),
    ...Object.keys(server.fieldValues),
  ])) {
    const id = `cf:${fieldId}` as ConflictFieldId
    fieldValues[fieldId] =
      (choices[id] ?? 'local') === 'server'
        ? server.fieldValues[fieldId]
        : local.fieldValues[fieldId]
  }

  return {
    title: pick('title', 'title'),
    description: pick('description', 'description'),
    precondition: pick('precondition', 'precondition'),
    automationId: pick('automationId', 'automationId'),
    priority: pick('priority', 'priority'),
    status: pick('status', 'status'),
    tagInput: pick('tagInput', 'tagInput'),
    steps: pick('steps', 'steps'),
    fieldValues,
  }
}
