import { describe, expect, it } from 'vitest'
import { isCloudLlmProvider, resolveLlmConfig } from './providers'
import type { LlmConfig } from '../api'

describe('isCloudLlmProvider', () => {
  it('hides disclosure for mock and local adapters', () => {
    expect(isCloudLlmProvider('mock')).toBe(false)
    expect(isCloudLlmProvider('ollama')).toBe(false)
    expect(isCloudLlmProvider('openai_compatible')).toBe(false)
    expect(isCloudLlmProvider(null)).toBe(false)
    expect(isCloudLlmProvider('')).toBe(false)
  })

  it('shows disclosure for hosted vendors', () => {
    expect(isCloudLlmProvider('openrouter')).toBe(true)
    expect(isCloudLlmProvider('openai')).toBe(true)
    expect(isCloudLlmProvider('anthropic')).toBe(true)
    expect(isCloudLlmProvider('gemini')).toBe(true)
    expect(isCloudLlmProvider('xai')).toBe(true)
  })
})

describe('resolveLlmConfig', () => {
  const base = {
    base_url: null,
    model: 'm',
    has_api_key: false,
    created_at: '',
    updated_at: '',
  }

  it('prefers selected id, then project default', () => {
    const configs: LlmConfig[] = [
      {
        ...base,
        id: 'g',
        project_id: null,
        provider: 'openrouter',
        name: 'Global',
        is_default: true,
      },
      {
        ...base,
        id: 'p',
        project_id: 'proj',
        provider: 'mock',
        name: 'Project',
        is_default: true,
      },
    ]
    expect(resolveLlmConfig(configs, 'proj', 'g')?.id).toBe('g')
    expect(resolveLlmConfig(configs, 'proj')?.id).toBe('p')
  })
})
