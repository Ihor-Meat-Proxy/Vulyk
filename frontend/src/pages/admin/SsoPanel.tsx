import { useEffect, useMemo, useState, type FormEvent } from 'react'
import {
  api,
  type ProjectRole,
  type SsoProviderAdmin,
  type UpdateSsoProviderRequest,
} from '../../api'
import { useI18n } from '../../i18n'
import { PROJECT_ROLES, roleDisplayName } from '../../permissions'
import { TestIds, listItemProps, testIdProps } from '../../testing'

type Props = {
  providers: SsoProviderAdmin[]
  onChanged: () => void
  onError: (msg: string) => void
}

type ExtraShape = {
  idp_x509_certificate?: string
  attribute_map?: Record<string, unknown>
  jit_project_id?: string
  [key: string]: unknown
}

function parseExtra(value: unknown): ExtraShape {
  if (value && typeof value === 'object' && !Array.isArray(value)) {
    return { ...(value as ExtraShape) }
  }
  return {}
}

function asJsonText(value: unknown): string {
  if (value == null) return ''
  try {
    return JSON.stringify(value, null, 2)
  } catch {
    return ''
  }
}

function parseJsonObject(text: string, label: string): Record<string, unknown> {
  const trimmed = text.trim()
  if (!trimmed) return {}
  let parsed: unknown
  try {
    parsed = JSON.parse(trimmed)
  } catch {
    throw new Error(`${label}: invalid JSON`)
  }
  if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
    throw new Error(`${label}: must be a JSON object`)
  }
  return parsed as Record<string, unknown>
}

