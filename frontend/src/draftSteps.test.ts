import { describe, expect, it } from 'vitest'
import {
  draftStepsFromApi,
  emptyDraftStep,
  insertCallToTestStep,
  insertSharedStepLines,
  replaceDraftStepWithShared,
  isCallToTestStep,
  isSharedStepBlockStart,
  removeCallToTestStep,
  removeSharedStepBlock,
  stepsForApi,
  unlinkSharedStepBlock,
} from './draftSteps'

describe('draftSteps', () => {
  it('assigns distinct client keys for empty steps', () => {
    const a = emptyDraftStep()
    const b = emptyDraftStep()
    expect(a.clientKey).toBeTruthy()
    expect(b.clientKey).toBeTruthy()
    expect(a.clientKey).not.toBe(b.clientKey)
  })

  it('reuses server step ids as client keys', () => {
    const drafts = draftStepsFromApi([
      {
        id: 'step-uuid-1',
        action: 'Open',
        expected_result: 'Visible',
        data: '',
      },
    ])
    expect(drafts[0]?.clientKey).toBe('step-uuid-1')
    expect(stepsForApi(drafts)).toEqual([
      { action: 'Open', expected_result: 'Visible', data: '' },
    ])
  })

  it('omits clientKey from API payload', () => {
    const step = emptyDraftStep()
    step.action = 'Click'
    const payload = stepsForApi([step])
    expect(payload[0]).toEqual({
      action: 'Click',
      expected_result: '',
      data: '',
    })
    expect(payload[0]).not.toHaveProperty('clientKey')
  })

  it('preserves shared_step_id through fromApi → forApi round-trip', () => {
    const drafts = draftStepsFromApi([
      {
        id: 's1',
        action: 'Login',
        expected_result: 'OK',
        data: '',
        shared_step_id: 'shared-1',
      },
      {
        id: 's2',
        action: 'Open menu',
        expected_result: 'Visible',
        data: 'x',
        shared_step_id: 'shared-1',
      },
      {
        id: 's3',
        action: 'Custom',
        expected_result: 'Done',
        data: '',
      },
    ])
    expect(drafts[0]?.shared_step_id).toBe('shared-1')
    expect(drafts[1]?.shared_step_id).toBe('shared-1')
    expect(drafts[2]?.shared_step_id).toBeUndefined()
    expect(stepsForApi(drafts)).toEqual([
      {
        action: 'Login',
        expected_result: 'OK',
        data: '',
        shared_step_id: 'shared-1',
      },
      {
        action: 'Open menu',
        expected_result: 'Visible',
        data: 'x',
        shared_step_id: 'shared-1',
      },
      { action: 'Custom', expected_result: 'Done', data: '' },
    ])
  })

  it('inserts expanded shared-step lines with shared_step_id', () => {
    const base = [emptyDraftStep()]
    base[0]!.action = 'Before'
    const next = insertSharedStepLines(
      base,
      'shared-abc',
      [
        { action: 'A1', expected_result: 'E1', data: '' },
        { action: 'A2', expected_result: 'E2', data: 'd' },
      ],
      0,
    )
    expect(next).toHaveLength(3)
    expect(next[0]?.action).toBe('Before')
    expect(next[1]?.shared_step_id).toBe('shared-abc')
    expect(next[1]?.action).toBe('A1')
    expect(next[2]?.shared_step_id).toBe('shared-abc')
    expect(next[2]?.action).toBe('A2')
    expect(isSharedStepBlockStart(next, 1)).toBe(true)
    expect(isSharedStepBlockStart(next, 2)).toBe(false)
  })

  it('replaces a draft step with a linked shared-step block', () => {
    const base = [emptyDraftStep(), emptyDraftStep()]
    base[0]!.action = 'Keep'
    base[1]!.action = 'Promote me'
    base[1]!.expected_result = 'Done'
    const next = replaceDraftStepWithShared(base, 1, 'shared-new', [
      {
        action: 'Promote me',
        expected_result: 'Done',
        data: '',
      },
    ])
    expect(next).toHaveLength(2)
    expect(next[0]?.action).toBe('Keep')
    expect(next[0]?.shared_step_id).toBeUndefined()
    expect(next[1]?.shared_step_id).toBe('shared-new')
    expect(next[1]?.action).toBe('Promote me')
    expect(isSharedStepBlockStart(next, 1)).toBe(true)
  })

  it('removes the entire consecutive shared-step block', () => {
    const drafts = draftStepsFromApi([
      { id: 'a', action: 'Before', expected_result: '', data: '' },
      {
        id: 'b',
        action: 'S1',
        expected_result: '',
        data: '',
        shared_step_id: 'sh',
      },
      {
        id: 'c',
        action: 'S2',
        expected_result: '',
        data: '',
        shared_step_id: 'sh',
      },
      { id: 'd', action: 'After', expected_result: '', data: '' },
    ])
    const removed = removeSharedStepBlock(drafts, 2)
    expect(removed.map((s) => s.action)).toEqual(['Before', 'After'])
  })

  it('unlinks a shared-step block so lines become regular steps', () => {
    const drafts = draftStepsFromApi([
      {
        id: 'b',
        action: 'S1',
        expected_result: '',
        data: '',
        shared_step_id: 'sh',
      },
      {
        id: 'c',
        action: 'S2',
        expected_result: '',
        data: '',
        shared_step_id: 'sh',
      },
    ])
    const unlinked = unlinkSharedStepBlock(drafts, 0)
    expect(unlinked[0]?.shared_step_id).toBeUndefined()
    expect(unlinked[1]?.shared_step_id).toBeUndefined()
    expect(stepsForApi(unlinked)).toEqual([
      { action: 'S1', expected_result: '', data: '' },
      { action: 'S2', expected_result: '', data: '' },
    ])
  })

  it('preserves called_case_id through fromApi → forApi round-trip', () => {
    const drafts = draftStepsFromApi([
      { id: 'a', action: 'Before', expected_result: 'ok', data: '' },
      {
        id: 'b',
        action: '',
        expected_result: '',
        data: '',
        called_case_id: 'case-callee',
      },
      { id: 'c', action: 'After', expected_result: 'done', data: 'x' },
    ])
    expect(drafts[1]?.called_case_id).toBe('case-callee')
    expect(drafts[1]?.shared_step_id).toBeUndefined()
    expect(stepsForApi(drafts)).toEqual([
      { action: 'Before', expected_result: 'ok', data: '' },
      {
        action: '',
        expected_result: '',
        data: '',
        called_case_id: 'case-callee',
      },
      { action: 'After', expected_result: 'done', data: 'x' },
    ])
  })

  it('inserts a single call-to-test placeholder without expanding lines', () => {
    const base = [emptyDraftStep()]
    base[0]!.action = 'Before'
    const next = insertCallToTestStep(base, 'callee-uuid', 0)
    expect(next).toHaveLength(2)
    expect(next[0]?.action).toBe('Before')
    expect(next[1]?.called_case_id).toBe('callee-uuid')
    expect(next[1]?.shared_step_id).toBeUndefined()
    expect(next[1]?.action).toBe('')
    expect(isCallToTestStep(next, 1)).toBe(true)
    expect(isCallToTestStep(next, 0)).toBe(false)
    expect(stepsForApi(next)[1]).toEqual({
      action: '',
      expected_result: '',
      data: '',
      called_case_id: 'callee-uuid',
    })
  })

  it('removes a call-to-test placeholder', () => {
    const drafts = draftStepsFromApi([
      { id: 'a', action: 'Before', expected_result: '', data: '' },
      {
        id: 'b',
        action: '',
        expected_result: '',
        data: '',
        called_case_id: 'c1',
      },
      { id: 'c', action: 'After', expected_result: '', data: '' },
    ])
    const removed = removeCallToTestStep(drafts, 1)
    expect(removed.map((s) => s.clientKey)).toEqual(['a', 'c'])
    expect(removeCallToTestStep(drafts, 0)).toBe(drafts)
  })

  it('keeps call and shared inserts mutually exclusive in API payloads', () => {
    let steps = [emptyDraftStep()]
    steps[0]!.action = 'Seed'
    steps = insertSharedStepLines(steps, 'shared-1', [
      { action: 'S1', expected_result: 'E1', data: '' },
    ])
    steps = insertCallToTestStep(steps, 'case-2')
    const payload = stepsForApi(steps)
    expect(payload).toHaveLength(3)
    expect(payload[1]?.shared_step_id).toBe('shared-1')
    expect(payload[1]?.called_case_id).toBeUndefined()
    expect(payload[2]?.called_case_id).toBe('case-2')
    expect(payload[2]?.shared_step_id).toBeUndefined()
  })
})
