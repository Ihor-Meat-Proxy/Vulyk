import { useEffect, useRef, useState, type FormEvent } from 'react'
import { useNavigate, useSearchParams } from 'react-router-dom'
import { api, ssoStartUrl, type MfaChallengeResponse } from '../api'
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
import {
  credentialToJson,
  isConditionalMediationAvailable,
  isWebAuthnCancel,
  isWebAuthnSupported,
  requestOptionsFromServer,
} from '../webauthn'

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

function isValidEmail(value: string): boolean {
  return /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(value.trim())
}

export function Login() {
  const {
    status,
    login,
    verifyMfa,
    bootstrap,
    register,
    setToken,
    refreshStatus,
  } = useAuth()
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
  const [mfaChallenge, setMfaChallenge] = useState<MfaChallengeResponse | null>(
    null,
  )
  const [mfaCode, setMfaCode] = useState('')
  const [error, setError] = useState<string | null>(null)
  const [passkeyError, setPasskeyError] = useState<string | null>(null)
  const [sessionNotice, setSessionNotice] = useState(false)
  const [busy, setBusy] = useState(false)
  const [passkeyBusy, setPasskeyBusy] = useState(false)
  /** After first submit attempt — enables aria-invalid / field messages. */
  const [attempted, setAttempted] = useState(false)
  const [blurred, setBlurred] = useState({
    email: false,
    password: false,
    displayName: false,
    inviteToken: false,
    mfaCode: false,
  })
  const conditionalAbortRef = useRef<AbortController | null>(null)
  const emailInputRef = useRef<HTMLInputElement | null>(null)
  const passwordInputRef = useRef<HTMLInputElement | null>(null)
  const displayNameInputRef = useRef<HTMLInputElement | null>(null)
  const inviteTokenInputRef = useRef<HTMLInputElement | null>(null)
  const mfaCodeInputRef = useRef<HTMLInputElement | null>(null)
  const emailRef = useRef(email)

  useEffect(() => {
    emailRef.current = email
  }, [email])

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
    busy || (settingPassword && !passwordMeetsPolicy(password, policy))
  const showPasskey =
    Boolean(status) &&
    !isBootstrap &&
    !showRegister &&
    !mfaChallenge &&
    isWebAuthnSupported()

  const navigateAfterSignIn = () => {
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
  }

  /** Same post-login path as password `login()`: store token, refresh, navigate. */
  const completePasskeySignIn = async (
    token: string,
    emailForRemember?: string,
  ) => {
    setToken(token)
    await refreshStatus()
    if (emailForRemember?.trim()) rememberLoginEmail(emailForRemember)
    navigateAfterSignIn()
  }

  const abortConditional = () => {
    conditionalAbortRef.current?.abort()
    conditionalAbortRef.current = null
  }

  const runPasskeyAuthenticate = async (opts: {
    conditional: boolean
    signal?: AbortSignal
  }) => {
    const trimmed = emailRef.current.trim()
    const begin = await api.passkeyAuthenticateBegin({
      conditional: opts.conditional,
      ...(trimmed ? { email: trimmed } : {}),
    })
    const requestOptions = requestOptionsFromServer(begin.options)
    if (opts.signal) {
      requestOptions.signal = opts.signal
    }
    if (opts.conditional) {
      requestOptions.mediation = 'conditional'
    }
    const assertion = (await navigator.credentials.get(
      requestOptions,
    )) as PublicKeyCredential | null
    if (!assertion) {
      throw new Error('passkey assertion missing')
    }
    const res = await api.passkeyAuthenticateFinish({
      challenge_id: begin.challenge_id,
      credential: credentialToJson(assertion),
    })
    await completePasskeySignIn(res.token, trimmed || res.user.email)
  }

  // Conditional UI (autofill) — discoverable / identified when email is filled.
  useEffect(() => {
    if (!showPasskey) return
    let cancelled = false
    const ac = new AbortController()
    conditionalAbortRef.current = ac
    void (async () => {
      const available = await isConditionalMediationAvailable()
      if (!available || cancelled) return
      try {
        await runPasskeyAuthenticate({ conditional: true, signal: ac.signal })
      } catch (err) {
        // Autofill noise must stay silent — password form stays usable.
        // (Surfacing here breaks setup-wizard e2e: Login mounts after setup
        // with `.login-panel .error` from a failed conditional ceremony.)
        void err
      } finally {
        if (conditionalAbortRef.current === ac) {
          conditionalAbortRef.current = null
        }
      }
    })()
    return () => {
      cancelled = true
      ac.abort()
    }
    // Mount once per login shell; email read via ref for identified flow.
    // eslint-disable-next-line react-hooks/exhaustive-deps -- conditional UI starts once
  }, [showPasskey])

  const onPasskeyClick = async () => {
    abortConditional()
    setPasskeyBusy(true)
    setPasskeyError(null)
    setError(null)
    try {
      await runPasskeyAuthenticate({ conditional: false })
    } catch (err) {
      if (!isWebAuthnCancel(err)) {
        setPasskeyError(friendlyErrorMessage(err, t, 'login'))
      }
    } finally {
      setPasskeyBusy(false)
    }
  }

  const emailError =
    !email.trim()
      ? t('login.emailRequired')
      : !isValidEmail(email)
        ? t('login.emailInvalid')
        : null
  const passwordError = !password ? t('login.passwordRequired') : null
  const displayNameError =
    (isBootstrap || showRegister) && !displayName.trim()
      ? t('login.displayNameRequired')
      : null
  const inviteTokenError =
    showRegister && inviteRequired && !inviteToken.trim()
      ? t('login.inviteTokenRequired')
      : null
  const mfaCodeError =
    mfaChallenge != null && !mfaCode.trim() ? t('login.mfaCodeRequired') : null

  const showEmailInvalid =
    (attempted || blurred.email) && Boolean(emailError)
  const showPasswordInvalid =
    (attempted || blurred.password) && Boolean(passwordError)
  const showDisplayNameInvalid =
    (attempted || blurred.displayName) && Boolean(displayNameError)
  const showInviteTokenInvalid =
    (attempted || blurred.inviteToken) && Boolean(inviteTokenError)
  const showMfaCodeInvalid =
    (attempted || blurred.mfaCode) && Boolean(mfaCodeError)

  const onSubmit = async (e: FormEvent) => {
    e.preventDefault()
    abortConditional()
    setAttempted(true)
    setError(null)
    setPasskeyError(null)

    if (mfaChallenge) {
      if (mfaCodeError) {
        mfaCodeInputRef.current?.focus()
        return
      }
    } else {
      const firstInvalid =
        (displayNameError && displayNameInputRef.current) ||
        (emailError && emailInputRef.current) ||
        (passwordError && passwordInputRef.current) ||
        (inviteTokenError && inviteTokenInputRef.current)
      if (displayNameError || emailError || passwordError || inviteTokenError) {
        if (firstInvalid instanceof HTMLElement) firstInvalid.focus()
        return
      }
    }

    setBusy(true)
    try {
      if (mfaChallenge) {
        await verifyMfa(mfaChallenge.mfa_token, mfaCode.trim())
        setMfaChallenge(null)
        setMfaCode('')
        setAttempted(false)
        rememberLoginEmail(email)
        navigateAfterSignIn()
        return
      }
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
        const result = await login(email, password)
        if (result !== 'ok') {
          setMfaChallenge(result)
          setPassword('')
          setAttempted(false)
          return
        }
      }
      rememberLoginEmail(email)
      navigateAfterSignIn()
    } catch (err) {
      setError(friendlyErrorMessage(err, t, 'login'))
    } finally {
      setBusy(false)
    }
  }

  const cancelMfa = () => {
    setMfaChallenge(null)
    setMfaCode('')
    setError(null)
    setAttempted(false)
  }

  return (
    <div className="login-shell">
      <div className="login-shell-actions">
        <LanguageMenu />
      </div>
      <form
        className="login-panel"
        noValidate
        onSubmit={(e) => void onSubmit(e)}
        {...testIdProps(TestIds.loginPanel)}
      >
        <div className="brand">
          <VulykLogo />
          <h1 className="brand-tag" {...testIdProps(TestIds.loginBrandTag)}>
            {mfaChallenge
              ? t('login.mfaTitle')
              : isBootstrap
                ? t('login.bootstrapTitle')
                : showRegister
                  ? t('login.registerTitle')
                  : t('login.title')}
          </h1>
        </div>
        <p className="muted">
          {mfaChallenge
            ? t('login.mfaSubtitle')
            : isBootstrap
              ? t('login.bootstrapSubtitle')
              : t('login.subtitle')}
        </p>
        {sessionNotice && !mfaChallenge ? (
          <p
            className="error"
            role="status"
            {...testIdProps(TestIds.loginSessionExpiredNotice)}
          >
            {t('login.sessionExpired')}
          </p>
        ) : null}

        {mfaChallenge ? (
          <label className="field">
            <span>{t('login.mfaCode')}</span>
            <input
              ref={mfaCodeInputRef}
              type="text"
              inputMode="numeric"
              autoComplete="one-time-code"
              value={mfaCode}
              onChange={(e) => setMfaCode(e.target.value)}
              onBlur={() => setBlurred((b) => ({ ...b, mfaCode: true }))}
              aria-required="true"
              aria-invalid={showMfaCodeInvalid ? true : undefined}
              aria-describedby={
                showMfaCodeInvalid ? TestIds.loginMfaCodeError : undefined
              }
              spellCheck={false}
              {...testIdProps(TestIds.loginMfaCodeInput)}
            />
            {showMfaCodeInvalid && mfaCodeError ? (
              <span
                className="error"
                id={TestIds.loginMfaCodeError}
                {...testIdProps(TestIds.loginMfaCodeError)}
              >
                {mfaCodeError}
              </span>
            ) : null}
          </label>
        ) : (
          <>
            {(isBootstrap || showRegister) && (
              <label className="field">
                <span>{t('login.displayName')}</span>
                <input
                  ref={displayNameInputRef}
                  value={displayName}
                  onChange={(e) => setDisplayName(e.target.value)}
                  onBlur={() =>
                    setBlurred((b) => ({ ...b, displayName: true }))
                  }
                  aria-required="true"
                  aria-invalid={showDisplayNameInvalid ? true : undefined}
                  aria-describedby={
                    showDisplayNameInvalid
                      ? TestIds.loginDisplayNameError
                      : undefined
                  }
                  autoComplete="name"
                  {...testIdProps(TestIds.loginDisplayNameInput)}
                />
                {showDisplayNameInvalid && displayNameError ? (
                  <span
                    className="error"
                    id={TestIds.loginDisplayNameError}
                    {...testIdProps(TestIds.loginDisplayNameError)}
                  >
                    {displayNameError}
                  </span>
                ) : null}
              </label>
            )}
            <label className="field">
              <span>{t('login.email')}</span>
              <input
                ref={emailInputRef}
                type="email"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                onBlur={() => setBlurred((b) => ({ ...b, email: true }))}
                placeholder={t('login.emailPlaceholder')}
                aria-required="true"
                aria-invalid={showEmailInvalid ? true : undefined}
                aria-describedby={
                  showEmailInvalid ? TestIds.loginEmailError : undefined
                }
                autoComplete={showPasskey ? 'username webauthn' : 'username'}
                {...testIdProps(TestIds.loginEmailInput)}
              />
              {showEmailInvalid && emailError ? (
                <span
                  className="error"
                  id={TestIds.loginEmailError}
                  {...testIdProps(TestIds.loginEmailError)}
                >
                  {emailError}
                </span>
              ) : null}
            </label>
            <label className="field">
              <span>{t('login.password')}</span>
              <input
                ref={passwordInputRef}
                type="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                onBlur={() => setBlurred((b) => ({ ...b, password: true }))}
                aria-required="true"
                aria-invalid={showPasswordInvalid ? true : undefined}
                aria-describedby={
                  showPasswordInvalid ? TestIds.loginPasswordError : undefined
                }
                {...(minLength != null ? { minLength } : {})}
                autoComplete={
                  settingPassword ? 'new-password' : 'current-password'
                }
                {...testIdProps(TestIds.loginPasswordInput)}
              />
              {showPasswordInvalid && passwordError ? (
                <span
                  className="error"
                  id={TestIds.loginPasswordError}
                  {...testIdProps(TestIds.loginPasswordError)}
                >
                  {passwordError}
                </span>
              ) : null}
              {settingPassword && (
                <PasswordRequirements password={password} policy={policy} />
              )}
            </label>
            {showRegister && inviteRequired && (
              <label className="field">
                <span>{t('login.inviteToken')}</span>
                <input
                  ref={inviteTokenInputRef}
                  value={inviteToken}
                  onChange={(e) => setInviteToken(e.target.value)}
                  onBlur={() =>
                    setBlurred((b) => ({ ...b, inviteToken: true }))
                  }
                  aria-required="true"
                  aria-invalid={showInviteTokenInvalid ? true : undefined}
                  aria-describedby={
                    showInviteTokenInvalid
                      ? TestIds.loginInviteTokenError
                      : undefined
                  }
                  autoComplete="off"
                  spellCheck={false}
                  {...testIdProps(TestIds.loginInviteTokenInput)}
                />
                {showInviteTokenInvalid && inviteTokenError ? (
                  <span
                    className="error"
                    id={TestIds.loginInviteTokenError}
                    {...testIdProps(TestIds.loginInviteTokenError)}
                  >
                    {inviteTokenError}
                  </span>
                ) : null}
              </label>
            )}
          </>
        )}
        {error && (
          <p
            className="error"
            role="alert"
            aria-live="assertive"
            {...testIdProps(TestIds.loginError)}
          >
            {error}
          </p>
        )}
        {passkeyError && (
          <p
            className="error"
            role="alert"
            aria-live="assertive"
            {...testIdProps(TestIds.loginPasskeyError)}
          >
            {passkeyError}
          </p>
        )}
        <button
          className="btn"
          type="submit"
          disabled={submitDisabled}
          {...testIdProps(
            mfaChallenge
              ? TestIds.loginMfaSubmitButton
              : TestIds.loginSubmitButton,
          )}
        >
          {busy
            ? t('login.working')
            : mfaChallenge
              ? t('login.mfaSubmit')
              : isBootstrap
                ? t('login.createAdmin')
                : showRegister
                  ? t('login.registerSubmit')
                  : t('login.submit')}
        </button>

        {mfaChallenge ? (
          <button
            type="button"
            className="btn secondary"
            style={{ marginTop: '0.5rem' }}
            onClick={cancelMfa}
            {...testIdProps(TestIds.loginMfaCancelButton)}
          >
            {t('login.backToSignIn')}
          </button>
        ) : (
          <>
            {showPasskey && (
              <button
                type="button"
                className="btn secondary"
                style={{ marginTop: '0.5rem' }}
                disabled={passkeyBusy || busy}
                onClick={() => void onPasskeyClick()}
                {...testIdProps(TestIds.loginPasskeyButton)}
              >
                {passkeyBusy ? t('login.passkeyWorking') : t('login.passkey')}
              </button>
            )}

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
          </>
        )}
      </form>
    </div>
  )
}
