import { useEffect, useState, type FormEvent } from 'react'
import { useNavigate, useSearchParams } from 'react-router-dom'
import { ssoStartUrl } from '../api'
import { useAuth } from '../auth'
import { LanguageMenu } from '../components/LanguageMenu'
import { PasswordRequirements } from '../components/PasswordRequirements'
import { VulykLogo } from '../components/VulykLogo'
import { friendlyErrorMessage } from '../friendlyError'
import { useI18n } from '../i18n'
import {
  DEFAULT_PASSWORD_POLICY,
  passwordFieldMinLength,
  passwordMeetsPolicy,
} from '../passwordPolicy'
import {
  RETURN_TO_KEY,
  consumeReturnToPath,
  consumeSessionExpiredNotice,
  peekReturnToPath,
} from '../sessionExpiry'
import { TestIds, listItemProps, testIdProps } from '../testing'

/** Remember last successful login email across sessions (not a secret). */
const LAST_LOGIN_EMAIL_KEY = 'vulyk.lastLoginEmail'

function readLastLoginEmail(): string {
  try {
    return localStorage.getItem(LAST_LOGIN_EMAIL_KEY) ?? ''
  } catch {
    return ''
  }
}

function rememberLoginEmail(email: string) {
  try {
    const trimmed = email.trim()
    if (trimmed) localStorage.setItem(LAST_LOGIN_EMAIL_KEY, trimmed)
  } catch {
    // Ignore quota / private-mode failures.
  }
}

