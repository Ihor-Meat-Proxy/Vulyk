import { expect, test, type Page } from '@playwright/test'
import {
  ensureAdminSession,
  loginAsAdmin,
  logout,
} from '../fixtures/auth'
import { SettingsPage } from '../pages/SettingsPage'
import { TestIds } from '../../frontend/src/testing/testIds'

const PASSKEY_NAME = 'E2E Passkey'

/** Chromium virtual authenticator (CDP WebAuthn) for register + assert. */
async function enableVirtualAuthenticator(page: Page): Promise<void> {
  const client = await page.context().newCDPSession(page)
  await client.send('WebAuthn.enable')
  // Chrome allows one internal authenticator per environment.
  const existing = (await client.send('WebAuthn.getAuthenticators')) as {
    authenticators?: { authenticatorId: string }[]
  }
  for (const a of existing.authenticators ?? []) {
    await client.send('WebAuthn.removeVirtualAuthenticator', {
      authenticatorId: a.authenticatorId,
    })
  }
  await client.send('WebAuthn.addVirtualAuthenticator', {
    options: {
      protocol: 'ctap2',
      transport: 'internal',
      hasResidentKey: true,
      hasUserVerification: true,
      isUserVerified: true,
      automaticPresenceSimulation: true,
    },
  })
}

test.describe.configure({ mode: 'serial' })

test.beforeAll(async ({ request }) => {
  await ensureAdminSession(request)
})

test('register passkey then sign in with virtual authenticator', {
  tag: ['@VQA-390', '@VUE-256'],
  annotation: [
    { type: 'vulyk', description: 'VQA-390' },
    { type: 'vulyk', description: 'VUE-256' },
  ],
}, async ({ page }) => {
  await loginAsAdmin(page)
  // CDP WebAuthn after navigation so the session attaches to the app origin.
  await enableVirtualAuthenticator(page)

  const settings = new SettingsPage(page)
  await settings.open()
  await expect(
    page.getByTestId(TestIds.settingsPasskeysSection),
  ).toBeVisible({ timeout: 15_000 })

  await page.getByTestId(TestIds.settingsPasskeyRegisterButton).click()
  const nameInput = page.getByTestId(TestIds.settingsPasskeyNameInput)
  await expect(nameInput).toBeVisible({ timeout: 15_000 })
  await nameInput.fill(PASSKEY_NAME)
  await page.getByTestId(TestIds.promptDialogConfirm).click()
  await expect(
    page.getByTestId(TestIds.settingsPasskeyRow).or(
      page.getByTestId(TestIds.settingsPasskeysError),
    ),
  ).toBeVisible({ timeout: 30_000 })
  await expect(
    page.getByTestId(TestIds.settingsPasskeysError),
  ).toHaveCount(0)
  await expect(page.getByTestId(TestIds.settingsPasskeyName)).toHaveText(
    PASSKEY_NAME,
  )

  await logout(page)
  // Reuse the same virtual authenticator (holds the resident key from register).
  await expect(page.getByTestId(TestIds.loginPasskeyButton)).toBeVisible({
    timeout: 15_000,
  })
  await page.getByTestId(TestIds.loginPasskeyButton).click()
  await expect(page.getByTestId(TestIds.appShell)).toBeVisible({
    timeout: 60_000,
  })
})
