/** Editable case step row with a stable React key (server id or client uuid). */
export type DraftStep = {
  clientKey: string
  action: string
  expected_result: string
  data: string
  /** Present when this line belongs to an inserted shared-step block. */
  shared_step_id?: string | null
}

export type ApiStepInput = {
  action: string
  expected_result: string
  data: string
  shared_step_id?: string | null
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
  }>,
): DraftStep[] {
  return steps.map((s) => ({
    clientKey: s.id,
    action: s.action,
    expected_result: s.expected_result,
    data: s.data,
    ...(s.shared_step_id ? { shared_step_id: s.shared_step_id } : {}),
  }))
}

/** Strip client-only keys before PATCH/POST; keep shared_step_id when set. */
export function stepsForApi(steps: DraftStep[]): ApiStepInput[] {
  return steps.map(({ action, expected_result, data, shared_step_id }) => {
    const out: ApiStepInput = { action, expected_result, data }
    if (shared_step_id) {
      out.shared_step_id = shared_step_id
    }
    return out
  })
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
