import { useEffect, useMemo, useState, type FormEvent } from 'react'
import { Link } from 'react-router-dom'
import {
  api,
  type ApiTokenPublic,
  type AutomationRepo,
  type AutomationRepoBranch,
  OUTBOUND_WEBHOOK_EVENTS,
  type CiUnmatchedPolicy,
  type OutboundWebhookDelivery,
  type OutboundWebhookEndpoint,
  type PasskeyPublic,
  type Project,
  type ProjectCiToken,
  type ProjectRole,
} from '../api'
import { useAuth } from '../auth'
import { CreateTokenForm } from '../components/CreateTokenForm'
import { PasswordRequirements } from '../components/PasswordRequirements'
import { useToast } from '../components/ToastProvider'
import { friendlyErrorMessage } from '../friendlyError'
import { useConfirmDialog } from '../hooks/useConfirmDialog'
import { usePromptDialog } from '../hooks/usePromptDialog'
import { LOCALES, useI18n, type Locale } from '../i18n'
import { writeClipboard } from '../lib/clipboard'
import { DEFAULT_PASSWORD_POLICY, passwordMeetsPolicy } from '../passwordPolicy'
import { can } from '../permissions'
import { TestIds, listChildProps, listItemProps, testIdProps } from '../testing'
import { browserTimeZone, normalizeTimeZone } from '../timezone'
import {
  credentialToJson,
  creationOptionsFromServer,
  isWebAuthnCancel,
  isWebAuthnSupported,
} from '../webauthn'

const CI_GUIDE_URL =
  'https://github.com/Ihor-Meat-Proxy/Vulyk/blob/main/docs/guides/ci-integration.md'

type NotifyPrefs = {
  notify_email: boolean
  notify_in_app: boolean
  notify_run_updates: boolean
}

function readNotify(
  prefs:
    | {
        notify_email?: boolean
        notify_in_app?: boolean
        notify_run_updates?: boolean
      }
    | null
    | undefined,
): NotifyPrefs {
  return {
    notify_email: prefs?.notify_email ?? true,
    notify_in_app: prefs?.notify_in_app ?? true,
    notify_run_updates: prefs?.notify_run_updates ?? true,
  }
}

type RepoFormState = {
  id: string | null
  name: string
  provider: string
  remote_url: string
  branch: string
  subpath: string
  token: string
  actions_token: string
  ci_workflow_file: string
  ci_workflow_ref: string
  poll_interval_minutes: number
  webhook_secret: string
  webhook_url: string
  project_ids: string[]
}

const emptyRepoForm = (): RepoFormState => ({
  id: null,
  name: '',
  provider: 'github',
  remote_url: '',
  branch: 'main',
  subpath: '',
  token: '',
  actions_token: '',
  ci_workflow_file: '',
  ci_workflow_ref: 'main',
  poll_interval_minutes: 15,
  webhook_secret: '',
  webhook_url: '',
  project_ids: [],
})

function formatRateLimitMessage(
  t: (key: string, vars?: Record<string, string | number>) => string,
  resetAt: string | null | undefined,
): string {
  const local = resetAt
    ? new Date(resetAt).toLocaleString()
    : t('settings.automationRateLimitUnknownReset')
  return t('settings.automationRateLimit', { reset: local })
}

function formatRepoStatus(
  t: (key: string, vars?: Record<string, string | number>) => string,
  repo: AutomationRepo,
): string {
  const indexed = repo.last_indexed_at
    ? t('settings.automationLastIndexed', {
        time: new Date(repo.last_indexed_at).toLocaleString(),
      })
    : ''
  const sha = repo.commit_sha ? repo.commit_sha.slice(0, 8) : ''
  const trigger = repo.last_index_trigger
    ? t(
        `settings.automationTrigger.${repo.last_index_trigger}` as 'settings.automationTrigger.manual',
      )
    : ''
  return [
    repo.index_status,
    t('settings.automationFilesChunks', {
      files: repo.file_count,
      chunks: repo.chunk_count,
    }),
    indexed,
    sha ? t('settings.automationSha', { sha }) : '',
    trigger ? t('settings.automationTriggerLabel', { trigger }) : '',
    repo.has_token ? t('settings.automationTokenSet') : '',
  ]
    .filter(Boolean)
    .join(' · ')
}

type SettingsProps = {
  /** Active project from the shell selector — preferred default for CI tokens. */
  activeProjectId?: string | null
  /** When role policy requires TOTP, only the MFA enroll panel is shown. */
  forceMfaEnrollment?: boolean
}

function ciTokenEnvBlock(
  secret: string,
  t: (key: string, vars?: Record<string, string | number>) => string,
  opts: { baseUrl?: string; projectId?: string; caseKeyPrefix?: string } = {},
): string {
  const baseUrl = (opts.baseUrl || '').replace(/\/$/, '')
  const lines = [
    t('settings.ciTokenComment'),
    `VULYK_CI_TOKEN=${secret}`,
    t('settings.ciTokenAliasComment'),
    t('settings.ciTokenAliasLine', { secret }),
  ]
  if (baseUrl) {
    lines.push(`VULYK_URL=${baseUrl}`)
  }
  if (opts.projectId) {
    lines.push(`VULYK_PROJECT_ID=${opts.projectId}`)
  }
  if (opts.caseKeyPrefix) {
    lines.push(`VULYK_CASE_KEY_PREFIX=${opts.caseKeyPrefix}`)
  }
  return lines.join('\n')
}

