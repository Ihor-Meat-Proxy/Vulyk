/**
 * #594 — symbol-only Executions tree buttons need accessible names.
 */
import AxeBuilder from '@axe-core/playwright'
import { expect, test, type Page } from '@playwright/test'
import { TestIds, childTestId } from '../../frontend/src/testing/testIds'
import { createProject, apiJson } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { ExecutionsPage } from '../pages/ExecutionsPage'

async function selectProject(page: Page, projectKey: string) {
  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
}

test('Executions tree symbol buttons have accessible names', {
  tag: ['@VQA-419', '@VUE-285'],
  annotation: [
    { type: 'vulyk', description: 'VQA-419' },
    { type: 'vulyk', description: 'VUE-285' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('EXBTN')
  const campaignName = `Campaign ${key}`
  const project = await createProject(request, admin.token, {
    key,
    name: `Executions a11y ${key}`,
  })
  await apiJson(request, 'POST', `/api/v1/projects/${project.id}/campaigns`, {
    token: admin.token,
    data: { name: campaignName },
  })

  await loginAsAdmin(page)
  await selectProject(page, key)

  const executions = new ExecutionsPage(page)
  await executions.open()

  const tree = page.getByTestId(TestIds.executionsTree)
  await expect(tree).toBeVisible({ timeout: 20_000 })

  const campaignNode = tree
    .getByTestId(TestIds.executionNode)
    .filter({ hasText: campaignName })
    .first()
  await expect(campaignNode).toBeVisible()

  const toggle = campaignNode.getByTestId(
    childTestId(TestIds.executionNode, 'toggle'),
  )
  const addIteration = campaignNode.getByTestId(
    childTestId(TestIds.executionNode, 'add-iteration'),
  )

  await expect(toggle).toHaveAttribute('aria-expanded', 'true')
  await expect(toggle).toHaveAttribute(
    'aria-label',
    /Collapse campaign|Згорнути кампанію|Réduire la campagne|Contraer campaña|einklappen/i,
  )
  expect(await toggle.getAttribute('aria-label')).toContain(campaignName)

  await expect(addIteration).toHaveAttribute(
    'aria-label',
    /Add iteration to|Додати ітерацію до|Ajouter une itération à|Añadir iteración a|hinzufügen/i,
  )
  expect(await addIteration.getAttribute('aria-label')).toContain(campaignName)

  await toggle.click()
  await expect(toggle).toHaveAttribute('aria-expanded', 'false')
  await expect(toggle).toHaveAttribute(
    'aria-label',
    /Expand campaign|Розгорнути кампанію|Développer la campagne|Expandir campaña|ausklappen/i,
  )
  expect(await toggle.getAttribute('aria-label')).toContain(campaignName)

  const axe = await new AxeBuilder({ page })
    .include(`[data-testid="${TestIds.executionsTree}"]`)
    .withTags(['wcag2a', 'wcag2aa'])
    .disableRules(['color-contrast'])
    .analyze()
  const buttonName = axe.violations.filter((v) => v.id === 'button-name')
  expect(
    buttonName,
    `axe button-name on executions tree: ${JSON.stringify(
      buttonName.map((v) => ({
        id: v.id,
        nodes: v.nodes.map((n) => n.html),
      })),
    )}`,
  ).toEqual([])
})
