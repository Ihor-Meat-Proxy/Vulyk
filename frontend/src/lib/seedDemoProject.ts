import { api } from '../api'

/** Labels used when auto-seeding the first empty workspace. */
export type DemoSeedLabels = {
  projectName: string
  projectDescription: string
  suiteName: string
  caseTitle: string
  caseDescription: string
  stepAction: string
  stepExpected: string
}

/**
 * Create the starter project + suite + case via the CSRF-aware API client.
 * Cookie-only SSO sessions have no bearer token; raw fetch without
 * `X-Vulyk-Csrf` would be rejected after the OAuth callback.
 */
export async function seedDemoProject(labels: DemoSeedLabels): Promise<void> {
  const demo = await api.createProject({
    name: labels.projectName,
    description: labels.projectDescription,
  })
  const suite = await api.createSuite(demo.id, {
    name: labels.suiteName,
    sort_order: 0,
  })
  await api.createCase(demo.id, {
    title: labels.caseTitle,
    suite_id: suite.id,
    description: labels.caseDescription,
    priority: 'high',
    status: 'ready',
    tag_names: ['smoke'],
    steps: [
      {
        action: labels.stepAction,
        expected_result: labels.stepExpected,
      },
    ],
  })
}
