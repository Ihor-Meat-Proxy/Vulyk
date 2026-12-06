import { useCallback, useEffect, useId, useState, type FormEvent } from 'react'
import {
  ApiError,
  api,
  type ConfigurationDetail,
  type ConfigurationGroupDetail,
  type ConfigurationGroupSummary,
} from '../api'
import { Dialog } from '../components/Dialog'
import { RunsSectionNav } from '../components/RunsSectionNav'
import { SectionBreadcrumbs } from '../components/SectionBreadcrumbs'
import { useConfirmDialog } from '../hooks/useConfirmDialog'
import { useProjectPermissions } from '../hooks/useProjectPermissions'
import { useI18n } from '../i18n'
import { TestIds, listItemProps, testIdProps } from '../testing'

type Props = {
  projectId: string | null
}

type VarDraft = {
  key: string
  name: string
  value: string
}

function draftKey(prefix: string): string {
  return typeof crypto !== 'undefined' &&
    typeof crypto.randomUUID === 'function'
    ? crypto.randomUUID()
    : `${prefix}-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`
}

function emptyVar(): VarDraft {
  return { key: draftKey('var'), name: '', value: '' }
}

function varsFromDetail(detail: ConfigurationDetail): VarDraft[] {
  const entries = Object.entries(detail.variables ?? {})
  if (entries.length === 0) return [emptyVar()]
  return entries.map(([name, value]) => ({
    key: draftKey(`var-${name}`),
    name,
    value,
  }))
}

function varsForApi(vars: VarDraft[]): Record<string, string> {
  const out: Record<string, string> = {}
  for (const v of vars) {
    const name = v.name.trim()
    if (!name) continue
    out[name] = v.value
  }
  return out
}

