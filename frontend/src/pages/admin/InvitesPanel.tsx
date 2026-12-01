import { useCallback, useEffect, useState, type FormEvent } from 'react'
import {
  api,
  type CreateInviteResponse,
  type InvitePublic,
  type ProjectRole,
} from '../../api'
import { useConfirmDialog } from '../../hooks/useConfirmDialog'
import { useI18n } from '../../i18n'
import { PROJECT_ROLES, roleDisplayName } from '../../permissions'
import { TestIds, listItemProps, testIdProps } from '../../testing'
import { formatTimestamp } from '../../timezone'

type Props = {
  onError: (msg: string) => void
}

function inviteLink(token: string, email: string): string {
  const url = new URL(window.location.origin)
  url.pathname = '/login'
  url.searchParams.set('mode', 'register')
  url.searchParams.set('invite', token)
  if (email) url.searchParams.set('email', email)
  return url.toString()
}

export function InvitesPanel({ onError }: Props) {
  const { t } = useI18n()
  const { confirmAsync, confirmDialog } = useConfirmDialog()
  const [invites, setInvites] = useState<InvitePublic[] | null>(null)
  const [email, setEmail] = useState('')
  const [role, setRole] = useState<ProjectRole>('viewer')
  const [expiresDays, setExpiresDays] = useState(7)
  const [created, setCreated] = useState<CreateInviteResponse | null>(null)
  const [copied, setCopied] = useState<'token' | 'link' | null>(null)
  const [busy, setBusy] = useState(false)

  const load = useCallback(async () => {
    try {
      setInvites(await api.listInvites('pending'))
    } catch (err) {
      setInvites([])
      onError(err instanceof Error ? err.message : String(err))
    }
  }, [onError])

  useEffect(() => {
    void load()
  }, [load])

  const onSubmit = async (e: FormEvent) => {
    e.preventDefault()
    setBusy(true)
    setCopied(null)
    try {
      const res = await api.createInvite({
        email: email.trim(),
        role,
        expires_in_days: expiresDays,
      })
      setCreated(res)
      setEmail('')
      setRole('viewer')
      setExpiresDays(7)
      await load()
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const onRevoke = async (invite: InvitePublic) => {
    const ok = await confirmAsync({
      title: t('admin.invitesRevokeConfirmTitle'),
      message: t('admin.invitesRevokeConfirm', { email: invite.email }),
      confirmLabel: t('admin.invitesRevoke'),
      variant: 'danger',
    })
    if (!ok) return
    try {
      await api.revokeInvite(invite.id)
      if (created?.invite.id === invite.id) setCreated(null)
      await load()
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err))
    }
  }

  const copyText = async (value: string, kind: 'token' | 'link') => {
    try {
      await navigator.clipboard.writeText(value)
      setCopied(kind)
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err))
    }
  }

  const rows = invites ?? []
  const expired = (inv: InvitePublic) =>
    new Date(inv.expires_at).getTime() < Date.now()

  return (
    <div
      className="panel admin-grid"
      {...testIdProps(TestIds.adminInvitesPanel)}
    >
      <div>
        <h3>{t('admin.invites')}</h3>
        <p className="muted">{t('admin.invitesHelp')}</p>
        {created && (
          <div
            className="notice"
            role="status"
            {...testIdProps(TestIds.adminInvitesSecretOnce)}
          >
            <p>
              <strong>{t('admin.invitesCopyNow')}</strong>
            </p>
            <p
              className="token-secret"
              {...testIdProps(TestIds.adminInvitesTokenValue)}
            >
              <code>{created.token}</code>
            </p>
            <div className="row-actions">
              <button
                type="button"
                className="btn secondary"
                onClick={() => void copyText(created.token, 'token')}
                {...testIdProps(TestIds.adminInvitesCopyTokenButton)}
              >
                {copied === 'token'
                  ? t('admin.invitesCopied')
                  : t('admin.invitesCopyToken')}
              </button>
              <button
                type="button"
                className="btn secondary"
                onClick={() =>
                  void copyText(
                    inviteLink(created.token, created.invite.email),
                    'link',
                  )
                }
                {...testIdProps(TestIds.adminInvitesCopyLinkButton)}
              >
                {copied === 'link'
                  ? t('admin.invitesCopied')
                  : t('admin.invitesCopyLink')}
              </button>
            </div>
          </div>
        )}
        {invites === null ? (
          <p className="muted">{t('common.loading')}</p>
        ) : rows.length === 0 ? (
          <p className="muted" {...testIdProps(TestIds.adminInvitesEmpty)}>
            {t('admin.invitesEmpty')}
          </p>
        ) : (
          <ul className="plain-list" {...testIdProps(TestIds.adminInvitesList)}>
            {rows.map((inv, index) => (
              <li
                key={inv.id}
                {...listItemProps(TestIds.adminInvitesRow, {
                  entityId: inv.id,
                  index,
                })}
              >
                <strong>{inv.email}</strong>
                {' · '}
                {roleDisplayName(inv.role)}
                {' · '}
                {expired(inv)
                  ? t('admin.invitesExpired')
                  : t('admin.invitesExpires', {
                      time: formatTimestamp(inv.expires_at),
                    })}
                <button
                  type="button"
                  className="linkish"
                  onClick={() => void onRevoke(inv)}
                  {...testIdProps(TestIds.adminInvitesRevokeButton)}
                >
                  {t('admin.invitesRevoke')}
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>
      <form
        className="stack-form"
        onSubmit={(e) => void onSubmit(e)}
        {...testIdProps(TestIds.adminInvitesForm)}
      >
        <h3>{t('admin.invitesCreate')}</h3>
        <label className="field">
          <span>{t('admin.invitesEmail')}</span>
          <input
            type="email"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            required
            autoComplete="off"
            {...testIdProps(TestIds.adminInvitesEmailInput)}
          />
        </label>
        <label className="field">
          <span>{t('admin.invitesRole')}</span>
          <select
            value={role}
            onChange={(e) => setRole(e.target.value as ProjectRole)}
            {...testIdProps(TestIds.adminInvitesRoleSelect)}
          >
            {PROJECT_ROLES.map((r) => (
              <option key={r} value={r}>
                {roleDisplayName(r)}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          <span>{t('admin.invitesExpiresDays')}</span>
          <input
            type="number"
            min={1}
            max={365}
            value={expiresDays}
            onChange={(e) => setExpiresDays(Number(e.target.value) || 7)}
            {...testIdProps(TestIds.adminInvitesExpiresInput)}
          />
        </label>
        <button
          className="btn"
          type="submit"
          disabled={busy}
          {...testIdProps(TestIds.adminInvitesCreateButton)}
        >
          {busy ? t('login.working') : t('admin.invitesCreate')}
        </button>
      </form>
      {confirmDialog}
    </div>
  )
}
