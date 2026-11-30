import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { RequirementsPage } from '../pages/RequirementsPage'

test.describe.configure({ mode: 'serial' })

let projectKey = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('RQF')
  await createProject(request, admin.token, {
    key: projectKey,
    name: `Req folders ${projectKey}`,
  })
})

async function selectProject(page: import('@playwright/test').Page) {
  const select = page.getByTestId(TestIds.headerProjectSelect)
  await expect
    .poll(async () => select.locator('option').count())
    .toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
}

test(
  'requirement folder tree create rename filter delete',
  {
    tag: ['@VQA-375', '@VUE-241'],
    annotation: [
      { type: 'vulyk', description: 'VQA-375' },
      { type: 'vulyk', description: 'VUE-241' },
    ],
  },
  async ({ page }) => {
    await loginAsAdmin(page)
    await selectProject(page)

    const reqs = new RequirementsPage(page)
    await reqs.open()
    await expect(page.getByTestId(TestIds.reqFolderTree)).toBeVisible()

    const folderName = `folder-${projectKey}`
    const renamed = `renamed-${projectKey}`
    await reqs.createFolder(folderName)
    await reqs.renameFolder(folderName, renamed)
    await reqs.selectFolder(renamed)

    const title = `REQ in folder ${projectKey}`
    await reqs.createRequirement(title)
    await expect(
      page.getByTestId(TestIds.requirementRow).filter({ hasText: title }),
    ).toBeVisible()

    await page.getByTestId(TestIds.reqFolderUnfiled).click()
    await expect(
      page.getByTestId(TestIds.requirementRow).filter({ hasText: title }),
    ).toHaveCount(0)

    await reqs.selectFolder(renamed)
    await expect(
      page.getByTestId(TestIds.requirementRow).filter({ hasText: title }),
    ).toBeVisible()

    // Move requirement out via delete folder → move_to_parent (unfiled).
    await reqs.folderByName(renamed).getByTestId(TestIds.reqFolderNodeDelete).click()
    const dialog = page.getByTestId(TestIds.folderDeleteDialogPanel)
    await expect(dialog).toBeVisible()
    await dialog.getByTestId(TestIds.folderDeleteDialogMoveOption).check()
    await dialog.getByTestId(TestIds.folderDeleteDialogConfirm).click()
    await expect(reqs.folderByName(renamed)).toHaveCount(0, { timeout: 20_000 })

    await page.getByTestId(TestIds.reqFolderUnfiled).click()
    await expect(
      page.getByTestId(TestIds.requirementRow).filter({ hasText: title }),
    ).toBeVisible()
  },
)
