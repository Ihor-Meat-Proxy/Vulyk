/**
 * #598 — Runs JUnit results upload control has a visible label and accessible name.
 */
import AxeBuilder from '@axe-core/playwright'
import { expect, test, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'

const UPLOAD_NAME =
  /^(Upload JUnit XML results|Завантажити результати JUnit XML|Importer des résultats JUnit XML|Subir resultados JUnit XML|JUnit-XML-Ergebnisse hochladen)$/i

async function selectProject(page: Page, projectKey: string) {
  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
}

test('JUnit results upload control has visible label and accessible name', {
  tag: ['@VQA-425', '@VUE-291'],
  annotation: [
    { type: 'vulyk', description: 'VQA-425' },
    { type: 'vulyk', description: 'VUE-291' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('JUNIT')
  await createProject(request, admin.token, {
    key,
    name: `JUnit upload ${key}`,
  })
  await loginAsAdmin(page)
  await selectProject(page, key)
  await page.goto('/runs')
  await expect(page.getByTestId(TestIds.runsPage)).toBeVisible({
    timeout: 30_000,
  })

  const label = page.getByTestId(TestIds.runsUploadFileLabel)
  await expect(label).toBeVisible()
  await expect(label).toHaveText(UPLOAD_NAME)

  const fileInput = page.getByTestId(TestIds.runsUploadFileInput)
  await expect(fileInput).toHaveAccessibleName(UPLOAD_NAME)
  await expect(fileInput).toBeDisabled()

  const hint = page.getByTestId(TestIds.runsUploadDisabledHint)
  await expect(hint).toBeVisible()
  await expect(fileInput).toHaveAttribute(
    'aria-describedby',
    TestIds.runsUploadDisabledHint,
  )
  await expect(page.getByTestId(TestIds.runsUploadChooseButton)).toHaveAttribute(
    'aria-describedby',
    TestIds.runsUploadDisabledHint,
  )

  const axe = await new AxeBuilder({ page })
    .include(`[data-testid="${TestIds.runsUploadDropZone}"]`)
    .include(`[data-testid="${TestIds.runsUploadFileLabel}"]`)
    .withTags(['wcag2a', 'wcag2aa'])
    .disableRules(['color-contrast'])
    .analyze()
  const nameRules = axe.violations.filter((v) =>
    ['label', 'aria-input-field-name', 'button-name'].includes(v.id),
  )
  expect(
    nameRules,
    `axe name rules on JUnit upload: ${JSON.stringify(nameRules)}`,
  ).toEqual([])
})