export function Login() {
  const { status, login, bootstrap, register } = useAuth()
  const { t } = useI18n()
  const navigate = useNavigate()
  const [searchParams] = useSearchParams()
  const [mode, setMode] = useState<'login' | 'register'>(() =>
    searchParams.get('mode') === 'register' || searchParams.get('invite')
      ? 'register'
      : 'login',
  )
  const [email, setEmail] = useState(
    () => searchParams.get('email')?.trim() || readLastLoginEmail(),
  )
  const [password, setPassword] = useState('')
  const [displayName, setDisplayName] = useState('Admin')
  const [inviteToken, setInviteToken] = useState(
    () => searchParams.get('invite')?.trim() ?? '',
  )
  const [error, setError] = useState<string | null>(null)
  const [sessionNotice, setSessionNotice] = useState(false)
  const [busy, setBusy] = useState(false)

  useEffect(() => {
    const fromQuery = searchParams.get('returnTo')
    if (fromQuery && fromQuery.startsWith('/') && !fromQuery.startsWith('//')) {
      sessionStorage.setItem(RETURN_TO_KEY, fromQuery)
    }
    // Only consume on the real /login route. App may soft-render <Login /> on
    // "/" while handleUnauthorizedRedirect navigates to /login; consuming
    // early would clear the notice before that navigation lands.
    if (window.location.pathname.startsWith('/login')) {
      setSessionNotice(consumeSessionExpiredNotice())
    }
  }, [searchParams])

  const isBootstrap = Boolean(status?.bootstrap_available)
  const registrationMode = status?.registration_mode ?? 'disabled'
  const canRegister =
    !isBootstrap &&
    (registrationMode === 'open' || registrationMode === 'invite')
  const inviteRequired = registrationMode === 'invite'
  const showRegister = mode === 'register' && canRegister
  const ssoProviders = (status?.sso_providers ?? []).filter((p) => p.enabled)
  const settingPassword = isBootstrap || showRegister
  const policy = status?.password_policy ?? DEFAULT_PASSWORD_POLICY
  const minLength = passwordFieldMinLength(settingPassword, policy)
  const submitDisabled =
    busy ||
    (settingPassword && !passwordMeetsPolicy(password, policy)) ||
    (showRegister && inviteRequired && !inviteToken.trim())

  const onSubmit = async (e: FormEvent) => {
    e.preventDefault()
    setBusy(true)
    setError(null)
    try {
      if (isBootstrap) {
        await bootstrap(email, password, displayName)
      } else if (showRegister) {
        await register(
          email,
          password,
          displayName,
          inviteRequired ? inviteToken.trim() : undefined,
        )
      } else {
        await login(email, password)
      }
      rememberLoginEmail(email)
      const returnTo =
        consumeReturnToPath() ??
        peekReturnToPath() ??
        searchParams.get('returnTo')
      if (
        returnTo &&
        returnTo.startsWith('/') &&
        !returnTo.startsWith('//') &&
        !returnTo.startsWith('/login')
      ) {
        navigate(returnTo, { replace: true })
      }
    } catch (err) {
      setError(friendlyErrorMessage(err, t, 'login'))
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="login-shell">
      <div className="login-shell-actions">
        <LanguageMenu />
      </div>
      <form
        className="login-panel"
        onSubmit={(e) => void onSubmit(e)}
        {...testIdProps(TestIds.loginPanel)}
      >
        <div className="brand">
          <VulykLogo />
          <span className="brand-tag" {...testIdProps(TestIds.loginBrandTag)}>
            {isBootstrap
              ? t('login.bootstrapTitle')
              : showRegister
                ? t('login.registerTitle')
                : t('login.title')}
          </span>
        </div>
        <p className="muted">
          {isBootstrap ? t('login.bootstrapSubtitle') : t('login.subtitle')}
        </p>
        {sessionNotice ? (
          <p
            className="error"
            role="status"
            {...testIdProps(TestIds.loginSessionExpiredNotice)}
          >
            {t('login.sessionExpired')}
          </p>
        ) : null}
        {(isBootstrap || showRegister) && (
          <label className="field">
            <span>{t('login.displayName')}</span>
            <input
              value={displayName}
              onChange={(e) => setDisplayName(e.target.value)}
              required
              autoComplete="name"
              {...testIdProps(TestIds.loginDisplayNameInput)}
            />
          </label>
        )}
        <label className="field">
          <span>{t('login.email')}</span>
          <input
            type="email"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            placeholder={t('login.emailPlaceholder')}
            required
            autoComplete="username"
            {...testIdProps(TestIds.loginEmailInput)}
          />
        </label>
        <label className="field">
          <span>{t('login.password')}</span>
          <input
            type="password"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            required
            {...(minLength != null ? { minLength } : {})}
            autoComplete={settingPassword ? 'new-password' : 'current-password'}
            {...testIdProps(TestIds.loginPasswordInput)}
          />
          {settingPassword && (
            <PasswordRequirements password={password} policy={policy} />
          )}
        </label>
        {showRegister && inviteRequired && (
          <label className="field">
            <span>{t('login.inviteToken')}</span>
            <input
              value={inviteToken}
              onChange={(e) => setInviteToken(e.target.value)}
              required
              autoComplete="off"
              spellCheck={false}
              {...testIdProps(TestIds.loginInviteTokenInput)}
            />
          </label>
        )}
        {error && (
          <p className="error" {...testIdProps(TestIds.loginError)}>
            {error}
          </p>
        )}
        <button
          className="btn"
          type="submit"
          disabled={submitDisabled}
          {...testIdProps(TestIds.loginSubmitButton)}
        >
          {busy
            ? t('login.working')
            : isBootstrap
              ? t('login.createAdmin')
              : showRegister
                ? t('login.registerSubmit')
                : t('login.submit')}
        </button>

        {!isBootstrap && canRegister && (
          <button
            type="button"
            className="btn secondary"
            style={{ marginTop: '0.5rem' }}
            onClick={() =>
              setMode((m) => (m === 'login' ? 'register' : 'login'))
            }
            {...testIdProps(TestIds.loginRegisterToggle)}
          >
            {showRegister ? t('login.backToSignIn') : t('login.register')}
          </button>
        )}

        {!isBootstrap && ssoProviders.length > 0 && (
          <div style={{ marginTop: '1rem' }}>
            {ssoProviders.map((p, index) => (
              <button
                key={p.id}
                type="button"
                className="btn secondary"
                style={{ width: '100%', marginTop: '0.35rem' }}
                onClick={() => {
                  window.location.href = ssoStartUrl(p.provider_key)
                }}
                {...listItemProps(TestIds.loginSsoButton, {
                  entityId: p.id,
                  entityKey: p.provider_key,
                  index,
                })}
              >
                {t('login.sso', { name: p.display_name })}
              </button>
            ))}
          </div>
        )}
      </form>
    </div>
  )
}
