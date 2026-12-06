import type { LlmConfig } from '../api'

/** Providers that keep prompts on-prem / offline (no cloud egress). */
const LOCAL_LLM_PROVIDERS = new Set(['mock', 'ollama', 'openai_compatible'])

/** True when prompts leave the operator network to a hosted vendor. */
export function isCloudLlmProvider(
  provider: string | null | undefined,
): boolean {
  if (!provider) return false
  return !LOCAL_LLM_PROVIDERS.has(provider)
}

/** Same resolution order as Generate/Chat model preselection. */
export function resolveLlmConfig(
  configs: LlmConfig[],
  projectId: string | null,
  selectedId?: string,
): LlmConfig | null {
  if (selectedId) {
    const pinned = configs.find((c) => c.id === selectedId)
    if (pinned) return pinned
  }
  if (!configs.length) return null
  return (
    configs.find((c) => c.project_id === projectId && c.is_default) ??
    configs.find((c) => c.is_default) ??
    configs[0] ??
    null
  )
}
