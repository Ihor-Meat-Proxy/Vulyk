import { useCallback, useEffect, useState } from 'react'
import { useNavigate, useParams } from 'react-router-dom'
import {
  api,
  type AutomatedSuite,
  type ExecutionsTreeNode,
  type IterationDashboard as Dashboard,
  type Milestone,
  type UpdateIteration,
} from '../api'
import { AutomatedSuitesTable } from '../components/AutomatedSuitesTable'
import { DocsLink } from '../components/DocsLink'
import { ExecutionsTree } from '../components/ExecutionsTree'
import { IterationDashboard } from '../components/IterationDashboard'
import { RunDetailsDrawer } from '../components/RunDetailsDrawer'
import { useProjectPermissions } from '../hooks/useProjectPermissions'
import { useI18n } from '../i18n'
import { isEntityUuid, iterationPath, iterationRef } from '../lib/runUrls'
import { TestIds, testIdProps } from '../testing'

type Props = {
  projectId: string | null
}

export function ExecutionsPage({ projectId }: Props) {
  const { t } = useI18n()
  const navigate = useNavigate()
  const { iterationId: routeIterationId } = useParams()
  const { can } = useProjectPermissions(projectId)
  const canManage = can('manage_plans')
  const canDelete = can('execute_runs')
  const canRerun = can('trigger_ci')

  const [tree, setTree] = useState<ExecutionsTreeNode[]>([])
  const [milestones, setMilestones] = useState<Milestone[]>([])
  const [dashboard, setDashboard] = useState<Dashboard | null>(null)
  const [selectedId, setSelectedId] = useState<string | null>(
    routeIterationId ?? null,
  )
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [drawerSuite, setDrawerSuite] = useState<AutomatedSuite | null>(null)
  const [suitesRefresh, setSuitesRefresh] = useState(0)

  const refreshTree = useCallback(async () => {
    if (!projectId) {
      setTree([])
      setMilestones([])
      return
    }
    const [nodes, milestoneList] = await Promise.all([
      api.executionsTree(projectId),
      api.listMilestones(projectId),
    ])
    setTree(nodes)
    setMilestones(milestoneList)
  }, [projectId])

  useEffect(() => {
    if (!projectId) return
    let cancelled = false
    setLoading(true)
    refreshTree()
      .then(() => {
        if (!cancelled) setError(null)
      })
      .catch((err: Error) => {
        if (!cancelled) setError(err.message)
      })
      .finally(() => {
        if (!cancelled) setLoading(false)
      })
    return () => {
      cancelled = true
    }
  }, [projectId, refreshTree])

  useEffect(() => {
    setSelectedId(routeIterationId ?? null)
  }, [routeIterationId])

  useEffect(() => {
    if (!projectId || !selectedId) {
      setDashboard(null)
      return
    }
    let cancelled = false
    api
      .iterationDashboard(projectId, selectedId)
      .then((data) => {
        if (!cancelled) {
          setDashboard(data)
          setError(null)
          if (
            isEntityUuid(selectedId) &&
            data.iteration.display_id &&
            iterationRef(data.iteration) !== selectedId
          ) {
            navigate(iterationPath(data.iteration), { replace: true })
          }
        }
      })
      .catch((err: Error) => {
        if (!cancelled) {
          setDashboard(null)
          setError(err.message)
        }
      })
    return () => {
      cancelled = true
    }
  }, [projectId, selectedId, suitesRefresh, navigate])

  const selectIteration = (id: string) => {
    setSelectedId(id)
    navigate(`/executions/iterations/${encodeURIComponent(id)}`)
  }

  const createCampaign = async (values: {
    name: string
    description: string
    milestone_id?: string | null
  }) => {
    if (!projectId) return
    await api.createCampaign(projectId, {
      name: values.name,
      description: values.description || undefined,
      milestone_id: values.milestone_id || undefined,
    })
    await refreshTree()
  }

  const createIteration = async (
    campaignId: string,
    values: {
      name: string
      description: string
      cadence?: string
      mode?: string
    },
  ) => {
    if (!projectId) return
    try {
      const iteration = await api.createIteration(projectId, campaignId, {
        name: values.name,
        description: values.description || undefined,
        cadence: values.cadence ?? 'manual',
        mode: values.mode ?? 'automated',
      })
      await refreshTree()
      selectIteration(iteration.display_id || iteration.id)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const saveSchedule = async (body: UpdateIteration) => {
    if (!projectId || !selectedId) return
    await api.updateIteration(projectId, selectedId, body)
    const data = await api.iterationDashboard(projectId, selectedId)
    setDashboard(data)
  }

  if (!projectId) {
    return (
      <div className="empty" {...testIdProps(TestIds.executionsPage)}>
        <h1 {...testIdProps(TestIds.pageHeading)}>{t('executions.title')}</h1>
        <p className="muted">{t('executions.selectProject')}</p>
      </div>
    )
  }

  return (
    <div className="executions-page" {...testIdProps(TestIds.executionsPage)}>
      <header className="executions-page-header">
        <h1 style={{ margin: 0 }} {...testIdProps(TestIds.pageHeading)}>
          {t('executions.title')}
        </h1>
        <p className="muted" style={{ margin: '0.25rem 0 0' }}>
          {t('executions.subtitle')}{' '}
          <DocsLink to="/docs/runs" testIdSuffix="executions" />
        </p>
      </header>

      {error ? (
        <p className="error" {...testIdProps(TestIds.executionsError)}>
          {error}
        </p>
      ) : null}
      {loading && tree.length === 0 ? (
        <p className="muted" {...testIdProps(TestIds.executionsLoading)}>
          {t('common.loading')}
        </p>
      ) : null}

      <div className="executions-layout">
        <ExecutionsTree
          nodes={tree}
          selectedIterationId={selectedId}
          onSelectIteration={selectIteration}
          canManage={canManage}
          milestones={milestones}
          onCreateCampaign={createCampaign}
          onCreateIteration={createIteration}
        />

        <div className="executions-content">
          {!selectedId || !dashboard ? (
            <div
              className="panel empty"
              {...testIdProps(TestIds.executionsEmpty)}
            >
              {t('executions.selectIteration')}
            </div>
          ) : (
            <>
              <IterationDashboard
                dashboard={dashboard}
                canEdit={canManage}
                onSaveSchedule={saveSchedule}
              />
              <AutomatedSuitesTable
                projectId={projectId}
                iterationId={selectedId}
                canDelete={canDelete}
                canRerun={canRerun}
                refreshKey={suitesRefresh}
                onOpenDetails={(suite) => setDrawerSuite(suite)}
              />
            </>
          )}
        </div>
      </div>

      <RunDetailsDrawer
        projectId={projectId}
        suite={drawerSuite}
        open={Boolean(drawerSuite)}
        onClose={() => {
          setDrawerSuite(null)
          setSuitesRefresh((n) => n + 1)
        }}
      />
    </div>
  )
}
