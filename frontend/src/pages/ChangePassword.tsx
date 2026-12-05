import { useState, type FormEvent } from 'react'
import { useAuth } from '../auth'
import { PasswordRequirements } from '../components/PasswordRequirements'
import { VulykLogo } from '../components/VulykLogo'
import { useI18n } from '../i18n'
import { DEFAULT_PASSWORD_POLICY, passwordMeetsPolicy } from '../passwordPolicy'
import { TestIds, testIdProps } from '../testing'

export function ChangePassword() {
  const { user, status, changePassword, logout } = useAuth()
  const { t } = useI18n()
  const [currentPassword, setCurrentPassword] = useState('')
  const [newPassword, setNewPassword] = useState('')
  const [confirm, setConfirm] = useState('')
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const [attempted, setAttempted] = useState(false)
  const [blurred, setBlurred] = useState({
    newPassword: false,
    confirm: false,
  })

  const policy = status?.password_policy ?? DEFAULT_PASSWORD_POLICY
  const requireCurrent = Boolean(user && !user.must_change_password)
  const forced = Boolean(user?.must_change_password)
  const meetsPolicy = passwordMeetsPolicy(newPassword, policy)
  const confirmMismatch = Boolean(confirm) && newPassword !== confirm
  const submitDisabled = busy || !meetsPolicy || confirmMismatch

  const newError = !newPassword.trim()
    ? t('login.passwordRequired')
    : !meetsPolicy
      ? t('password.submitDisabledHint')
      : null
  const confirmError = !confirm.trim()
    ? t('login.passwordRequired')
    : newPassword !== confirm
      ? t('password.mismatch')
      : null
  const showNewInvalid = (attempted || blurred.newPassword) && Boolean(newError)
  const showConfirmInvalid =
    (attempted || blurred.confirm) && Boolean(confirmError)

  const onSubmit = async (e: FormEvent) => {
    e.preventDefault()
    setAttempted(true)
    setError(null)
    if (newError || confirmError) {
      setError(confirmError ?? newError)
      return
    }
    setBusy(true)
    try {
      await changePassword(
        newPassword,
        requireCurrent || currentPassword
          ? currentPassword || undefined
          : undefined,
      )
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="login-shell" {...testIdProps(TestIds.changePasswordShell)}>
      <form
        className="login-panel"
        noValidate
        onSubmit={(e) => void onSubmit(e)}
        {...testIdProps(TestIds.changePasswordPanel)}
      >
        <div className="brand">
          <VulykLogo />
          <span className="brand-tag">{t('password.title')}</span>
        </div>
        <p className="muted" {...testIdProps(TestIds.changePasswordSubtitle)}>
          {forced ? t('password.forcedSubtitle') : t('password.subtitle')}
        </p>
        {forced && (
          <p
            className="muted"
            {...testIdProps(TestIds.changePasswordPolicyNote)}
          >
            {t('password.forcedPolicyNote')}
          </p>
        )}
        {(requireCurrent || forced) && (
          <label className="field">
            <span>
              {t('password.current')}
              {forced ? ` (${t('password.currentOptional')})` : ''}
            </span>
            <input
              type="password"
              value={currentPassword}
              onChange={(e) => setCurrentPassword(e.target.value)}
              autoComplete="current-password"
              aria-required={requireCurrent || undefined}
              {...testIdProps(TestIds.changePasswordCurrentInput)}
            />
          </label>
        )}
        <label className="field">
          <span>{t('password.new')}</span>
          <input
            type="password"
            value={newPassword}
            onChange={(e) => setNewPassword(e.target.value)}
            onBlur={() => setBlurred((b) => ({ ...b, newPassword: true }))}
            aria-required
            aria-invalid={showNewInvalid ? true : undefined}
            minLength={policy.min_length}
            autoComplete="new-password"
            {...testIdProps(TestIds.changePasswordNewInput)}
          />
          <PasswordRequirements password={newPassword} policy={policy} />
        </label>
        <label className="field">
          <span>{t('password.confirm')}</span>
          <input
            type="password"
            value={confirm}
            onChange={(e) => setConfirm(e.target.value)}
            onBlur={() => setBlurred((b) => ({ ...b, confirm: true }))}
            aria-required
            aria-invalid={showConfirmInvalid ? true : undefined}
            minLength={policy.min_length}
            autoComplete="new-password"
            {...testIdProps(TestIds.changePasswordConfirmInput)}
          />
        </label>
        {error && (
          <p
            className="error"
            role="alert"
            {...testIdProps(TestIds.changePasswordError)}
          >
            {error}
          </p>
        )}
        {submitDisabled && !busy && (
          <p
            className="muted"
            {...testIdProps(TestIds.changePasswordDisabledHint)}
          >
            {confirmMismatch
              ? t('password.mismatch')
              : t('password.submitDisabledHint')}
          </p>
        )}
        <button
          className="btn"
          type="submit"
          disabled={submitDisabled}
          {...testIdProps(TestIds.changePasswordSubmitButton)}
        >
          {busy ? t('login.working') : t('password.submit')}
        </button>
        <button
          type="button"
          className="btn secondary"
          style={{ marginTop: '0.5rem' }}
          onClick={() => void logout()}
          {...testIdProps(TestIds.changePasswordSignOutButton)}
        >
          {t('nav.signOut')}
        </button>
      </form>
    </div>
  )
}
