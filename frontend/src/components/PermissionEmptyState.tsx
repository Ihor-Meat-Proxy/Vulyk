import type { Permission } from '../permissions'
import { minimumRoleFor, roleDisplayName } from '../permissions'
import { useI18n } from '../i18n'
import { TestIds, testIdProps } from '../testing'
import { DocsLink } from './DocsLink'

type Props = {
  /** Localized denial sentence (page-specific). */
  message: string
  permission: Permission
  /** In-app docs path when a guide exists, e.g. `/docs/import`. */
  docsTo?: string
  docsTestIdSuffix?: string
}

/** Shared permission wall: names the required role, next step, optional docs link. */
export function PermissionEmptyState({
  message,
  permission,
  docsTo,
  docsTestIdSuffix,
}: Props) {
  const { t } = useI18n()
  const role = minimumRoleFor(permission)
  const roleLabel = role ? roleDisplayName(role) : null

  return (
    <div className="panel" {...testIdProps(TestIds.permissionEmptyState)}>
      <p className="muted" {...testIdProps(TestIds.permissionEmptyMessage)}>
        {message}
      </p>
      {roleLabel ? (
        <p {...testIdProps(TestIds.permissionEmptyRole)}>
          {t('permission.requiresRole', { role: roleLabel })}
        </p>
      ) : null}
      <p className="muted" {...testIdProps(TestIds.permissionEmptyAskAdmin)}>
        {t('permission.askAdmin')}
        {docsTo && docsTestIdSuffix ? (
          <>
            {' '}
            <DocsLink to={docsTo} testIdSuffix={docsTestIdSuffix} />
          </>
        ) : null}
      </p>
    </div>
  )
}
