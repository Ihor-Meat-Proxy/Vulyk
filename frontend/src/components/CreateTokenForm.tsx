import {
  useEffect,
  useState,
  type CSSProperties,
  type FormEvent,
} from 'react'
import { api, type Project } from '../api'
import { PROJECT_PERMISSIONS, type Permission } from '../permissions'
import { listChildProps, testIdProps } from '../testing'

export type CreateTokenFormIds = {
  nameInput: string
  projectSelect: string
  permissions: string
  permissionCheckbox: string
  submit: string
}

export type CreateTokenFormCopy = {
  name: string
  project: string
  permissions: string
  permissionsHelp: string
  submit: string
  projectRequired: string
  permissionsRequired: string
  needProject: string
}

/** Shared validation for Admin + Settings token create (#436). */
export function validateCreateTokenInput(input: {
  projectId: string
  permissions: readonly Permission[]
}): 'ok' | 'project' | 'permissions' {
  if (!input.projectId) return 'project'
  if (input.permissions.length === 0) return 'permissions'
  return 'ok'
}

type Props = {
  projects: Project[]
  defaultName: string
  defaultPermissions?: Permission[]
  preferredProjectId?: string | null
  copy: CreateTokenFormCopy
  testIds: CreateTokenFormIds
  style?: CSSProperties
  onCreated: (secret: string) => void
  onError: (message: string) => void
}

export function CreateTokenForm({
  projects,
  defaultName,
  defaultPermissions = ['view_project', 'view_reports'],
  preferredProjectId = null,
  copy,
  testIds,
  style,
  onCreated,
  onError,
}: Props) {
  const [tokenName, setTokenName] = useState(defaultName)
  const [tokenProjectId, setTokenProjectId] = useState(
    () => preferredProjectId || projects[0]?.id || '',
  )
  const [tokenPerms, setTokenPerms] = useState<Permission[]>([
    ...defaultPermissions,
  ])

  useEffect(() => {
    if (preferredProjectId) {
      setTokenProjectId(preferredProjectId)
      return
    }
    if (!tokenProjectId && projects[0]?.id) {
      setTokenProjectId(projects[0].id)
    }
  }, [preferredProjectId, projects, tokenProjectId])

  const togglePerm = (perm: Permission) => {
    setTokenPerms((prev) =>
      prev.includes(perm) ? prev.filter((p) => p !== perm) : [...prev, perm],
    )
  }

  const onSubmit = async (e: FormEvent) => {
    e.preventDefault()
    const verdict = validateCreateTokenInput({
      projectId: tokenProjectId,
      permissions: tokenPerms,
    })
    if (verdict === 'project') {
      onError(copy.projectRequired)
      return
    }
    if (verdict === 'permissions') {
      onError(copy.permissionsRequired)
      return
    }
    try {
      const res = await api.createToken(tokenName.trim() || defaultName, {
        projectId: tokenProjectId,
        permissions: tokenPerms,
      })
      onCreated(res.secret)
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err))
    }
  }

  return (
    <form
      className="stack-form"
      style={style}
      onSubmit={(e) => void onSubmit(e)}
    >
      <label className="field">
        <span>{copy.name}</span>
        <input
          value={tokenName}
          onChange={(e) => setTokenName(e.target.value)}
          required
          {...testIdProps(testIds.nameInput)}
        />
      </label>
      <label className="field">
        <span>{copy.project}</span>
        <select
          value={tokenProjectId}
          onChange={(e) => setTokenProjectId(e.target.value)}
          required
          aria-label={copy.project}
          {...testIdProps(testIds.projectSelect)}
        >
          {projects.length === 0 && (
            <option value="">{copy.needProject}</option>
          )}
          {projects.map((p) => (
            <option key={p.id} value={p.id}>
              {p.key} — {p.name}
            </option>
          ))}
        </select>
      </label>
      <fieldset className="field" {...testIdProps(testIds.permissions)}>
        <legend>{copy.permissions}</legend>
        <p className="muted" style={{ marginTop: 0 }}>
          {copy.permissionsHelp}
        </p>
        <div className="stack-form" style={{ gap: '0.35rem' }}>
          {PROJECT_PERMISSIONS.map((perm) => (
            <label key={perm} className="inline-check">
              <input
                type="checkbox"
                checked={tokenPerms.includes(perm)}
                onChange={() => togglePerm(perm)}
                {...listChildProps(
                  testIds.permissionCheckbox,
                  perm.replaceAll('_', '-'),
                )}
              />
              <span>{perm}</span>
            </label>
          ))}
        </div>
      </fieldset>
      <button
        className="btn"
        type="submit"
        {...testIdProps(testIds.submit)}
      >
        {copy.submit}
      </button>
    </form>
  )
}