export function Settings({
  activeProjectId = null,
  forceMfaEnrollment = false,
}: SettingsProps) {
  const {
    user,
    status,
    refreshStatus,
    changePassword: changePasswordAuth,
  } = useAuth()
  const { t, locale, setLocale } = useI18n()
  const { toast } = useToast()
  const { confirmAsync, confirmDialog } = useConfirmDialog()
  const { promptAsync, promptDialog } = usePromptDialog()
  const policy = status?.password_policy ?? DEFAULT_PASSWORD_POLICY
  const [displayName, setDisplayName] = useState(user?.display_name ?? '')
  const [timezone, setTimezone] = useState(
    normalizeTimeZone(user?.timezone) || browserTimeZone(),
  )
  const [notify, setNotify] = useState<NotifyPrefs>(() =>
    readNotify(user?.preferences),
  )
  const [tokens, setTokens] = useState<ApiTokenPublic[]>([])
  const [secretOnce, setSecretOnce] = useState<string | null>(null)
  const [canTokens, setCanTokens] = useState(false)
  const [currentPassword, setCurrentPassword] = useState('')
  const [newPassword, setNewPassword] = useState('')
  const [confirmPassword, setConfirmPassword] = useState('')
  /** After first password submit — enables aria-invalid / field messages. */
  const [passwordAttempted, setPasswordAttempted] = useState(false)
  const [passwordBlurred, setPasswordBlurred] = useState({
    newPassword: false,
    confirmPassword: false,
  })
  const [passkeys, setPasskeys] = useState<PasskeyPublic[]>([])
  const [passkeyBusy, setPasskeyBusy] = useState(false)
  const [passkeyError, setPasskeyError] = useState<string | null>(null)
  const [mfaEnabled, setMfaEnabled] = useState(false)
  const [mfaSetupSecret, setMfaSetupSecret] = useState<string | null>(null)
  const [mfaSetupOtpauth, setMfaSetupOtpauth] = useState<string | null>(null)
  const [mfaConfirmCode, setMfaConfirmCode] = useState('')
  const [mfaRecoveryCodes, setMfaRecoveryCodes] = useState<string[] | null>(
    null,
  )
  const [mfaDisablePassword, setMfaDisablePassword] = useState('')
  const [mfaDisableCode, setMfaDisableCode] = useState('')
  const [mfaBusy, setMfaBusy] = useState(false)
  const [mfaError, setMfaError] = useState<string | null>(null)
  const [message, setMessage] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)

  const [projects, setProjects] = useState<Project[]>([])
  const [projectRoles, setProjectRoles] = useState<Record<string, ProjectRole>>(
    {},
  )
  const [repos, setRepos] = useState<AutomationRepo[]>([])
  const [repoForm, setRepoForm] = useState<RepoFormState>(emptyRepoForm)
  const [repoBusy, setRepoBusy] = useState(false)
  const [repoBranches, setRepoBranches] = useState<AutomationRepoBranch[]>([])
  const [repoInfo, setRepoInfo] = useState<string | null>(null)
  const [canAutomation, setCanAutomation] = useState(false)

  const [ciProjectId, setCiProjectId] = useState('')
  const [ciTokens, setCiTokens] = useState<ProjectCiToken[]>([])
  const [ciTokenName, setCiTokenName] = useState('github-main')
  const [ciUnmatchedPolicy, setCiUnmatchedPolicy] =
    useState<CiUnmatchedPolicy>('off')
  const [ciPolicyBusy, setCiPolicyBusy] = useState(false)
  const [ciSecretOnce, setCiSecretOnce] = useState<string | null>(null)
  const [ciCopyNotice, setCiCopyNotice] = useState<string | null>(null)
  const [canCiTokens, setCanCiTokens] = useState(false)
  const [canOutboundWebhooks, setCanOutboundWebhooks] = useState(false)
  const [whProjectId, setWhProjectId] = useState('')
  const [whEndpoints, setWhEndpoints] = useState<OutboundWebhookEndpoint[]>([])
  const [whName, setWhName] = useState('integrations')
  const [whUrl, setWhUrl] = useState('')
  const [whFormat, setWhFormat] = useState('generic')
  const [whEvents, setWhEvents] = useState<string[]>([
    'run.created',
    'result.created',
  ])
  const [whSecretOnce, setWhSecretOnce] = useState<string | null>(null)
  const [whBusy, setWhBusy] = useState(false)
  const [whSelectedId, setWhSelectedId] = useState('')
  const [whDeliveries, setWhDeliveries] = useState<OutboundWebhookDelivery[]>(
    [],
  )

  useEffect(() => {
    setDisplayName(user?.display_name ?? '')
    setTimezone(normalizeTimeZone(user?.timezone) || browserTimeZone())
    setNotify(readNotify(user?.preferences))
  }, [user])

  const refreshTokens = async () => {
    try {
      setTokens(await api.listTokens())
      setCanTokens(true)
    } catch {
      setCanTokens(false)
      setTokens([])
    }
  }

  const refreshPasskeys = async () => {
    try {
      setPasskeys(await api.listPasskeys())
      setPasskeyError(null)
    } catch (err) {
      setPasskeys([])
      setPasskeyError(friendlyErrorMessage(err, t))
    }
  }

  const refreshMfa = async () => {
    try {
      const statusMfa = await api.mfaStatus()
      setMfaEnabled(statusMfa.mfa_totp_enabled)
      setMfaError(null)
    } catch (err) {
      setMfaError(err instanceof Error ? err.message : String(err))
    }
  }

  const refreshRepos = async () => {
    try {
      setRepos(await api.listAutomationRepos())
    } catch {
      setRepos([])
    }
  }

  const refreshCiTokens = async (projectId: string) => {
    if (!projectId) {
      setCiTokens([])
      return
    }
    try {
      setCiTokens(await api.listProjectCiTokens(projectId))
    } catch {
      setCiTokens([])
    }
  }

  useEffect(() => {
    if (!user) return
    void refreshTokens()
    void refreshPasskeys()
    void refreshMfa()
    let cancelled = false
    void (async () => {
      try {
        const list = await api.listProjects()
        if (cancelled) return
        setProjects(list)
        const roles: Record<string, ProjectRole> = {}
        await Promise.all(
          list.map(async (p) => {
            try {
              const rows = await api.listMemberships(p.id)
              const mine = rows.find((m) => m.user_id === user.id)
              if (mine) roles[p.id] = mine.role
            } catch {
              /* no access */
            }
          }),
        )
        if (cancelled) return
        setProjectRoles(roles)
        const isAdmin = Boolean(user.is_system_admin)
        const anyAutomation = Object.values(roles).some((role) =>
          can({ role, isSystemAdmin: isAdmin }, 'manage_automation_repo'),
        )
        const anyCi = Object.values(roles).some((role) =>
          can({ role, isSystemAdmin: isAdmin }, 'manage_api_tokens'),
        )
        const anyWh = Object.values(roles).some((role) =>
          can({ role, isSystemAdmin: isAdmin }, 'manage_ci_config'),
        )
        setCanAutomation(isAdmin || anyAutomation)
        setCanCiTokens(isAdmin || anyCi)
        setCanOutboundWebhooks(isAdmin || anyWh)
        if (isAdmin || anyAutomation) {
          await refreshRepos()
        }
        const eligible = list.filter((p) =>
          can(
            { role: roles[p.id] ?? null, isSystemAdmin: isAdmin },
            'manage_api_tokens',
          ),
        )
        const preferred =
          (activeProjectId &&
            eligible.find((p) => p.id === activeProjectId)?.id) ||
          eligible[0]?.id ||
          ''
        if (preferred) {
          setCiProjectId((cur) => {
            if (cur && eligible.some((p) => p.id === cur)) return cur
            return preferred
          })
        }
      } catch {
        if (!cancelled) {
          setProjects([])
          setCanAutomation(Boolean(user.is_system_admin))
          setCanCiTokens(Boolean(user.is_system_admin))
          setCanOutboundWebhooks(Boolean(user.is_system_admin))
        }
      }
    })()
    return () => {
      cancelled = true
    }
  }, [user?.id, activeProjectId])

  useEffect(() => {
    if (!ciProjectId || !canCiTokens) return
    void refreshCiTokens(ciProjectId)
  }, [ciProjectId, canCiTokens])

  const refreshOutboundWebhooks = async (projectId: string) => {
    if (!projectId) {
      setWhEndpoints([])
      setWhDeliveries([])
      return
    }
    try {
      setWhEndpoints(await api.listOutboundWebhooks(projectId))
    } catch {
      setWhEndpoints([])
    }
  }

  const refreshWhDeliveries = async (projectId: string, endpointId: string) => {
    if (!projectId || !endpointId) {
      setWhDeliveries([])
      return
    }
    try {
      const page = await api.listOutboundWebhookDeliveries(
        projectId,
        endpointId,
        {
          limit: 20,
        },
      )
      setWhDeliveries(page.items)
    } catch {
      setWhDeliveries([])
    }
  }

  useEffect(() => {
    if (!whProjectId || !canOutboundWebhooks) return
    void refreshOutboundWebhooks(whProjectId)
  }, [whProjectId, canOutboundWebhooks])

  useEffect(() => {
    if (!whProjectId || !whSelectedId || !canOutboundWebhooks) return
    void refreshWhDeliveries(whProjectId, whSelectedId)
  }, [whProjectId, whSelectedId, canOutboundWebhooks])

  useEffect(() => {
    if (!canOutboundWebhooks || projects.length === 0) return
    const isAdmin = Boolean(user?.is_system_admin)
    const eligible = projects.filter((p) =>
      can(
        { role: projectRoles[p.id] ?? null, isSystemAdmin: isAdmin },
        'manage_ci_config',
      ),
    )
    const preferred =
      (ciProjectId && eligible.some((p) => p.id === ciProjectId)
        ? ciProjectId
        : eligible[0]?.id) || ''
    if (preferred) {
      setWhProjectId((cur) =>
        cur && eligible.some((p) => p.id === cur) ? cur : preferred,
      )
    }
  }, [
    canOutboundWebhooks,
    projects,
    projectRoles,
    ciProjectId,
    user?.is_system_admin,
  ])

  useEffect(() => {
    if (!ciProjectId) {
      setCiUnmatchedPolicy('off')
      return
    }
    const p = projects.find((x) => x.id === ciProjectId)
    const raw = (p?.ci_unmatched_policy || 'off') as CiUnmatchedPolicy
    setCiUnmatchedPolicy(
      ['off', 'create_passed', 'create_all', 'fail_unmatched'].includes(raw)
        ? raw
        : 'off',
    )
  }, [ciProjectId, projects])

  const canEditCiPolicy = useMemo(() => {
    if (!ciProjectId) return false
    return can(
      {
        role: projectRoles[ciProjectId] ?? null,
        isSystemAdmin: Boolean(user?.is_system_admin),
      },
      'update_project',
    )
  }, [ciProjectId, projectRoles, user?.is_system_admin])

  const onSaveCiUnmatchedPolicy = async (e: FormEvent) => {
    e.preventDefault()
    if (!ciProjectId || !canEditCiPolicy || ciPolicyBusy) return
    setCiPolicyBusy(true)
    setError(null)
    setMessage(null)
    try {
      const updated = await api.updateProject(ciProjectId, {
        ci_unmatched_policy: ciUnmatchedPolicy,
      })
      setProjects((prev) =>
        prev.map((p) => (p.id === updated.id ? { ...p, ...updated } : p)),
      )
      setMessage(t('settings.saved'))
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setCiPolicyBusy(false)
    }
  }

  useEffect(() => {
    if (!canCiTokens) return
    if (typeof window === 'undefined') return
    if (window.location.hash !== '#ci-tokens') return
    const el = document.getElementById('ci-tokens')
    el?.scrollIntoView({ behavior: 'smooth', block: 'start' })
  }, [canCiTokens, ciTokens.length])

  useEffect(() => {
    if (!activeProjectId || !canCiTokens || projects.length === 0) return
    const eligible = projects.some(
      (p) =>
        p.id === activeProjectId &&
        can(
          {
            role: projectRoles[p.id] ?? null,
            isSystemAdmin: Boolean(user?.is_system_admin),
          },
          'manage_api_tokens',
        ),
    )
    if (eligible) setCiProjectId(activeProjectId)
    // Only re-default when the shell active project changes.
    // eslint-disable-next-line react-hooks/exhaustive-deps -- projects/roles loaded in parallel
  }, [activeProjectId, canCiTokens])

  const projectsForCi = useMemo(
    () =>
      projects.filter((p) =>
        can(
          {
            role: projectRoles[p.id] ?? null,
            isSystemAdmin: Boolean(user?.is_system_admin),
          },
          'manage_api_tokens',
        ),
      ),
    [projects, projectRoles, user?.is_system_admin],
  )

  const projectsForAutomation = useMemo(
    () =>
      projects.filter((p) =>
        can(
          {
            role: projectRoles[p.id] ?? null,
            isSystemAdmin: Boolean(user?.is_system_admin),
          },
          'manage_automation_repo',
        ),
      ),
    [projects, projectRoles, user?.is_system_admin],
  )

  if (!user) {
    return (
      <div className="panel">
        <h1 {...testIdProps(TestIds.pageHeading)}>{t('settings.title')}</h1>
        <p className="muted">{t('nav.signIn')}</p>
        <Link
          className="btn"
          to="/login"
          {...testIdProps(TestIds.settingsSignInLink)}
        >
          {t('nav.signIn')}
        </Link>
      </div>
    )
  }

  const onSaveProfile = async (e: FormEvent) => {
    e.preventDefault()
    setBusy(true)
    setError(null)
    setMessage(null)
    try {
      await api.updateMe({
        display_name: displayName.trim() || user.display_name,
        locale,
        timezone: normalizeTimeZone(timezone.trim()) || undefined,
        preferences: {
          theme: user.preferences.theme,
          font_size: user.preferences.font_size,
          density: user.preferences.density,
          reduced_motion: user.preferences.reduced_motion,
          notify_email: notify.notify_email,
          notify_in_app: notify.notify_in_app,
          notify_run_updates: notify.notify_run_updates,
        },
      })
      await refreshStatus()
      setMessage(t('settings.saved'))
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const onRegisterPasskey = async () => {
    if (!isWebAuthnSupported()) {
      setPasskeyError(t('settings.passkeyUnsupported'))
      return
    }
    const name = await promptAsync({
      title: t('settings.passkeyRegister'),
      label: t('settings.passkeyNamePrompt'),
      initialValue: t('settings.passkeyDefaultName'),
      inputTestId: TestIds.settingsPasskeyNameInput,
    })
    if (!name?.trim()) return
    setPasskeyBusy(true)
    setPasskeyError(null)
    setMessage(null)
    try {
      const begin = await api.passkeyRegisterBegin()
      const createOptions = creationOptionsFromServer(begin.options)
      const credential = (await navigator.credentials.create(
        createOptions,
      )) as PublicKeyCredential | null
      if (!credential) {
        throw new Error('passkey credential missing')
      }
      await api.passkeyRegisterFinish({
        challenge_id: begin.challenge_id,
        credential: credentialToJson(credential),
        name: name.trim(),
      })
      await refreshPasskeys()
      setMessage(t('settings.passkeyCreated'))
    } catch (err) {
      if (!isWebAuthnCancel(err)) {
        setPasskeyError(friendlyErrorMessage(err, t))
      }
    } finally {
      setPasskeyBusy(false)
    }
  }

  const onRenamePasskey = async (pk: PasskeyPublic) => {
    const name = await promptAsync({
      title: t('settings.passkeyRename'),
      label: t('settings.passkeyNamePrompt'),
      initialValue: pk.name,
      inputTestId: TestIds.settingsPasskeyNameInput,
    })
    if (!name?.trim() || name.trim() === pk.name) return
    setPasskeyBusy(true)
    setPasskeyError(null)
    try {
      await api.renamePasskey(pk.id, { name: name.trim() })
      await refreshPasskeys()
      setMessage(t('settings.saved'))
    } catch (err) {
      setPasskeyError(friendlyErrorMessage(err, t))
    } finally {
      setPasskeyBusy(false)
    }
  }

  const onDeletePasskey = async (pk: PasskeyPublic) => {
    const ok = await confirmAsync({
      title: t('settings.passkeyDelete'),
      message: t('settings.passkeyDeleteConfirm', { name: pk.name }),
      variant: 'danger',
    })
    if (!ok) return
    setPasskeyBusy(true)
    setPasskeyError(null)
    try {
      await api.deletePasskey(pk.id)
      await refreshPasskeys()
      setMessage(t('settings.saved'))
    } catch (err) {
      setPasskeyError(friendlyErrorMessage(err, t))
    } finally {
      setPasskeyBusy(false)
    }
  }

  const passwordNewError = !newPassword.trim()
    ? t('login.passwordRequired')
    : !passwordMeetsPolicy(newPassword, policy)
      ? t('password.subtitle')
      : null
  const passwordConfirmError = !confirmPassword.trim()
    ? t('login.passwordRequired')
    : newPassword !== confirmPassword
      ? t('password.mismatch')
      : null
  const showPasswordNewInvalid =
    (passwordAttempted || passwordBlurred.newPassword) &&
    Boolean(passwordNewError)
  const showPasswordConfirmInvalid =
    (passwordAttempted || passwordBlurred.confirmPassword) &&
    Boolean(passwordConfirmError)

  const onChangePassword = async (e: FormEvent) => {
    e.preventDefault()
    setPasswordAttempted(true)
    setError(null)
    setMessage(null)
    if (passwordNewError || passwordConfirmError) {
      setError(passwordConfirmError ?? passwordNewError)
      return
    }
    setBusy(true)
    try {
      await changePasswordAuth(newPassword, currentPassword || undefined)
      setCurrentPassword('')
      setNewPassword('')
      setConfirmPassword('')
      setPasswordAttempted(false)
      setPasswordBlurred({ newPassword: false, confirmPassword: false })
      setMessage(t('settings.saved'))
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const onMfaSetup = async () => {
    setMfaBusy(true)
    setMfaError(null)
    setMfaRecoveryCodes(null)
    try {
      const setup = await api.mfaTotpSetup()
      setMfaSetupSecret(setup.secret)
      setMfaSetupOtpauth(setup.otpauth_url)
      setMfaConfirmCode('')
    } catch (err) {
      setMfaError(err instanceof Error ? err.message : String(err))
    } finally {
      setMfaBusy(false)
    }
  }

  const onMfaConfirm = async (e: FormEvent) => {
    e.preventDefault()
    setMfaBusy(true)
    setMfaError(null)
    try {
      const res = await api.mfaTotpConfirm({ code: mfaConfirmCode.trim() })
      setMfaRecoveryCodes(res.recovery_codes)
      await refreshStatus()
      setMfaSetupSecret(null)
      setMfaSetupOtpauth(null)
      setMfaConfirmCode('')
      setMfaEnabled(true)
      setMessage(t('settings.mfaEnabledToast'))
    } catch (err) {
      setMfaError(err instanceof Error ? err.message : String(err))
    } finally {
      setMfaBusy(false)
    }
  }

  const onMfaDisable = async () => {
    setMfaBusy(true)
    setMfaError(null)
    try {
      await api.mfaTotpDisable({
        password: mfaDisablePassword,
        code: mfaDisableCode.trim(),
      })
      setMfaEnabled(false)
      setMfaDisablePassword('')
      setMfaDisableCode('')
      setMfaRecoveryCodes(null)
      setMessage(t('settings.mfaDisabledToast'))
    } catch (err) {
      setMfaError(err instanceof Error ? err.message : String(err))
    } finally {
      setMfaBusy(false)
    }
  }

  const onMfaRegenerateRecovery = async () => {
    setMfaBusy(true)
    setMfaError(null)
    try {
      const res = await api.mfaTotpRecoveryRegenerate({
        password: mfaDisablePassword,
        code: mfaDisableCode.trim(),
      })
      setMfaRecoveryCodes(res.recovery_codes)
      setMfaDisablePassword('')
      setMfaDisableCode('')
      setMessage(t('settings.mfaRecoveryRegeneratedToast'))
    } catch (err) {
      setMfaError(err instanceof Error ? err.message : String(err))
    } finally {
      setMfaBusy(false)
    }
  }

  const tokenProjectLabel = (id: string | null) => {
    if (!id) return t('settings.tokensNoProject')
    const p = projects.find((x) => x.id === id)
    return p ? `${p.key} — ${p.name}` : id
  }

  const loadRepoBranches = async (form: RepoFormState = repoForm) => {
    if (!form.remote_url.trim()) return
    if (
      form.provider !== 'github' &&
      form.provider !== 'gitlab' &&
      form.provider !== 'forgejo' &&
      form.provider !== 'gitea' &&
      form.provider !== 'bitbucket'
    ) {
      setRepoBranches([])
      return
    }
    try {
      const res =
        form.id && !form.token
          ? await api.listAutomationRepoBranches(form.id)
          : await api.listAutomationRepoBranchesPreview({
              provider: form.provider,
              remote_url: form.remote_url.trim(),
              ...(form.token ? { token: form.token } : {}),
              project_ids: form.project_ids,
            })
      setRepoBranches(res.branches ?? [])
    } catch {
      /* keep prior list; branch can still be typed */
    }
  }

  const startEditRepo = (repo: AutomationRepo) => {
    const next = {
      id: repo.id,
      name: repo.name,
      provider: repo.provider,
      remote_url: repo.remote_url,
      branch: repo.branch,
      subpath: repo.subpath,
      token: '',
      actions_token: '',
      ci_workflow_file: repo.ci_workflow_file || '',
      ci_workflow_ref: repo.ci_workflow_ref || 'main',
      poll_interval_minutes: repo.poll_interval_minutes ?? 15,
      webhook_secret: repo.webhook_secret || '',
      webhook_url: repo.webhook_url || '',
      project_ids: repo.project_ids?.length
        ? [...repo.project_ids]
        : repo.project_id
          ? [repo.project_id]
          : [],
    }
    setRepoForm(next)
    setRepoInfo(formatRepoStatus(t, repo))
    void loadRepoBranches(next)
  }

  const toggleRepoProject = (projectId: string) => {
    setRepoForm((f) => ({
      ...f,
      project_ids: f.project_ids.includes(projectId)
        ? f.project_ids.filter((id) => id !== projectId)
        : [...f.project_ids, projectId],
    }))
  }

  const onSaveRepo = async (e: FormEvent) => {
    e.preventDefault()
    setRepoBusy(true)
    setError(null)
    setMessage(null)
    try {
      if (repoForm.id) {
        await api.updateAutomationRepo(repoForm.id, {
          name: repoForm.name.trim(),
          provider: repoForm.provider,
          remote_url: repoForm.remote_url.trim(),
          branch: repoForm.branch.trim() || 'main',
          subpath: repoForm.subpath.trim(),
          ...(repoForm.token ? { token: repoForm.token } : {}),
          ...(repoForm.actions_token
            ? { actions_token: repoForm.actions_token }
            : {}),
          ci_workflow_file: repoForm.ci_workflow_file.trim(),
          ci_workflow_ref: repoForm.ci_workflow_ref.trim() || 'main',
          poll_interval_minutes: repoForm.poll_interval_minutes,
          project_ids: repoForm.project_ids,
        })
      } else {
        await api.createAutomationRepo({
          name: repoForm.name.trim(),
          provider: repoForm.provider,
          remote_url: repoForm.remote_url.trim(),
          branch: repoForm.branch.trim() || 'main',
          subpath: repoForm.subpath.trim(),
          ...(repoForm.token ? { token: repoForm.token } : {}),
          ...(repoForm.actions_token
            ? { actions_token: repoForm.actions_token }
            : {}),
          ci_workflow_file: repoForm.ci_workflow_file.trim(),
          ci_workflow_ref: repoForm.ci_workflow_ref.trim() || 'main',
          poll_interval_minutes: repoForm.poll_interval_minutes,
          project_ids: repoForm.project_ids,
        })
      }
      setRepoForm(emptyRepoForm())
      setRepoBranches([])
      setRepoInfo(null)
      setMessage(t('settings.automationSaved'))
      await refreshRepos()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setRepoBusy(false)
    }
  }

  const onDeleteRepo = async (id: string) => {
    const ok = await confirmAsync({
      title: t('settings.automationDelete'),
      message: `${t('settings.automationDelete')}?`,
      confirmLabel: t('common.delete'),
      variant: 'danger',
    })
    if (!ok) return
    setRepoBusy(true)
    setError(null)
    try {
      await api.deleteAutomationRepoById(id)
      if (repoForm.id === id) {
        setRepoForm(emptyRepoForm())
        setRepoInfo(null)
      }
      await refreshRepos()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setRepoBusy(false)
    }
  }

  const onTestRepo = async () => {
    if (!repoForm.remote_url.trim()) return
    setRepoBusy(true)
    setError(null)
    try {
      const res =
        repoForm.id && !repoForm.token
          ? await api.testAutomationRepoById(repoForm.id)
          : await api.testAutomationRepoPreview({
              provider: repoForm.provider,
              remote_url: repoForm.remote_url.trim(),
              branch: repoForm.branch.trim() || 'main',
              subpath: repoForm.subpath.trim(),
              ...(repoForm.token ? { token: repoForm.token } : {}),
              project_ids: repoForm.project_ids,
            })
      setRepoInfo(res.message)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setRepoBusy(false)
    }
  }

  const onReindexRepo = async () => {
    if (!repoForm.id) return
    setRepoBusy(true)
    setError(null)
    try {
      const res = await api.reindexAutomationRepoById(repoForm.id)
      if (res.error_code === 'git_host_rate_limit') {
        setError(formatRateLimitMessage(t, res.rate_limit_reset_at))
        setRepoInfo(res.error)
      } else {
        setRepoInfo(
          res.error
            ? res.error
            : t('settings.automationIndexed', {
                files: res.file_count,
                chunks: res.chunk_count,
              }),
        )
      }
      await refreshRepos()
      const updated = (await api.listAutomationRepos()).find(
        (r) => r.id === repoForm.id,
      )
      if (updated) setRepoInfo(formatRepoStatus(t, updated))
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err)
      if (/rate limit/i.test(msg)) {
        setError(formatRateLimitMessage(t, null))
      } else {
        setError(msg)
      }
    } finally {
      setRepoBusy(false)
    }
  }

  const onRotateWebhook = async () => {
    if (!repoForm.id) return
    setRepoBusy(true)
    setError(null)
    try {
      const updated = await api.updateAutomationRepo(repoForm.id, {
        rotate_webhook_secret: true,
      })
      setRepoForm((f) => ({
        ...f,
        webhook_secret: updated.webhook_secret,
        webhook_url: updated.webhook_url,
      }))
      setMessage(t('settings.automationWebhookRotated'))
      await refreshRepos()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setRepoBusy(false)
    }
  }

  const onCreateCiToken = async (e: FormEvent) => {
    e.preventDefault()
    if (!ciProjectId) return
    setError(null)
    setCiCopyNotice(null)
    try {
      const res = await api.createProjectCiToken(
        ciProjectId,
        ciTokenName.trim() || 'ci-token',
      )
      setCiSecretOnce(res.secret)
      await refreshCiTokens(ciProjectId)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const onCreateOutboundWebhook = async (e: FormEvent) => {
    e.preventDefault()
    if (!whProjectId || whEvents.length === 0) return
    setWhBusy(true)
    setError(null)
    try {
      const res = await api.createOutboundWebhook(whProjectId, {
        name: whName.trim() || 'webhook',
        url: whUrl.trim(),
        events: whEvents,
        format: whFormat,
      })
      setWhSecretOnce(whFormat === 'generic' && res.secret ? res.secret : null)
      setWhSelectedId(res.endpoint.id)
      await refreshOutboundWebhooks(whProjectId)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setWhBusy(false)
    }
  }

  const toggleWhEvent = (ev: string) => {
    setWhEvents((prev) =>
      prev.includes(ev) ? prev.filter((x) => x !== ev) : [...prev, ev],
    )
  }

  const onDeleteOutboundWh = async (id: string) => {
    if (!whProjectId) return
    const ok = await confirmAsync({
      title: t('settings.outboundWhDeleteConfirm'),
      message: t('settings.outboundWhDeleteConfirm'),
      confirmLabel: t('common.delete'),
      variant: 'danger',
    })
    if (!ok) return
    try {
      await api.deleteOutboundWebhook(whProjectId, id)
      if (whSelectedId === id) setWhSelectedId('')
      await refreshOutboundWebhooks(whProjectId)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const copyText = async (text: string, notice: string) => {
    try {
      await writeClipboard(text)
      setCiCopyNotice(notice)
      toast(notice)
    } catch {
      const failed = t('cases.copyFailed')
      setCiCopyNotice(failed)
      toast(failed)
    }
  }

  const projectLabel = (id: string) => {
    const p = projects.find((x) => x.id === id)
    return p ? `${p.key} — ${p.name}` : id.slice(0, 8)
  }

  const fmtTs = (value: string | null | undefined) => {
    if (!value) return t('settings.ciTokenNeverUsed')
    try {
      return new Intl.DateTimeFormat(locale, {
        year: 'numeric',
        month: 'short',
        day: 'numeric',
        hour: '2-digit',
        minute: '2-digit',
      }).format(new Date(value))
    } catch {
      return value
    }
  }

  const ciEnvBlockText = (secret: string) => {
    const selected = projects.find((p) => p.id === ciProjectId)
    return ciTokenEnvBlock(secret, t, {
      baseUrl: typeof window !== 'undefined' ? window.location.origin : '',
      projectId: ciProjectId || undefined,
      caseKeyPrefix: selected?.case_key_prefix || selected?.key || undefined,
    })
  }

  if (forceMfaEnrollment) {
    return (
      <div className="settings-page" {...testIdProps(TestIds.settingsPage)}>
        <header>
          <h1 {...testIdProps(TestIds.pageHeading)}>{t('settings.mfa')}</h1>
          <p className="muted">{t('settings.mfaRequiredSubtitle')}</p>
        </header>
        {message && (
          <p className="ok" role="status">
            {message}
          </p>
        )}
        <section
          className="panel stack-form"
          {...testIdProps(TestIds.settingsMfaSection)}
        >
          <p
            className="error"
            role="status"
            {...testIdProps(TestIds.settingsMfaRequiredBanner)}
          >
            {t('settings.mfaRequiredBanner')}
          </p>
          <p className="muted">{t('settings.mfaHint')}</p>
          <p className="muted" {...testIdProps(TestIds.settingsMfaStatus)}>
            {mfaEnabled ? t('settings.mfaEnabled') : t('settings.mfaDisabled')}
          </p>
          {mfaError ? (
            <p className="error" {...testIdProps(TestIds.settingsMfaError)}>
              {mfaError}
            </p>
          ) : null}
          {mfaRecoveryCodes ? (
            <div {...testIdProps(TestIds.settingsMfaRecoveryCodes)}>
              <p>
                <strong>{t('settings.mfaRecoveryTitle')}</strong>
              </p>
              <ul className="plain-list">
                {mfaRecoveryCodes.map((code) => (
                  <li key={code}>
                    <code>{code}</code>
                  </li>
                ))}
              </ul>
            </div>
          ) : null}
          {!mfaEnabled && !mfaSetupSecret ? (
            <button
              type="button"
              className="btn"
              disabled={mfaBusy}
              onClick={() => void onMfaSetup()}
              {...testIdProps(TestIds.settingsMfaEnableButton)}
            >
              {t('settings.mfaEnable')}
            </button>
          ) : null}
          {mfaSetupSecret ? (
            <form className="stack-form" onSubmit={(e) => void onMfaConfirm(e)}>
              <label className="field">
                <span>{t('settings.mfaSecretLabel')}</span>
                <code {...testIdProps(TestIds.settingsMfaSecret)}>
                  {mfaSetupSecret}
                </code>
              </label>
              <label className="field">
                <span>{t('settings.mfaOtpauthLabel')}</span>
                <code
                  style={{ wordBreak: 'break-all', fontSize: '0.85em' }}
                  {...testIdProps(TestIds.settingsMfaOtpauth)}
                >
                  {mfaSetupOtpauth}
                </code>
              </label>
              <label className="field">
                <span>{t('settings.mfaConfirmCode')}</span>
                <input
                  type="text"
                  inputMode="numeric"
                  autoComplete="one-time-code"
                  value={mfaConfirmCode}
                  onChange={(e) => setMfaConfirmCode(e.target.value)}
                  required
                  spellCheck={false}
                  {...testIdProps(TestIds.settingsMfaConfirmCodeInput)}
                />
              </label>
              <button
                type="submit"
                className="btn"
                disabled={mfaBusy || !mfaConfirmCode.trim()}
                {...testIdProps(TestIds.settingsMfaConfirmButton)}
              >
                {t('settings.mfaConfirm')}
              </button>
            </form>
          ) : null}
        </section>
      </div>
    )
  }

  return (
    <div className="settings-page" {...testIdProps(TestIds.settingsPage)}>
      <header>
        <h1 {...testIdProps(TestIds.pageHeading)}>{t('settings.title')}</h1>
        <p className="muted">{t('settings.subtitle')}</p>
      </header>

      {message && (
        <p className="notice" {...testIdProps(TestIds.settingsMessage)}>
          {message}
        </p>
      )}
      {error && (
        <p className="error" {...testIdProps(TestIds.settingsError)}>
          {error}
        </p>
      )}

      <form
        className="panel stack-form"
        onSubmit={(e) => void onSaveProfile(e)}
      >
        <h3>{t('settings.profile')}</h3>
        <label className="field">
          <span>{t('login.displayName')}</span>
          <input
            value={displayName}
            onChange={(e) => setDisplayName(e.target.value)}
            required
            {...testIdProps(TestIds.settingsDisplayNameInput)}
          />
        </label>
        <label className="field">
          <span>{t('login.email')}</span>
          <input
            value={user.email}
            disabled
            readOnly
            {...testIdProps(TestIds.settingsEmailInput)}
          />
          <span className="muted" style={{ fontSize: '0.85rem' }}>
            {t('settings.emailReadonly')}
          </span>
        </label>
        <label className="field">
          <span>{t('settings.language')}</span>
          <select
            value={locale}
            onChange={(e) => void setLocale(e.target.value as Locale)}
            aria-label={t('settings.language')}
            {...testIdProps(TestIds.settingsLocaleSelect)}
          >
            {LOCALES.map((meta) => (
              <option key={meta.code} value={meta.code}>
                {meta.nativeName}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          <span>{t('settings.timezone')}</span>
          <input
            value={timezone}
            onChange={(e) =>
              setTimezone(normalizeTimeZone(e.target.value) || e.target.value)
            }
            onBlur={() =>
              setTimezone(
                normalizeTimeZone(timezone) ||
                  timezone.trim() ||
                  browserTimeZone(),
              )
            }
            placeholder="Europe/Kyiv"
            required
            {...testIdProps(TestIds.settingsTimezoneInput)}
          />
          <span className="muted">{t('settings.timezoneHint')}</span>
        </label>

        <h3>{t('settings.notifications')}</h3>
        <p className="muted">{t('settings.notificationsHint')}</p>
        <label className="check-row">
          <input
            type="checkbox"
            checked={notify.notify_email}
            onChange={(e) =>
              setNotify((n) => ({ ...n, notify_email: e.target.checked }))
            }
            {...testIdProps(TestIds.settingsNotifyEmailCheckbox)}
          />
          <span>{t('settings.notifyEmail')}</span>
        </label>
        <label className="check-row">
          <input
            type="checkbox"
            checked={notify.notify_in_app}
            onChange={(e) =>
              setNotify((n) => ({ ...n, notify_in_app: e.target.checked }))
            }
            {...testIdProps(TestIds.settingsNotifyInAppCheckbox)}
          />
          <span>{t('settings.notifyInApp')}</span>
        </label>
        <label className="check-row">
          <input
            type="checkbox"
            checked={notify.notify_run_updates}
            onChange={(e) =>
              setNotify((n) => ({
                ...n,
                notify_run_updates: e.target.checked,
              }))
            }
            {...testIdProps(TestIds.settingsNotifyRunUpdatesCheckbox)}
          />
          <span>{t('settings.notifyRunUpdates')}</span>
        </label>

        <button
          className="btn"
          type="submit"
          disabled={busy}
          {...testIdProps(TestIds.settingsSaveProfileButton)}
        >
          {busy ? t('login.working') : t('common.save')}
        </button>
      </form>

      <form
        className="panel stack-form"
        noValidate
        onSubmit={(e) => void onChangePassword(e)}
      >
        <h3>{t('settings.password')}</h3>
        <label className="field">
          <span>{t('password.current')}</span>
          <input
            type="password"
            value={currentPassword}
            onChange={(e) => setCurrentPassword(e.target.value)}
            autoComplete="current-password"
            {...testIdProps(TestIds.settingsCurrentPasswordInput)}
          />
        </label>
        <label className="field">
          <span>{t('password.new')}</span>
          <input
            type="password"
            value={newPassword}
            onChange={(e) => setNewPassword(e.target.value)}
            onBlur={() =>
              setPasswordBlurred((b) => ({ ...b, newPassword: true }))
            }
            aria-required
            aria-invalid={showPasswordNewInvalid ? true : undefined}
            aria-describedby={
              showPasswordNewInvalid
                ? TestIds.settingsNewPasswordError
                : undefined
            }
            minLength={policy.min_length}
            autoComplete="new-password"
            {...testIdProps(TestIds.settingsNewPasswordInput)}
          />
          {showPasswordNewInvalid ? (
            <p
              className="error"
              role="alert"
              id={TestIds.settingsNewPasswordError}
              {...testIdProps(TestIds.settingsNewPasswordError)}
            >
              {passwordNewError}
            </p>
          ) : null}
          <PasswordRequirements password={newPassword} policy={policy} />
        </label>
        <label className="field">
          <span>{t('password.confirm')}</span>
          <input
            type="password"
            value={confirmPassword}
            onChange={(e) => setConfirmPassword(e.target.value)}
            onBlur={() =>
              setPasswordBlurred((b) => ({ ...b, confirmPassword: true }))
            }
            aria-required
            aria-invalid={showPasswordConfirmInvalid ? true : undefined}
            aria-describedby={
              showPasswordConfirmInvalid
                ? TestIds.settingsConfirmPasswordError
                : undefined
            }
            minLength={policy.min_length}
            autoComplete="new-password"
            {...testIdProps(TestIds.settingsConfirmPasswordInput)}
          />
          {showPasswordConfirmInvalid ? (
            <p
              className="error"
              role="alert"
              id={TestIds.settingsConfirmPasswordError}
              {...testIdProps(TestIds.settingsConfirmPasswordError)}
            >
              {passwordConfirmError}
            </p>
          ) : null}
        </label>
        <button
          className="btn"
          type="submit"
          disabled={busy || !passwordMeetsPolicy(newPassword, policy)}
          {...testIdProps(TestIds.settingsChangePasswordButton)}
        >
          {t('settings.passwordLink')}
        </button>
      </form>

      <section
        className="panel"
        {...testIdProps(TestIds.settingsPasskeysSection)}
      >
        <h3>{t('settings.passkeys')}</h3>
        <p className="muted">{t('settings.passkeysHint')}</p>
        {passkeyError ? (
          <p className="error" {...testIdProps(TestIds.settingsPasskeysError)}>
            {passkeyError}
          </p>
        ) : null}
        {passkeys.length === 0 ? (
          <p className="muted" {...testIdProps(TestIds.settingsPasskeysEmpty)}>
            {t('settings.passkeysEmpty')}
          </p>
        ) : (
          <ul
            className="plain-list"
            {...testIdProps(TestIds.settingsPasskeysList)}
          >
            {passkeys.map((pk, index) => (
              <li
                key={pk.id}
                {...listItemProps(TestIds.settingsPasskeyRow, {
                  // UUID only — passkey names are freeform
                  entityId: pk.id,
                  index,
                })}
              >
                <strong {...testIdProps(TestIds.settingsPasskeyName)}>
                  {pk.name}
                </strong>
                <div className="muted" style={{ fontSize: '0.9em' }}>
                  {pk.last_used_at
                    ? t('settings.passkeyLastUsed', {
                        when: new Date(pk.last_used_at).toLocaleString(locale),
                      })
                    : t('settings.passkeyNeverUsed')}
                </div>
                <button
                  type="button"
                  className="linkish"
                  disabled={passkeyBusy}
                  onClick={() => void onRenamePasskey(pk)}
                  {...testIdProps(TestIds.settingsPasskeyRenameButton)}
                >
                  {t('settings.passkeyRename')}
                </button>
                {' · '}
                <button
                  type="button"
                  className="linkish"
                  disabled={passkeyBusy}
                  onClick={() => void onDeletePasskey(pk)}
                  {...testIdProps(TestIds.settingsPasskeyDeleteButton)}
                >
                  {t('settings.passkeyDelete')}
                </button>
              </li>
            ))}
          </ul>
        )}
        <button
          type="button"
          className="btn"
          style={{ marginTop: '0.75rem' }}
          disabled={passkeyBusy || !isWebAuthnSupported()}
          onClick={() => void onRegisterPasskey()}
          {...testIdProps(TestIds.settingsPasskeyRegisterButton)}
        >
          {passkeyBusy ? t('login.working') : t('settings.passkeyRegister')}
        </button>
      </section>

      <section
        className="panel stack-form"
        {...testIdProps(TestIds.settingsMfaSection)}
      >
        <h3>{t('settings.mfa')}</h3>
        <p className="muted">{t('settings.mfaHint')}</p>
        <p className="muted" {...testIdProps(TestIds.settingsMfaStatus)}>
          {mfaEnabled ? t('settings.mfaEnabled') : t('settings.mfaDisabled')}
        </p>
        {mfaError ? (
          <p className="error" {...testIdProps(TestIds.settingsMfaError)}>
            {mfaError}
          </p>
        ) : null}
        {mfaRecoveryCodes ? (
          <div {...testIdProps(TestIds.settingsMfaRecoveryCodes)}>
            <p>
              <strong>{t('settings.mfaRecoveryTitle')}</strong>
            </p>
            <ul className="plain-list">
              {mfaRecoveryCodes.map((code) => (
                <li key={code}>
                  <code>{code}</code>
                </li>
              ))}
            </ul>
          </div>
        ) : null}
        {!mfaEnabled && !mfaSetupSecret ? (
          <button
            type="button"
            className="btn"
            disabled={mfaBusy}
            onClick={() => void onMfaSetup()}
            {...testIdProps(TestIds.settingsMfaEnableButton)}
          >
            {t('settings.mfaEnable')}
          </button>
        ) : null}
        {mfaSetupSecret ? (
          <form className="stack-form" onSubmit={(e) => void onMfaConfirm(e)}>
            <label className="field">
              <span>{t('settings.mfaSecretLabel')}</span>
              <code {...testIdProps(TestIds.settingsMfaSecret)}>
                {mfaSetupSecret}
              </code>
            </label>
            <label className="field">
              <span>{t('settings.mfaOtpauthLabel')}</span>
              <code
                style={{ wordBreak: 'break-all', fontSize: '0.85em' }}
                {...testIdProps(TestIds.settingsMfaOtpauth)}
              >
                {mfaSetupOtpauth}
              </code>
            </label>
            <label className="field">
              <span>{t('settings.mfaConfirmCode')}</span>
              <input
                type="text"
                inputMode="numeric"
                autoComplete="one-time-code"
                value={mfaConfirmCode}
                onChange={(e) => setMfaConfirmCode(e.target.value)}
                required
                spellCheck={false}
                {...testIdProps(TestIds.settingsMfaConfirmCodeInput)}
              />
            </label>
            <button
              type="submit"
              className="btn"
              disabled={mfaBusy || !mfaConfirmCode.trim()}
              {...testIdProps(TestIds.settingsMfaConfirmButton)}
            >
              {t('settings.mfaConfirm')}
            </button>
          </form>
        ) : null}
        {mfaEnabled ? (
          <div className="stack-form">
            <label className="field">
              <span>{t('settings.mfaDisablePassword')}</span>
              <input
                type="password"
                value={mfaDisablePassword}
                onChange={(e) => setMfaDisablePassword(e.target.value)}
                required
                autoComplete="current-password"
                {...testIdProps(TestIds.settingsMfaDisablePasswordInput)}
              />
            </label>
            <label className="field">
              <span>{t('settings.mfaDisableCode')}</span>
              <input
                type="text"
                value={mfaDisableCode}
                onChange={(e) => setMfaDisableCode(e.target.value)}
                required
                autoComplete="one-time-code"
                spellCheck={false}
                {...testIdProps(TestIds.settingsMfaDisableCodeInput)}
              />
            </label>
            <div className="row gap">
              <button
                type="button"
                className="btn secondary"
                disabled={
                  mfaBusy || !mfaDisablePassword || !mfaDisableCode.trim()
                }
                onClick={() => void onMfaRegenerateRecovery()}
                {...testIdProps(TestIds.settingsMfaRegenerateRecoveryButton)}
              >
                {t('settings.mfaRegenerateRecovery')}
              </button>
              <button
                type="button"
                className="btn secondary"
                disabled={
                  mfaBusy || !mfaDisablePassword || !mfaDisableCode.trim()
                }
                onClick={() => void onMfaDisable()}
                {...testIdProps(TestIds.settingsMfaDisableButton)}
              >
                {t('settings.mfaDisable')}
              </button>
            </div>
          </div>
        ) : null}
      </section>

      <section className="panel">
        <h3>{t('settings.tokens')}</h3>
        <p className="muted">{t('settings.tokensHint')}</p>
        {!canTokens ? (
          <p className="muted">{t('settings.tokensForbidden')}</p>
        ) : (
          <>
            {secretOnce && (
              <p
                className="token-secret"
                {...testIdProps(TestIds.settingsTokenSecret)}
              >
                {t('settings.tokenCreated')} <code>{secretOnce}</code>
              </p>
            )}
            {tokens.length === 0 ? (
              <p className="muted">{t('settings.noTokens')}</p>
            ) : (
              <ul
                className="plain-list"
                {...testIdProps(TestIds.settingsTokenList)}
              >
                {tokens.map((tok, index) => (
                  <li
                    key={tok.id}
                    {...listItemProps(TestIds.settingsTokenRow, {
                      // UUID only — token names are freeform and must not land in data-*
                      entityId: tok.id,
                      index,
                    })}
                  >
                    <strong>{tok.name}</strong> · {tok.token_prefix}…
                    <div className="muted" style={{ fontSize: '0.9em' }}>
                      {tokenProjectLabel(tok.project_id)}
                      {tok.permissions?.length
                        ? ` · ${tok.permissions.join(', ')}`
                        : ''}
                    </div>
                    {tok.revoked_at ? null : (
                      <button
                        type="button"
                        className="linkish"
                        onClick={() =>
                          void api.revokeToken(tok.id).then(() => {
                            setSecretOnce(null)
                            void refreshTokens()
                          })
                        }
                        {...listChildProps(TestIds.settingsTokenRow, 'revoke')}
                      >
                        {t('settings.revokeToken')}
                      </button>
                    )}
                  </li>
                ))}
              </ul>
            )}
            <CreateTokenForm
              projects={projectsForCi}
              preferredProjectId={activeProjectId}
              defaultName="ci-mcp"
              style={{ marginTop: '1rem' }}
              copy={{
                name: t('settings.tokenName'),
                project: t('settings.tokensProject'),
                permissions: t('settings.tokensPermissions'),
                permissionsHelp: t('settings.tokensPermissionsHelp'),
                submit: t('settings.createToken'),
                projectRequired: t('settings.tokensProjectRequired'),
                permissionsRequired: t('settings.tokensPermissionsRequired'),
                needProject: t('admin.automationRepoNeedProject'),
              }}
              testIds={{
                nameInput: TestIds.settingsTokenNameInput,
                projectSelect: TestIds.settingsTokenProjectSelect,
                permissions: TestIds.settingsTokenPermissions,
                permissionCheckbox: TestIds.settingsTokenPermissionCheckbox,
                submit: TestIds.settingsCreateTokenButton,
              }}
              onCreated={(secret) => {
                setError(null)
                setSecretOnce(secret)
                void refreshTokens()
              }}
              onError={(msg) => setError(msg)}
            />
          </>
        )}
      </section>

      {canAutomation ? (
        <section
          className="panel"
          {...testIdProps(TestIds.settingsAutomationPanel)}
        >
          <h3>{t('settings.automationRepos')}</h3>
          <p className="muted">
            {t('settings.automationReposHelp')}{' '}
            <a
              href={CI_GUIDE_URL}
              target="_blank"
              rel="noreferrer"
              {...testIdProps(TestIds.settingsAutomationGuideLink)}
            >
              {t('settings.automationReposGuide')}
            </a>
          </p>

          {repos.length === 0 ? (
            <p className="muted">{t('settings.automationEmpty')}</p>
          ) : (
            <ul className="plain-list">
              {repos.map((repo, index) => (
                <li
                  key={repo.id}
                  {...listItemProps(TestIds.settingsAutomationRepoRow, {
                    entityId: repo.id,
                    index,
                  })}
                >
                  <strong>{repo.name || repo.remote_url}</strong>
                  <span className="muted">
                    {' '}
                    · {repo.provider} · {repo.branch}
                    {repo.has_token ? ' · ••••' : ''}
                    {repo.project_ids?.length
                      ? ` · ${repo.project_ids.map(projectLabel).join(', ')}`
                      : ''}
                  </span>
                  <button
                    type="button"
                    className="linkish"
                    onClick={() => startEditRepo(repo)}
                    {...listChildProps(
                      TestIds.settingsAutomationRepoRow,
                      'edit',
                    )}
                  >
                    {t('settings.automationEdit')}
                  </button>
                  <button
                    type="button"
                    className="linkish"
                    disabled={repoBusy}
                    onClick={() => void onDeleteRepo(repo.id)}
                    {...listChildProps(
                      TestIds.settingsAutomationRepoRow,
                      'delete',
                    )}
                  >
                    {t('settings.automationDelete')}
                  </button>
                </li>
              ))}
            </ul>
          )}

          {repoInfo && (
            <p
              className="notice"
              {...testIdProps(TestIds.settingsAutomationStatus)}
            >
              {repoInfo}
            </p>
          )}

          <form
            className="stack-form"
            style={{ marginTop: '1rem' }}
            onSubmit={(e) => void onSaveRepo(e)}
          >
            <h4>
              {repoForm.id
                ? t('settings.automationEdit')
                : t('settings.automationAdd')}
            </h4>
            <label className="field">
              <span>{t('settings.automationName')}</span>
              <input
                value={repoForm.name}
                onChange={(e) =>
                  setRepoForm((f) => ({ ...f, name: e.target.value }))
                }
                required
                {...testIdProps(TestIds.settingsAutomationNameInput)}
              />
            </label>
            <label className="field">
              <span>{t('admin.automationProvider')}</span>
              <select
                value={repoForm.provider}
                onChange={(e) => {
                  setRepoForm((f) => ({ ...f, provider: e.target.value }))
                  setRepoBranches([])
                }}
                {...testIdProps(TestIds.settingsAutomationProviderSelect)}
              >
                <option value="github">GitHub</option>
                <option value="gitlab">GitLab</option>
                <option value="bitbucket">Bitbucket</option>
                <option value="forgejo">Forgejo</option>
                <option value="gitea">Gitea</option>
                <option value="generic">{t('admin.genericHttpsGit')}</option>
              </select>
            </label>
            <label className="field">
              <span>{t('admin.automationUrl')}</span>
              <input
                value={repoForm.remote_url}
                onChange={(e) =>
                  setRepoForm((f) => ({ ...f, remote_url: e.target.value }))
                }
                placeholder="https://github.com/org/repo.git"
                required
                {...testIdProps(TestIds.settingsAutomationUrlInput)}
              />
            </label>
            <label className="field">
              <span>{t('admin.automationBranch')}</span>
              {repoForm.provider === 'github' ||
              repoForm.provider === 'gitlab' ||
              repoForm.provider === 'forgejo' ||
              repoForm.provider === 'gitea' ||
              repoForm.provider === 'bitbucket' ? (
                <div className="form-row" style={{ gap: '0.5rem' }}>
                  <select
                    value={
                      repoBranches.some((b) => b.name === repoForm.branch)
                        ? repoForm.branch
                        : ''
                    }
                    onChange={(e) =>
                      setRepoForm((f) => ({ ...f, branch: e.target.value }))
                    }
                    {...testIdProps(TestIds.settingsAutomationBranchSelect)}
                  >
                    <option value="">
                      {t('settings.automationBranchCustom')}
                    </option>
                    {repoBranches.map((b) => (
                      <option key={b.name} value={b.name}>
                        {b.name}
                        {b.is_new
                          ? ` (${t('settings.automationBranchNew')})`
                          : ''}
                      </option>
                    ))}
                  </select>
                  <input
                    value={repoForm.branch}
                    onChange={(e) =>
                      setRepoForm((f) => ({ ...f, branch: e.target.value }))
                    }
                    required
                    {...testIdProps(TestIds.settingsAutomationBranchInput)}
                  />
                  <button
                    type="button"
                    className="btn secondary"
                    disabled={repoBusy || !repoForm.remote_url.trim()}
                    onClick={() => void loadRepoBranches()}
                    {...testIdProps(
                      TestIds.settingsAutomationRefreshBranchesButton,
                    )}
                  >
                    {t('settings.automationRefreshBranches')}
                  </button>
                </div>
              ) : (
                <input
                  value={repoForm.branch}
                  onChange={(e) =>
                    setRepoForm((f) => ({ ...f, branch: e.target.value }))
                  }
                  required
                  {...testIdProps(TestIds.settingsAutomationBranchInput)}
                />
              )}
            </label>
            <label className="field">
              <span>{t('admin.automationSubpath')}</span>
              <input
                value={repoForm.subpath}
                onChange={(e) =>
                  setRepoForm((f) => ({ ...f, subpath: e.target.value }))
                }
                placeholder="e2e"
                {...testIdProps(TestIds.settingsAutomationSubpathInput)}
              />
            </label>
            <label className="field">
              <span>{t('admin.automationToken')}</span>
              <input
                type="password"
                value={repoForm.token}
                onChange={(e) =>
                  setRepoForm((f) => ({ ...f, token: e.target.value }))
                }
                autoComplete="off"
                placeholder={t('admin.automationTokenHint')}
                {...testIdProps(TestIds.settingsAutomationTokenInput)}
              />
            </label>
            <label className="field">
              <span>{t('admin.automationActionsToken')}</span>
              <input
                type="password"
                value={repoForm.actions_token}
                onChange={(e) =>
                  setRepoForm((f) => ({ ...f, actions_token: e.target.value }))
                }
                autoComplete="off"
                placeholder={t('admin.automationActionsTokenHint')}
                {...testIdProps(TestIds.settingsAutomationActionsTokenInput)}
              />
            </label>
            <label className="field">
              <span>{t('admin.automationWorkflowFile')}</span>
              <input
                value={repoForm.ci_workflow_file}
                onChange={(e) =>
                  setRepoForm((f) => ({
                    ...f,
                    ci_workflow_file: e.target.value,
                  }))
                }
                placeholder=".github/workflows/vulyk.yml"
                {...testIdProps(TestIds.settingsAutomationWorkflowFileInput)}
              />
            </label>
            <label className="field">
              <span>{t('admin.automationWorkflowRef')}</span>
              <input
                value={repoForm.ci_workflow_ref}
                onChange={(e) =>
                  setRepoForm((f) => ({
                    ...f,
                    ci_workflow_ref: e.target.value,
                  }))
                }
                placeholder="main"
                {...testIdProps(TestIds.settingsAutomationWorkflowRefInput)}
              />
            </label>
            <label className="field">
              <span>{t('settings.automationPollInterval')}</span>
              <input
                type="number"
                min={0}
                value={repoForm.poll_interval_minutes}
                onChange={(e) =>
                  setRepoForm((f) => ({
                    ...f,
                    poll_interval_minutes: Math.max(
                      0,
                      Number.parseInt(e.target.value || '0', 10) || 0,
                    ),
                  }))
                }
                {...testIdProps(TestIds.settingsAutomationPollIntervalInput)}
              />
              <span className="muted">
                {t('settings.automationPollIntervalHelp')}
              </span>
            </label>
            {repoForm.id ? (
              <div className="field">
                <span>{t('settings.automationWebhook')}</span>
                <p className="muted">{t('settings.automationWebhookHelp')}</p>
                <label className="field">
                  <span>{t('settings.automationWebhookUrl')}</span>
                  <input
                    readOnly
                    value={repoForm.webhook_url}
                    {...testIdProps(TestIds.settingsAutomationWebhookUrl)}
                  />
                </label>
                <label className="field">
                  <span>{t('settings.automationWebhookSecret')}</span>
                  <input
                    readOnly
                    value={repoForm.webhook_secret}
                    {...testIdProps(TestIds.settingsAutomationWebhookSecret)}
                  />
                </label>
                <button
                  type="button"
                  className="btn secondary"
                  disabled={repoBusy}
                  onClick={() => void onRotateWebhook()}
                  {...testIdProps(
                    TestIds.settingsAutomationRotateWebhookButton,
                  )}
                >
                  {t('settings.automationRotateWebhook')}
                </button>
              </div>
            ) : null}
            <fieldset className="field">
              <legend>{t('settings.automationProjects')}</legend>
              {projectsForAutomation.length === 0 ? (
                <p className="muted">{t('admin.automationRepoNeedProject')}</p>
              ) : (
                projectsForAutomation.map((p, index) => (
                  <div key={p.id} className="check-row">
                    <label className="check-row">
                      <input
                        type="checkbox"
                        checked={repoForm.project_ids.includes(p.id)}
                        onChange={() => toggleRepoProject(p.id)}
                        {...listItemProps(
                          TestIds.settingsAutomationProjectCheckbox,
                          {
                            entityId: p.id,
                            entityKey: p.key,
                            index,
                          },
                        )}
                      />
                      <span>
                        {p.key} — {p.name}
                      </span>
                    </label>
                    {repoForm.id && repoForm.project_ids.includes(p.id) ? (
                      <button
                        type="button"
                        className="btn secondary"
                        disabled={repoBusy}
                        onClick={() => {
                          void (async () => {
                            setRepoBusy(true)
                            setError(null)
                            try {
                              await api.setProjectDefaultAutomationRepo(
                                p.id,
                                repoForm.id!,
                              )
                              setRepoInfo(
                                t('settings.automationDefaultSet', {
                                  project: p.key,
                                }),
                              )
                            } catch (err) {
                              setError(
                                err instanceof Error
                                  ? err.message
                                  : String(err),
                              )
                            } finally {
                              setRepoBusy(false)
                            }
                          })()
                        }}
                        {...listItemProps(
                          TestIds.settingsAutomationDefaultButton,
                          {
                            entityId: p.id,
                            entityKey: p.key,
                            index,
                          },
                        )}
                      >
                        {t('settings.automationMakeDefault')}
                      </button>
                    ) : null}
                  </div>
                ))
              )}
            </fieldset>
            <div className="form-row">
              <button
                className="btn"
                type="submit"
                disabled={repoBusy}
                {...testIdProps(TestIds.settingsAutomationSaveButton)}
              >
                {repoForm.id
                  ? t('admin.automationSave')
                  : t('settings.automationAdd')}
              </button>
              <button
                type="button"
                className="btn secondary"
                disabled={repoBusy || !repoForm.remote_url.trim()}
                onClick={() => void onTestRepo()}
                {...testIdProps(TestIds.settingsAutomationTestButton)}
              >
                {t('admin.automationTest')}
              </button>
              {repoForm.id ? (
                <>
                  <button
                    type="button"
                    className="btn secondary"
                    disabled={repoBusy}
                    onClick={() => void onReindexRepo()}
                    {...testIdProps(TestIds.settingsAutomationReindexButton)}
                  >
                    {t('admin.automationReindex')}
                  </button>
                  <button
                    type="button"
                    className="btn secondary"
                    disabled={repoBusy}
                    onClick={() => {
                      setRepoForm(emptyRepoForm())
                      setRepoBranches([])
                      setRepoInfo(null)
                    }}
                    {...testIdProps(TestIds.settingsAutomationCancelButton)}
                  >
                    {t('common.cancel')}
                  </button>
                </>
              ) : null}
            </div>
          </form>
        </section>
      ) : null}

      {canCiTokens ? (
        <section
          id="ci-tokens"
          className="panel"
          {...testIdProps(TestIds.settingsCiPanel)}
        >
          <h3>{t('settings.ciTokens')}</h3>
          <p className="muted">
            {t('settings.ciTokensHelp')}{' '}
            <a
              href={CI_GUIDE_URL}
              target="_blank"
              rel="noreferrer"
              {...testIdProps(TestIds.settingsCiGuideLink)}
            >
              {t('settings.automationReposGuide')}
            </a>
          </p>
          <label className="field">
            <span>{t('settings.ciTokensProject')}</span>
            <select
              value={ciProjectId}
              onChange={(e) => {
                setCiProjectId(e.target.value)
                setCiSecretOnce(null)
                setCiCopyNotice(null)
              }}
              aria-label={t('settings.ciTokensProject')}
              {...testIdProps(TestIds.settingsCiProjectSelect)}
            >
              {projectsForCi.length === 0 && (
                <option value="">{t('admin.automationRepoNeedProject')}</option>
              )}
              {projectsForCi.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.key} — {p.name}
                </option>
              ))}
            </select>
          </label>
          {ciProjectId ? (
            <form
              className="stack-form"
              style={{ marginTop: '1rem' }}
              onSubmit={(e) => void onSaveCiUnmatchedPolicy(e)}
            >
              <h4 style={{ margin: '0 0 0.25rem' }}>
                {t('settings.ciUnmatchedPolicy')}
              </h4>
              <p className="muted" style={{ marginTop: 0 }}>
                {t('settings.ciUnmatchedPolicyHelp')}
              </p>
              <label className="field">
                <span>{t('settings.ciUnmatchedPolicy')}</span>
                <select
                  value={ciUnmatchedPolicy}
                  disabled={!canEditCiPolicy || ciPolicyBusy}
                  onChange={(e) =>
                    setCiUnmatchedPolicy(e.target.value as CiUnmatchedPolicy)
                  }
                  aria-label={t('settings.ciUnmatchedPolicy')}
                  {...testIdProps(TestIds.settingsCiUnmatchedPolicySelect)}
                >
                  <option value="off">
                    {t('settings.ciUnmatchedPolicy.off')}
                  </option>
                  <option value="create_passed">
                    {t('settings.ciUnmatchedPolicy.create_passed')}
                  </option>
                  <option value="create_all">
                    {t('settings.ciUnmatchedPolicy.create_all')}
                  </option>
                  <option value="fail_unmatched">
                    {t('settings.ciUnmatchedPolicy.fail_unmatched')}
                  </option>
                </select>
              </label>
              {canEditCiPolicy ? (
                <button
                  className="btn secondary"
                  type="submit"
                  disabled={ciPolicyBusy}
                  {...testIdProps(TestIds.settingsCiUnmatchedPolicySaveButton)}
                >
                  {t('settings.ciUnmatchedPolicySave')}
                </button>
              ) : null}
            </form>
          ) : null}
          {ciSecretOnce && (
            <div
              className="token-secret"
              role="status"
              aria-live="polite"
              aria-label={t('a11y.ciTokenSecret')}
              {...testIdProps(TestIds.settingsCiTokenSecret)}
            >
              <p style={{ margin: 0 }}>{t('settings.tokenCreated')}</p>
              <code>{ciSecretOnce}</code>
              <div className="token-secret-actions">
                <button
                  type="button"
                  className="btn secondary tiny"
                  onClick={() =>
                    void copyText(ciSecretOnce, t('settings.ciTokenCopied'))
                  }
                  aria-label={t('a11y.ciTokenCopy')}
                  {...testIdProps(TestIds.settingsCiTokenCopyButton)}
                >
                  {t('settings.ciTokenCopy')}
                </button>
                <button
                  type="button"
                  className="btn secondary tiny"
                  onClick={() =>
                    void copyText(
                      ciEnvBlockText(ciSecretOnce),
                      t('settings.ciTokenEnvCopied'),
                    )
                  }
                  aria-label={t('a11y.ciTokenCopyEnv')}
                  {...testIdProps(TestIds.settingsCiTokenCopyEnvButton)}
                >
                  {t('settings.ciTokenCopyEnv')}
                </button>
              </div>
              <div
                className="token-env-block"
                tabIndex={0}
                role="textbox"
                aria-readonly="true"
                aria-label={t('a11y.ciTokenEnvBlock')}
                {...testIdProps(TestIds.settingsCiTokenEnvBlock)}
              >
                {ciEnvBlockText(ciSecretOnce)}
              </div>
              {ciCopyNotice ? (
                <p
                  className="muted"
                  style={{ marginBottom: 0 }}
                  role="status"
                  aria-live="polite"
                  {...testIdProps(TestIds.settingsCiTokenCopyNotice)}
                >
                  {ciCopyNotice}
                </p>
              ) : null}
            </div>
          )}
          {!ciProjectId ? null : ciTokens.length === 0 ? (
            <p className="muted">{t('settings.ciTokenEmpty')}</p>
          ) : (
            <ul className="plain-list">
              {ciTokens.map((tok, index) => (
                <li
                  key={tok.id}
                  {...listItemProps(TestIds.settingsCiTokenRow, {
                    entityId: tok.id,
                    index,
                  })}
                >
                  <div>
                    <strong>{tok.name}</strong> · {tok.token_prefix}…
                    <div className="ci-token-meta">
                      <span {...testIdProps(TestIds.settingsCiTokenCreated)}>
                        {t('settings.ciTokenCreated', {
                          time: fmtTs(tok.created_at),
                        })}
                      </span>
                      {' · '}
                      <span {...testIdProps(TestIds.settingsCiTokenLastUsed)}>
                        {t('settings.ciTokenLastUsed', {
                          time: fmtTs(tok.last_used_at),
                        })}
                      </span>
                    </div>
                  </div>
                  {tok.revoked_at ? (
                    <span className="badge muted">
                      {t('admin.tokensRevoked')}
                    </span>
                  ) : (
                    <button
                      type="button"
                      className="linkish"
                      onClick={() =>
                        void api
                          .revokeProjectCiToken(ciProjectId, tok.id)
                          .then(() => {
                            setCiSecretOnce(null)
                            setCiCopyNotice(null)
                            void refreshCiTokens(ciProjectId)
                          })
                      }
                      {...listChildProps(TestIds.settingsCiTokenRow, 'revoke')}
                    >
                      {t('settings.ciTokenRevoke')}
                    </button>
                  )}
                </li>
              ))}
            </ul>
          )}
          <form
            className="stack-form"
            style={{ marginTop: '1rem' }}
            onSubmit={(e) => void onCreateCiToken(e)}
          >
            <label className="field">
              <span>{t('settings.tokenName')}</span>
              <input
                value={ciTokenName}
                onChange={(e) => setCiTokenName(e.target.value)}
                required
                disabled={!ciProjectId}
                {...testIdProps(TestIds.settingsCiTokenNameInput)}
              />
            </label>
            <button
              className="btn"
              type="submit"
              disabled={!ciProjectId}
              {...testIdProps(TestIds.settingsCiTokenCreateButton)}
            >
              {t('settings.ciTokenCreate')}
            </button>
          </form>
        </section>
      ) : null}

      {canOutboundWebhooks ? (
        <section
          id="outbound-webhooks"
          className="panel"
          {...testIdProps(TestIds.settingsOutboundWebhooksPanel)}
        >
          <h3>{t('settings.outboundWebhooks')}</h3>
          <p className="muted">{t('settings.outboundWebhooksHelp')}</p>
          <label className="field">
            <span>{t('settings.ciTokensProject')}</span>
            <select
              value={whProjectId}
              onChange={(e) => {
                setWhProjectId(e.target.value)
                setWhSecretOnce(null)
                setWhSelectedId('')
              }}
              {...testIdProps(TestIds.settingsOutboundWhProjectSelect)}
            >
              {projects
                .filter((p) =>
                  can(
                    {
                      role: projectRoles[p.id] ?? null,
                      isSystemAdmin: Boolean(user?.is_system_admin),
                    },
                    'manage_ci_config',
                  ),
                )
                .map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.key} — {p.name}
                  </option>
                ))}
            </select>
          </label>
          {whSecretOnce ? (
            <div
              className="token-secret"
              {...testIdProps(TestIds.settingsOutboundWhSecret)}
            >
              <p className="muted">{t('settings.outboundWhSecretOnce')}</p>
              <code>{whSecretOnce}</code>
            </div>
          ) : null}
          <form
            className="stack-form"
            style={{ marginTop: '1rem' }}
            onSubmit={(e) => void onCreateOutboundWebhook(e)}
          >
            <label className="field">
              <span>{t('settings.tokenName')}</span>
              <input
                value={whName}
                onChange={(e) => setWhName(e.target.value)}
                required
                disabled={!whProjectId || whBusy}
                {...testIdProps(TestIds.settingsOutboundWhNameInput)}
              />
            </label>
            <label className="field">
              <span>{t('settings.outboundWhUrl')}</span>
              <input
                value={whUrl}
                onChange={(e) => setWhUrl(e.target.value)}
                required
                type="url"
                disabled={!whProjectId || whBusy}
                {...testIdProps(TestIds.settingsOutboundWhUrlInput)}
              />
            </label>
            <label className="field">
              <span>{t('settings.outboundWhFormat')}</span>
              <select
                value={whFormat}
                onChange={(e) => setWhFormat(e.target.value)}
                disabled={!whProjectId || whBusy}
                {...testIdProps(TestIds.settingsOutboundWhFormatSelect)}
              >
                <option value="generic">
                  {t('settings.outboundWhFormatGeneric')}
                </option>
                <option value="slack">
                  {t('settings.outboundWhFormatSlack')}
                </option>
                <option value="teams">
                  {t('settings.outboundWhFormatTeams')}
                </option>
              </select>
            </label>
            {whFormat !== 'generic' ? (
              <p className="muted">{t('settings.outboundWhFormatChatHint')}</p>
            ) : null}
            <fieldset
              className="field"
              {...testIdProps(TestIds.settingsOutboundWhEvents)}
            >
              <legend>{t('settings.outboundWhEvents')}</legend>
              {OUTBOUND_WEBHOOK_EVENTS.filter((e) => e !== 'webhook.test').map(
                (ev) => (
                  <label key={ev} className="checkbox-inline">
                    <input
                      type="checkbox"
                      checked={whEvents.includes(ev)}
                      onChange={() => toggleWhEvent(ev)}
                      disabled={!whProjectId || whBusy}
                      {...listChildProps(
                        TestIds.settingsOutboundWhEventCheckbox,
                        ev.replaceAll('.', '-'),
                      )}
                    />
                    {ev}
                  </label>
                ),
              )}
            </fieldset>
            <button
              className="btn"
              type="submit"
              disabled={!whProjectId || whBusy || whEvents.length === 0}
              {...testIdProps(TestIds.settingsOutboundWhCreateButton)}
            >
              {t('settings.outboundWhCreate')}
            </button>
          </form>
          {whEndpoints.length > 0 ? (
            <ul
              className="plain-list"
              style={{ marginTop: '1rem' }}
              {...testIdProps(TestIds.settingsOutboundWhList)}
            >
              {whEndpoints.map((ep, index) => (
                <li
                  key={ep.id}
                  {...listItemProps(TestIds.settingsOutboundWhRow, {
                    entityId: ep.id,
                    index,
                  })}
                >
                  <button
                    type="button"
                    className="linkish"
                    onClick={() => setWhSelectedId(ep.id)}
                    {...listChildProps(TestIds.settingsOutboundWhRow, 'select')}
                  >
                    <strong>{ep.name}</strong> · {ep.format || 'generic'} ·{' '}
                    {ep.url}
                  </button>
                  <button
                    type="button"
                    className="btn secondary tiny"
                    disabled={whBusy}
                    onClick={() =>
                      void api
                        .testOutboundWebhook(whProjectId, ep.id)
                        .then(() => {
                          setWhSelectedId(ep.id)
                          return refreshWhDeliveries(whProjectId, ep.id)
                        })
                    }
                    {...listChildProps(TestIds.settingsOutboundWhRow, 'test')}
                  >
                    {t('settings.outboundWhTest')}
                  </button>
                  <button
                    type="button"
                    className="linkish danger"
                    onClick={() => void onDeleteOutboundWh(ep.id)}
                    {...listChildProps(TestIds.settingsOutboundWhRow, 'delete')}
                  >
                    {t('common.delete')}
                  </button>
                </li>
              ))}
            </ul>
          ) : (
            <p className="muted">{t('settings.outboundWhEmpty')}</p>
          )}
          {whSelectedId ? (
            <div
              style={{ marginTop: '1rem' }}
              {...testIdProps(TestIds.settingsOutboundWhDeliveries)}
            >
              <h4>{t('settings.outboundWhDeliveries')}</h4>
              {whDeliveries.length === 0 ? (
                <p className="muted">
                  {t('settings.outboundWhDeliveriesEmpty')}
                </p>
              ) : (
                <ul className="plain-list">
                  {whDeliveries.map((d) => (
                    <li key={d.id}>
                      {d.event_type} · {d.status}
                      {d.http_status != null ? ` · HTTP ${d.http_status}` : ''}
                      <button
                        type="button"
                        className="btn secondary tiny"
                        onClick={() =>
                          void api
                            .redeliverOutboundWebhook(whProjectId, d.id)
                            .then(() =>
                              refreshWhDeliveries(whProjectId, whSelectedId),
                            )
                        }
                        {...testIdProps(
                          TestIds.settingsOutboundWhRedeliverButton,
                        )}
                      >
                        {t('settings.outboundWhRedeliver')}
                      </button>
                    </li>
                  ))}
                </ul>
              )}
            </div>
          ) : null}
        </section>
      ) : null}
      {confirmDialog}
      {promptDialog}
    </div>
  )
}
