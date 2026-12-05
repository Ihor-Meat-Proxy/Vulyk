import { DocsLink } from './DocsLink'
import { useI18n } from '../i18n'
import { isCloudLlmProvider } from '../llm/providers'
import { TestIds, testIdProps } from '../testing'

type Props = {
  /** Active / resolved provider id (e.g. openrouter). */
  provider: string | null | undefined
  /** When true (admins), show which provider is in use. */
  showProvider?: boolean
}

/**
 * Persistent notice when a cloud LLM vendor will receive prompts.
 * Hidden for mock / local adapters (ollama, openai_compatible).
 */
export function LlmCloudDisclosure({
  provider,
  showProvider = false,
}: Props) {
  const { t } = useI18n()
  if (!isCloudLlmProvider(provider)) return null

  return (
    <p
      className="notice notice-warn"
      role="status"
      {...testIdProps(TestIds.llmCloudDisclosure)}
    >
      {t('llm.cloudDisclosure')}
      {showProvider && provider ? (
        <>
          {' '}
          <span {...testIdProps(TestIds.llmCloudDisclosureProvider)}>
            {t('llm.cloudDisclosureProvider', { provider })}
          </span>
        </>
      ) : null}{' '}
      <DocsLink to="/docs/ai" testIdSuffix="llm-cloud-disclosure" />
    </p>
  )
}
