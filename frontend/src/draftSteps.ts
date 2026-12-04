/** Editable case step row with a stable React key (server id or client uuid). */
export type DraftStep = {
  clientKey: string
  action: string
  expected_result: string
  data: string
  /** Present when this line belongs to an inserted shared-step block. */
  shared_step_id?: string | null
  /**
   * Present when this row is a call-to-test placeholder (one row; expansion is
   * execute-time only). Mutually exclusive with `shared_step_id` in the UI.
   */
  called_case_id?: string | null
}

export type ApiStepInput = {
  action: string
  expected_result: string
  data: string
  shared_step_id?: string | null
  called_case_id?: string | null
}

export type SharedStepLineInput = {
  action: string
  expected_result: string
  data: string
}

function newClientKey(): string {
  if (
    typeof crypto !== 'undefined' &&
    typeof crypto.randomUUID === 'function'
  ) {
    return crypto.randomUUID()
  }
  return `step-${Date.now()}-${Math.random().toString(36).slice(2, 10)}`
}

export function emptyDraftStep(): DraftStep {
  return {
    clientKey: newClientKey(),
    action: '',
    expected_result: '',
    data: '',
  }
}

export function draftStepsFromApi(
  steps: Array<{
    id: string
    action: string
    expected_result: string
    data: string
    shared_step_id?: string | null
    called_case_id?: string | null
  }>,
): DraftStep[] {
  return steps.map((s) => ({
    clientKey: s.id,
    action: s.action,
    expected_result: s.expected_result,
    data: s.data,
    ...(s.shared_step_id ? { shared_step_id: s.shared_step_id } : {}),
    ...(s.called_case_id ? { called_case_id: s.called_case_id } : {}),
  }))
}

/**
 * Strip client-only keys before PATCH/POST; keep `shared_step_id` or
 * `called_case_id` when set (mutually exclusive — call wins if both somehow set).
 */
export function stepsForApi(steps: DraftStep[]): ApiStepInput[] {
  return steps.map(
    ({ action, expected_result, data, shared_step_id, called_case_id }) => {
      const out: ApiStepInput = { action, expected_result, data }
      if (called_case_id) {
        out.called_case_id = called_case_id
        // Placeholder fields are ignored by the API; send empty for clarity.
        out.action = ''
        out.expected_result = ''
        out.data = ''
      } else if (shared_step_id) {
        out.shared_step_id = shared_step_id
      }
      return out
    },
  )
}

/** Inclusive [start, end] span of consecutive steps sharing `shared_step_id`. */
export function sharedStepBlockRange(
  steps: DraftStep[],
  index: number,
): { start: number; end: number; sharedStepId: string } | null {
  const id = steps[index]?.shared_step_id
  if (!id) return null
  let start = index
  while (start > 0 && steps[start - 1]?.shared_step_id === id) start -= 1
  let end = index
  while (end + 1 < steps.length && steps[end + 1]?.shared_step_id === id) {
    end += 1
  }
  return { start, end, sharedStepId: id }
}

/** True when `index` is the first line of a linked shared-step block. */
export function isSharedStepBlockStart(
  steps: DraftStep[],
  index: number,
): boolean {
  const step = steps[index]
  if (!step?.shared_step_id) return false
  if (index === 0) return true
  return steps[index - 1]?.shared_step_id !== step.shared_step_id
}

/**
 * Insert expanded lines from a shared step after `afterIndex`
 * (or at end when undefined). Each line keeps `shared_step_id`.
 */
export function insertSharedStepLines(
  steps: DraftStep[],
  sharedStepId: string,
  lines: SharedStepLineInput[],
  afterIndex?: number,
): DraftStep[] {
  const next = [...steps]
  const insertAt =
    afterIndex === undefined
      ? next.length
      : Math.min(afterIndex + 1, next.length)
  const drafts = lines.map((line) => ({
    clientKey: newClientKey(),
    action: line.action,
    expected_result: line.expected_result,
    data: line.data,
    shared_step_id: sharedStepId,
  }))
  next.splice(insertAt, 0, ...drafts)
  return next
}

/**
 * Replace the draft step at `index` with expanded shared-step lines
 * (used after creating a shared step from that row).
 */
export function replaceDraftStepWithShared(
  steps: DraftStep[],
  index: number,
  sharedStepId: string,
  lines: SharedStepLineInput[],
): DraftStep[] {
  if (index < 0 || index >= steps.length || lines.length === 0) return steps
  const next = [...steps]
  const drafts = lines.map((line) => ({
    clientKey: newClientKey(),
    action: line.action,
    expected_result: line.expected_result,
    data: line.data,
    shared_step_id: sharedStepId,
  }))
  next.splice(index, 1, ...drafts)
  return next
}

/** Remove the entire consecutive shared-step block containing `index`. */
export function removeSharedStepBlock(
  steps: DraftStep[],
  index: number,
): DraftStep[] {
  const range = sharedStepBlockRange(steps, index)
  if (!range) {
    return steps.filter((_, i) => i !== index)
  }
  return steps.filter((_, i) => i < range.start || i > range.end)
}

/** Clear `shared_step_id` on the block so lines become editable regular steps. */
export function unlinkSharedStepBlock(
  steps: DraftStep[],
  index: number,
): DraftStep[] {
  const range = sharedStepBlockRange(steps, index)
  if (!range) return steps
  return steps.map((step, i) => {
    if (i < range.start || i > range.end) return step
    const { shared_step_id: _, ...rest } = step
    return rest
  })
}

/** True when the step at `index` is a call-to-test placeholder. */
export function isCallToTestStep(steps: DraftStep[], index: number): boolean {
  return Boolean(steps[index]?.called_case_id)
}

/**
 * Insert a single call-to-test placeholder after `afterIndex` (or at end).
 * Does not expand callee steps — expansion is execute-time only.
 */
export function insertCallToTestStep(
  steps: DraftStep[],
  calledCaseId: string,
  afterIndex?: number,
): DraftStep[] {
  const next = [...steps]
  const insertAt =
    afterIndex === undefined
      ? next.length
      : Math.min(afterIndex + 1, next.length)
  next.splice(insertAt, 0, {
    clientKey: newClientKey(),
    action: '',
    expected_result: '',
    data: '',
    called_case_id: calledCaseId,
  })
  return next
}

/** Remove the call-to-test placeholder at `index` (no-op if not a call). */
export function removeCallToTestStep(
  steps: DraftStep[],
  index: number,
): DraftStep[] {
  if (!steps[index]?.called_case_id) return steps
  return steps.filter((_, i) => i !== index)
}