export function ConfigurationsPage({ projectId }: Props) {
  const { t } = useI18n()
  const { can } = useProjectPermissions(projectId)
  const canManage = can('create_edit_cases')
  const { confirmAsync, confirmDialog } = useConfirmDialog()

  const [groups, setGroups] = useState<ConfigurationGroupSummary[]>([])
  const [selectedGroupId, setSelectedGroupId] = useState<string | null>(null)
  const [groupDetail, setGroupDetail] =
    useState<ConfigurationGroupDetail | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [loading, setLoading] = useState(false)
  const [busy, setBusy] = useState(false)

  const [groupDialogOpen, setGroupDialogOpen] = useState(false)
  const [editingGroupId, setEditingGroupId] = useState<string | null>(null)
  const [groupName, setGroupName] = useState('')
  const [groupDescription, setGroupDescription] = useState('')
  const [groupDialogError, setGroupDialogError] = useState<string | null>(null)

  const [configDialogOpen, setConfigDialogOpen] = useState(false)
  const [editingConfigId, setEditingConfigId] = useState<string | null>(null)
  const [configName, setConfigName] = useState('')
  const [configDescription, setConfigDescription] = useState('')
  const [vars, setVars] = useState<VarDraft[]>([emptyVar()])
  const [configDialogError, setConfigDialogError] = useState<string | null>(
    null,
  )

  const groupNameId = useId()
  const groupDescId = useId()
  const configNameId = useId()
  const configDescId = useId()

  const refreshGroups = useCallback(async () => {
    if (!projectId) {
      setGroups([])
      return
    }
    setLoading(true)
    try {
      const list = await api.listConfigurationGroups(projectId)
      setGroups(list)
      setError(null)
      setSelectedGroupId((prev) => {
        if (prev && list.some((g) => g.id === prev)) return prev
        return list[0]?.id ?? null
      })
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setLoading(false)
    }
  }, [projectId])

  const refreshGroupDetail = useCallback(async () => {
    if (!projectId || !selectedGroupId) {
      setGroupDetail(null)
      return
    }
    try {
      setGroupDetail(
        await api.getConfigurationGroup(projectId, selectedGroupId),
      )
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }, [projectId, selectedGroupId])

  useEffect(() => {
    void refreshGroups()
  }, [refreshGroups])

  useEffect(() => {
    void refreshGroupDetail()
  }, [refreshGroupDetail])

  const openCreateGroup = () => {
    setEditingGroupId(null)
    setGroupName('')
    setGroupDescription('')
    setGroupDialogError(null)
    setGroupDialogOpen(true)
  }

  const openEditGroup = (group: ConfigurationGroupSummary) => {
    setEditingGroupId(group.id)
    setGroupName(group.name)
    setGroupDescription(group.description)
    setGroupDialogError(null)
    setGroupDialogOpen(true)
  }

  const closeGroupDialog = () => {
    if (busy) return
    setGroupDialogOpen(false)
    setGroupDialogError(null)
  }

  const onSubmitGroup = async (e?: FormEvent) => {
    e?.preventDefault()
    if (!projectId || !canManage) return
    const trimmed = groupName.trim()
    if (!trimmed) {
      setGroupDialogError(t('configurations.groupNameRequired'))
      return
    }
    setBusy(true)
    setGroupDialogError(null)
    try {
      const body = {
        name: trimmed,
        description: groupDescription.trim(),
      }
      if (editingGroupId) {
        await api.updateConfigurationGroup(projectId, editingGroupId, body)
      } else {
        const created = await api.createConfigurationGroup(projectId, body)
        setSelectedGroupId(created.id)
      }
      setGroupDialogOpen(false)
      await refreshGroups()
    } catch (err) {
      if (err instanceof ApiError && err.status === 409) {
        setGroupDialogError(t('configurations.groupNameTaken'))
      } else {
        setGroupDialogError(err instanceof Error ? err.message : String(err))
      }
    } finally {
      setBusy(false)
    }
  }

  const onDeleteGroup = async (group: ConfigurationGroupSummary) => {
    if (!projectId || !canManage) return
    const ok = await confirmAsync({
      title: t('configurations.deleteGroupTitle'),
      message: t('configurations.deleteGroupConfirm', { name: group.name }),
      confirmLabel: t('common.delete'),
      variant: 'danger',
    })
    if (!ok) return
    setBusy(true)
    try {
      await api.deleteConfigurationGroup(projectId, group.id)
      setError(null)
      if (selectedGroupId === group.id) setSelectedGroupId(null)
      await refreshGroups()
    } catch (err) {
      if (err instanceof ApiError && err.status === 409) {
        setError(t('configurations.groupInUseDelete'))
      } else {
        setError(err instanceof Error ? err.message : String(err))
      }
    } finally {
      setBusy(false)
    }
  }

  const openCreateConfig = () => {
    setEditingConfigId(null)
    setConfigName('')
    setConfigDescription('')
    setVars([emptyVar()])
    setConfigDialogError(null)
    setConfigDialogOpen(true)
  }

  const openEditConfig = async (id: string) => {
    if (!projectId || !selectedGroupId) return
    setBusy(true)
    setConfigDialogError(null)
    try {
      const detail = await api.getConfiguration(projectId, selectedGroupId, id)
      setEditingConfigId(detail.id)
      setConfigName(detail.name)
      setConfigDescription(detail.description)
      setVars(varsFromDetail(detail))
      setConfigDialogOpen(true)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const closeConfigDialog = () => {
    if (busy) return
    setConfigDialogOpen(false)
    setConfigDialogError(null)
  }

  const onSubmitConfig = async (e?: FormEvent) => {
    e?.preventDefault()
    if (!projectId || !selectedGroupId || !canManage) return
    const trimmed = configName.trim()
    if (!trimmed) {
      setConfigDialogError(t('configurations.nameRequired'))
      return
    }
    setBusy(true)
    setConfigDialogError(null)
    try {
      const body = {
        name: trimmed,
        description: configDescription.trim(),
        variables: varsForApi(vars),
      }
      if (editingConfigId) {
        await api.updateConfiguration(
          projectId,
          selectedGroupId,
          editingConfigId,
          body,
        )
      } else {
        await api.createConfiguration(projectId, selectedGroupId, body)
      }
      setConfigDialogOpen(false)
      await refreshGroups()
      await refreshGroupDetail()
    } catch (err) {
      if (err instanceof ApiError && err.status === 409) {
        setConfigDialogError(t('configurations.nameTaken'))
      } else {
        setConfigDialogError(err instanceof Error ? err.message : String(err))
      }
    } finally {
      setBusy(false)
    }
  }

  const onDeleteConfig = async (item: ConfigurationDetail) => {
    if (!projectId || !selectedGroupId || !canManage) return
    const ok = await confirmAsync({
      title: t('configurations.deleteTitle'),
      message: t('configurations.deleteConfirm', { name: item.name }),
      confirmLabel: t('common.delete'),
      variant: 'danger',
    })
    if (!ok) return
    setBusy(true)
    try {
      await api.deleteConfiguration(projectId, selectedGroupId, item.id)
      setError(null)
      await refreshGroups()
      await refreshGroupDetail()
    } catch (err) {
      if (err instanceof ApiError && err.status === 409) {
        setError(t('configurations.inUseDelete'))
      } else {
        setError(err instanceof Error ? err.message : String(err))
      }
    } finally {
      setBusy(false)
    }
  }

  if (!projectId) {
    return <p className="muted">{t('cases.selectProject')}</p>
  }

  const configs = groupDetail?.configurations ?? []
  const showLibraries = can('create_edit_cases') || can('view_project')

  return (
    <div className="panel" {...testIdProps(TestIds.configurationsPage)}>
      <SectionBreadcrumbs
        ariaLabel={t('runs.sectionBreadcrumbNav')}
        parentTo="/runs"
        parentLabel={t('nav.runs')}
        currentLabel={t('nav.configurations')}
        navTestId={TestIds.runsSectionBreadcrumbs}
        parentTestId={TestIds.runsSectionBreadcrumbParent}
        currentTestId={TestIds.runsSectionBreadcrumbCurrent}
      />
      <RunsSectionNav showLibraries={showLibraries} />
      <div className="detail-header">
        <h1 {...testIdProps(TestIds.pageHeading)}>{t('nav.configurations')}</h1>
        {canManage && (
          <button
            type="button"
            className="btn"
            onClick={openCreateGroup}
            disabled={busy}
            {...testIdProps(TestIds.configurationsCreateGroupButton)}
          >
            {t('configurations.createGroup')}
          </button>
        )}
      </div>
      <p className="muted" style={{ marginTop: 0 }}>
        {t('configurations.help')}
      </p>

      {error && (
        <p className="error" {...testIdProps(TestIds.configurationsError)}>
          {error}
        </p>
      )}

      {loading ? (
        <p className="muted" {...testIdProps(TestIds.configurationsLoading)}>
          {t('common.loading')}
        </p>
      ) : groups.length === 0 ? (
        <p
          className="muted"
          {...testIdProps(TestIds.configurationsGroupsEmpty)}
        >
          {t('configurations.groupsEmpty')}
        </p>
      ) : (
        <div
          style={{
            display: 'grid',
            gridTemplateColumns: 'minmax(220px, 1fr) minmax(0, 2fr)',
            gap: '1.25rem',
            alignItems: 'start',
          }}
        >
          <table
            className="table"
            {...testIdProps(TestIds.configurationsGroupsList)}
          >
            <thead>
              <tr>
                <th>{t('configurations.colGroup')}</th>
                <th>{t('configurations.colConfigs')}</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {groups.map((group, index) => (
                <tr
                  key={group.id}
                  className={
                    selectedGroupId === group.id ? 'row-active' : undefined
                  }
                  {...listItemProps(TestIds.configurationGroupRow, {
                    entityId: group.id,
                    index,
                  })}
                >
                  <td>
                    <button
                      type="button"
                      className="btn secondary"
                      style={{
                        width: '100%',
                        textAlign: 'left',
                        fontWeight:
                          selectedGroupId === group.id ? 600 : undefined,
                      }}
                      onClick={() => setSelectedGroupId(group.id)}
                      {...testIdProps(TestIds.configurationGroupRowSelect)}
                    >
                      <span {...testIdProps(TestIds.configurationGroupRowName)}>
                        {group.name}
                      </span>
                    </button>
                  </td>
                  <td {...testIdProps(TestIds.configurationGroupRowCount)}>
                    {group.configuration_count}
                  </td>
                  <td>
                    {canManage && (
                      <div className="req-form" style={{ margin: 0 }}>
                        <button
                          type="button"
                          className="btn secondary"
                          onClick={() => openEditGroup(group)}
                          disabled={busy}
                          {...testIdProps(TestIds.configurationGroupRowEdit)}
                        >
                          {t('common.edit')}
                        </button>
                        <button
                          type="button"
                          className="btn secondary"
                          onClick={() => void onDeleteGroup(group)}
                          disabled={busy}
                          {...testIdProps(TestIds.configurationGroupRowDelete)}
                        >
                          {t('common.delete')}
                        </button>
                      </div>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>

          <div>
            <div className="detail-header">
              <h3 style={{ margin: 0, fontSize: '1.05rem' }}>
                {groupDetail?.name ?? t('configurations.configsHeading')}
              </h3>
              {canManage && selectedGroupId && (
                <button
                  type="button"
                  className="btn"
                  onClick={openCreateConfig}
                  disabled={busy}
                  {...testIdProps(TestIds.configurationsCreateButton)}
                >
                  {t('configurations.create')}
                </button>
              )}
            </div>
            {!selectedGroupId ? (
              <p className="muted">{t('configurations.selectGroup')}</p>
            ) : configs.length === 0 ? (
              <p
                className="muted"
                {...testIdProps(TestIds.configurationsEmpty)}
              >
                {t('configurations.empty')}
              </p>
            ) : (
              <table
                className="table"
                {...testIdProps(TestIds.configurationsList)}
              >
                <thead>
                  <tr>
                    <th>{t('configurations.colName')}</th>
                    <th>{t('configurations.colVariables')}</th>
                    <th />
                  </tr>
                </thead>
                <tbody>
                  {configs.map((item, index) => (
                    <tr
                      key={item.id}
                      {...listItemProps(TestIds.configurationRow, {
                        entityId: item.id,
                        index,
                      })}
                    >
                      <td {...testIdProps(TestIds.configurationRowName)}>
                        {item.name}
                      </td>
                      <td {...testIdProps(TestIds.configurationRowVarCount)}>
                        {Object.keys(item.variables ?? {}).length}
                      </td>
                      <td>
                        {canManage && (
                          <div className="req-form" style={{ margin: 0 }}>
                            <button
                              type="button"
                              className="btn secondary"
                              onClick={() => void openEditConfig(item.id)}
                              disabled={busy}
                              {...testIdProps(TestIds.configurationRowEdit)}
                            >
                              {t('common.edit')}
                            </button>
                            <button
                              type="button"
                              className="btn secondary"
                              onClick={() => void onDeleteConfig(item)}
                              disabled={busy}
                              {...testIdProps(TestIds.configurationRowDelete)}
                            >
                              {t('common.delete')}
                            </button>
                          </div>
                        )}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
          </div>
        </div>
      )}

      <Dialog
        open={groupDialogOpen}
        title={
          editingGroupId
            ? t('configurations.editGroupTitle')
            : t('configurations.createGroupTitle')
        }
        onClose={closeGroupDialog}
        asForm
        onSubmit={() => void onSubmitGroup()}
        panelTestId={TestIds.configurationsGroupDialogPanel}
        footer={
          <>
            <button
              type="button"
              className="btn secondary"
              onClick={closeGroupDialog}
              disabled={busy}
              {...testIdProps(TestIds.configurationsGroupDialogCancel)}
            >
              {t('common.cancel')}
            </button>
            <button
              type="submit"
              className="btn"
              disabled={busy || !groupName.trim()}
              {...testIdProps(TestIds.configurationsGroupDialogSubmit)}
            >
              {editingGroupId
                ? t('common.save')
                : t('configurations.createGroup')}
            </button>
          </>
        }
      >
        <div className="field">
          <label htmlFor={groupNameId}>{t('configurations.groupName')}</label>
          <input
            id={groupNameId}
            value={groupName}
            onChange={(e) => setGroupName(e.target.value)}
            {...testIdProps(TestIds.configurationsGroupDialogName)}
          />
        </div>
        <div className="field">
          <label htmlFor={groupDescId}>
            {t('configurations.groupDescription')}
          </label>
          <textarea
            id={groupDescId}
            className="area"
            rows={2}
            value={groupDescription}
            onChange={(e) => setGroupDescription(e.target.value)}
            {...testIdProps(TestIds.configurationsGroupDialogDescription)}
          />
        </div>
        {groupDialogError && (
          <p
            className="error"
            style={{ marginTop: '0.75rem' }}
            {...testIdProps(TestIds.configurationsGroupDialogError)}
          >
            {groupDialogError}
          </p>
        )}
      </Dialog>

      <Dialog
        open={configDialogOpen}
        title={
          editingConfigId
            ? t('configurations.editTitle')
            : t('configurations.createTitle')
        }
        onClose={closeConfigDialog}
        asForm
        onSubmit={() => void onSubmitConfig()}
        panelTestId={TestIds.configurationsDialogPanel}
        footer={
          <>
            <button
              type="button"
              className="btn secondary"
              onClick={closeConfigDialog}
              disabled={busy}
              {...testIdProps(TestIds.configurationsDialogCancel)}
            >
              {t('common.cancel')}
            </button>
            <button
              type="submit"
              className="btn"
              disabled={busy || !configName.trim()}
              {...testIdProps(TestIds.configurationsDialogSubmit)}
            >
              {editingConfigId ? t('common.save') : t('configurations.create')}
            </button>
          </>
        }
      >
        <div className="field">
          <label htmlFor={configNameId}>{t('configurations.name')}</label>
          <input
            id={configNameId}
            value={configName}
            onChange={(e) => setConfigName(e.target.value)}
            {...testIdProps(TestIds.configurationsDialogName)}
          />
        </div>
        <div className="field">
          <label htmlFor={configDescId}>
            {t('configurations.description')}
          </label>
          <textarea
            id={configDescId}
            className="area"
            rows={2}
            value={configDescription}
            onChange={(e) => setConfigDescription(e.target.value)}
            {...testIdProps(TestIds.configurationsDialogDescription)}
          />
        </div>

        <div className="detail-header" style={{ marginTop: '0.75rem' }}>
          <h3 style={{ margin: 0, fontSize: '1rem' }}>
            {t('configurations.variables')}
          </h3>
          <button
            type="button"
            className="btn secondary"
            onClick={() => setVars((prev) => [...prev, emptyVar()])}
            {...testIdProps(TestIds.configurationsDialogAddVar)}
          >
            {t('configurations.addVariable')}
          </button>
        </div>
        <div className="steps" style={{ marginTop: '0.5rem' }}>
          {vars.map((row, idx) => (
            <div
              className="step"
              key={row.key}
              {...listItemProps(TestIds.configurationsDialogVar, {
                entityId: row.key,
                index: idx,
              })}
            >
              <div className="step-num">{idx + 1}</div>
              <div style={{ display: 'grid', gap: '0.5rem', width: '100%' }}>
                <div>
                  <div className="muted" style={{ fontSize: '0.78rem' }}>
                    {t('configurations.varKey')}
                  </div>
                  <input
                    value={row.name}
                    onChange={(e) => {
                      const next = [...vars]
                      next[idx] = { ...row, name: e.target.value }
                      setVars(next)
                    }}
                    {...testIdProps(TestIds.configurationsDialogVarKey)}
                  />
                </div>
                <div>
                  <div className="muted" style={{ fontSize: '0.78rem' }}>
                    {t('configurations.varValue')}
                  </div>
                  <input
                    value={row.value}
                    onChange={(e) => {
                      const next = [...vars]
                      next[idx] = { ...row, value: e.target.value }
                      setVars(next)
                    }}
                    {...testIdProps(TestIds.configurationsDialogVarValue)}
                  />
                </div>
                {vars.length > 1 && (
                  <button
                    type="button"
                    className="btn secondary"
                    onClick={() =>
                      setVars((prev) => prev.filter((_, i) => i !== idx))
                    }
                    {...testIdProps(TestIds.configurationsDialogVarRemove)}
                  >
                    {t('common.delete')}
                  </button>
                )}
              </div>
            </div>
          ))}
        </div>

        {configDialogError && (
          <p
            className="error"
            style={{ marginTop: '0.75rem' }}
            {...testIdProps(TestIds.configurationsDialogError)}
          >
            {configDialogError}
          </p>
        )}
      </Dialog>

      {confirmDialog}
    </div>
  )
}