export function SsoPanel({ providers, onChanged, onError }: Props) {
  const { t } = useI18n()
  const [selectedId, setSelectedId] = useState<string | null>(null)
  const selected = useMemo(
    () => providers.find((p) => p.id === selectedId) ?? null,
    [providers, selectedId],
  )

  const [displayName, setDisplayName] = useState('')
  const [clientId, setClientId] = useState('')
  const [clientSecret, setClientSecret] = useState('')
  const [issuerUrl, setIssuerUrl] = useState('')
  const [authorizationEndpoint, setAuthorizationEndpoint] = useState('')
  const [tokenEndpoint, setTokenEndpoint] = useState('')
  const [userinfoEndpoint, setUserinfoEndpoint] = useState('')
  const [jwksUri, setJwksUri] = useState('')
  const [scopes, setScopes] = useState('')
  const [enabled, setEnabled] = useState(false)
  const [defaultRole, setDefaultRole] = useState<ProjectRole>('viewer')
  const [allowedDomains, setAllowedDomains] = useState('')
  const [groupRoleMapping, setGroupRoleMapping] = useState('')
  const [idpCert, setIdpCert] = useState('')
  const [attributeMap, setAttributeMap] = useState('')
  const [jitProjectId, setJitProjectId] = useState('')
  const [saving, setSaving] = useState(false)

  const isSaml = selected?.provider_key === 'saml'
  const publicOrigin =
    typeof window !== 'undefined' ? window.location.origin : ''

  useEffect(() => {
    if (!selected) return
    const extra = parseExtra(selected.extra_config)
    setDisplayName(selected.display_name)
    setClientId(selected.client_id)
    setClientSecret('')
    setIssuerUrl(selected.issuer_url ?? '')
    setAuthorizationEndpoint(selected.authorization_endpoint ?? '')
    setTokenEndpoint(selected.token_endpoint ?? '')
    setUserinfoEndpoint(selected.userinfo_endpoint ?? '')
    setJwksUri(selected.jwks_uri ?? '')
    setScopes(selected.scopes)
    setEnabled(selected.enabled)
    setDefaultRole(selected.default_role)
    setAllowedDomains(selected.allowed_email_domains.join(', '))
    setGroupRoleMapping(asJsonText(selected.group_role_mapping))
    setIdpCert(
      typeof extra.idp_x509_certificate === 'string'
        ? extra.idp_x509_certificate
        : '',
    )
    setAttributeMap(asJsonText(extra.attribute_map ?? {}))
    setJitProjectId(
      typeof extra.jit_project_id === 'string' ? extra.jit_project_id : '',
    )
  }, [selected])

  const toggleEnabled = async (p: SsoProviderAdmin) => {
    try {
      await api.updateSsoProvider(p.id, { enabled: !p.enabled })
      onChanged()
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err))
    }
  }

  const onSave = async (e: FormEvent) => {
    e.preventDefault()
    if (!selected) return
    setSaving(true)
    try {
      const mapping = parseJsonObject(
        groupRoleMapping,
        t('admin.ssoGroupRoleMapping'),
      )
      const attrMap = isSaml
        ? parseJsonObject(attributeMap, t('admin.ssoAttributeMap'))
        : undefined
      const extra = parseExtra(selected.extra_config)
      if (isSaml) {
        if (idpCert.trim()) extra.idp_x509_certificate = idpCert.trim()
        else delete extra.idp_x509_certificate
        extra.attribute_map = attrMap
      }
      const jit = jitProjectId.trim()
      if (jit) extra.jit_project_id = jit
      else delete extra.jit_project_id

      const body: UpdateSsoProviderRequest = {
        display_name: displayName.trim() || selected.display_name,
        enabled,
        client_id: clientId.trim(),
        issuer_url: issuerUrl.trim() || null,
        authorization_endpoint: authorizationEndpoint.trim() || null,
        scopes: scopes.trim() || selected.scopes,
        default_role: defaultRole,
        group_role_mapping: mapping,
        allowed_email_domains: allowedDomains
          .split(/[,\s]+/)
          .map((d) => d.trim().toLowerCase())
          .filter(Boolean),
        extra_config: extra,
      }
      if (!isSaml) {
        body.token_endpoint = tokenEndpoint.trim() || null
        body.userinfo_endpoint = userinfoEndpoint.trim() || null
        body.jwks_uri = jwksUri.trim() || null
        if (clientSecret.trim()) body.client_secret = clientSecret.trim()
      }

      await api.updateSsoProvider(selected.id, body)
      setClientSecret('')
      onChanged()
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err))
    } finally {
      setSaving(false)
    }
  }

  return (
    <div className="panel">
      <h3>{t('admin.sso')}</h3>
      <p className="muted">{t('admin.ssoHelp')}</p>
      <table className="table" {...testIdProps(TestIds.adminSsoList)}>
        <thead>
          <tr>
            <th>{t('admin.ssoColKey')}</th>
            <th>{t('admin.ssoColName')}</th>
            <th>{t('admin.ssoColClientId')}</th>
            <th>{t('admin.ssoColEnabled')}</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {providers.map((p, index) => (
            <tr
              key={p.id}
              {...listItemProps(TestIds.adminSsoRow, {
                entityId: p.id,
                entityKey: p.provider_key,
                index,
              })}
            >
              <td>
                <code>{p.provider_key}</code>
              </td>
              <td>{p.display_name}</td>
              <td className="muted">{p.client_id || '—'}</td>
              <td>{p.enabled ? t('admin.yes') : t('admin.no')}</td>
              <td className="row-actions">
                <button
                  type="button"
                  className="btn secondary"
                  onClick={() => setSelectedId(p.id)}
                  {...testIdProps(TestIds.adminSsoConfigureButton)}
                >
                  {t('admin.ssoConfigure')}
                </button>
                <button
                  type="button"
                  className="btn secondary"
                  onClick={() => void toggleEnabled(p)}
                  {...testIdProps(TestIds.adminSsoToggleButton)}
                >
                  {p.enabled ? t('admin.ssoDisable') : t('admin.ssoEnable')}
                </button>
              </td>
            </tr>
          ))}
          {providers.length === 0 && (
            <tr>
              <td colSpan={5} className="muted">
                {t('admin.ssoEmpty')}
              </td>
            </tr>
          )}
        </tbody>
      </table>

      {selected && (
        <form
          className="stack-form"
          onSubmit={(e) => void onSave(e)}
          {...testIdProps(TestIds.adminSsoForm)}
        >
          <h4>
            {t('admin.ssoEditTitle', { name: selected.display_name })}{' '}
            <code>{selected.provider_key}</code>
          </h4>

          {isSaml && (
            <div className="muted" {...testIdProps(TestIds.adminSsoSamlUrls)}>
              <p>
                {t('admin.ssoAcsUrl')}:{' '}
                <code>{`${publicOrigin}/api/v1/auth/sso/saml/acs`}</code>
              </p>
              <p>
                {t('admin.ssoMetadataUrl')}:{' '}
                <code>{`${publicOrigin}/api/v1/auth/sso/saml/metadata`}</code>
              </p>
            </div>
          )}

          <label className="field">
            <span>{t('admin.ssoDisplayName')}</span>
            <input
              value={displayName}
              onChange={(e) => setDisplayName(e.target.value)}
              {...testIdProps(TestIds.adminSsoDisplayNameInput)}
            />
          </label>
          <label className="field">
            <span>
              {isSaml ? t('admin.ssoSpEntityId') : t('admin.ssoColClientId')}
            </span>
            <input
              value={clientId}
              onChange={(e) => setClientId(e.target.value)}
              {...testIdProps(TestIds.adminSsoClientIdInput)}
            />
          </label>
          {!isSaml && (
            <label className="field">
              <span>{t('admin.ssoClientSecret')}</span>
              <input
                type="password"
                autoComplete="new-password"
                value={clientSecret}
                placeholder={
                  selected.has_client_secret
                    ? t('admin.ssoClientSecretKeep')
                    : undefined
                }
                onChange={(e) => setClientSecret(e.target.value)}
                {...testIdProps(TestIds.adminSsoClientSecretInput)}
              />
            </label>
          )}
          <label className="field">
            <span>
              {isSaml ? t('admin.ssoIdpEntityId') : t('admin.ssoIssuerUrl')}
            </span>
            <input
              value={issuerUrl}
              onChange={(e) => setIssuerUrl(e.target.value)}
              {...testIdProps(TestIds.adminSsoIssuerInput)}
            />
          </label>
          <label className="field">
            <span>
              {isSaml
                ? t('admin.ssoIdpSsoUrl')
                : t('admin.ssoAuthorizationEndpoint')}
            </span>
            <input
              value={authorizationEndpoint}
              onChange={(e) => setAuthorizationEndpoint(e.target.value)}
              {...testIdProps(TestIds.adminSsoAuthorizationInput)}
            />
          </label>
          {!isSaml && (
            <>
              <label className="field">
                <span>{t('admin.ssoTokenEndpoint')}</span>
                <input
                  value={tokenEndpoint}
                  onChange={(e) => setTokenEndpoint(e.target.value)}
                  {...testIdProps(TestIds.adminSsoTokenInput)}
                />
              </label>
              <label className="field">
                <span>{t('admin.ssoUserinfoEndpoint')}</span>
                <input
                  value={userinfoEndpoint}
                  onChange={(e) => setUserinfoEndpoint(e.target.value)}
                  {...testIdProps(TestIds.adminSsoUserinfoInput)}
                />
              </label>
              <label className="field">
                <span>{t('admin.ssoJwksUri')}</span>
                <input
                  value={jwksUri}
                  onChange={(e) => setJwksUri(e.target.value)}
                  {...testIdProps(TestIds.adminSsoJwksInput)}
                />
              </label>
              <label className="field">
                <span>{t('admin.ssoScopes')}</span>
                <input
                  value={scopes}
                  onChange={(e) => setScopes(e.target.value)}
                  {...testIdProps(TestIds.adminSsoScopesInput)}
                />
              </label>
            </>
          )}
          {isSaml && (
            <>
              <label className="field">
                <span>{t('admin.ssoIdpCert')}</span>
                <textarea
                  rows={6}
                  value={idpCert}
                  onChange={(e) => setIdpCert(e.target.value)}
                  {...testIdProps(TestIds.adminSsoIdpCertInput)}
                />
              </label>
              <label className="field">
                <span>{t('admin.ssoAttributeMap')}</span>
                <textarea
                  rows={4}
                  value={attributeMap}
                  onChange={(e) => setAttributeMap(e.target.value)}
                  {...testIdProps(TestIds.adminSsoAttributeMapInput)}
                />
                <span className="muted">{t('admin.ssoAttributeMapHelp')}</span>
              </label>
            </>
          )}
          <label className="field">
            <span>{t('admin.ssoDefaultRole')}</span>
            <select
              value={defaultRole}
              onChange={(e) => setDefaultRole(e.target.value as ProjectRole)}
              {...testIdProps(TestIds.adminSsoDefaultRoleSelect)}
            >
              {PROJECT_ROLES.map((r) => (
                <option key={r} value={r}>
                  {roleDisplayName(r)}
                </option>
              ))}
            </select>
          </label>
          <label className="field">
            <span>{t('admin.ssoAllowedDomains')}</span>
            <input
              value={allowedDomains}
              onChange={(e) => setAllowedDomains(e.target.value)}
              placeholder={t('admin.ssoAllowedDomainsPlaceholder')}
              {...testIdProps(TestIds.adminSsoAllowedDomainsInput)}
            />
          </label>
          <label className="field">
            <span>{t('admin.ssoGroupRoleMapping')}</span>
            <textarea
              rows={4}
              value={groupRoleMapping}
              onChange={(e) => setGroupRoleMapping(e.target.value)}
              {...testIdProps(TestIds.adminSsoGroupRoleMappingInput)}
            />
            <span className="muted">{t('admin.ssoGroupRoleMappingHelp')}</span>
          </label>
          <label className="field">
            <span>{t('admin.ssoJitProjectId')}</span>
            <input
              value={jitProjectId}
              onChange={(e) => setJitProjectId(e.target.value)}
              {...testIdProps(TestIds.adminSsoJitProjectIdInput)}
            />
            <span className="muted">{t('admin.ssoJitProjectIdHelp')}</span>
          </label>
          <label className="checkbox-row">
            <input
              type="checkbox"
              checked={enabled}
              onChange={(e) => setEnabled(e.target.checked)}
              {...testIdProps(TestIds.adminSsoEnabledCheckbox)}
            />
            <span>{t('admin.ssoColEnabled')}</span>
          </label>
          <div className="row-actions">
            <button
              className="btn"
              type="submit"
              disabled={saving}
              {...testIdProps(TestIds.adminSsoSaveButton)}
            >
              {t('common.save')}
            </button>
            <button
              className="btn secondary"
              type="button"
              onClick={() => setSelectedId(null)}
              {...testIdProps(TestIds.adminSsoCancelButton)}
            >
              {t('common.cancel')}
            </button>
          </div>
        </form>
      )}
    </div>
  )
}
