# Passkeys (WebAuthn)

Passwordless sign-in with a device passkey or security key. Passkeys work **alongside** your password, [TOTP MFA](mfa.md), and any SSO (OIDC/SAML) providers — they do not replace them.

Losing or deleting a passkey does **not** lock an admin out. You can still sign in with password or SSO, then register a new passkey under **Settings**.

## Register and manage

1. Sign in (password or SSO).
2. Open the gear menu → **Settings**.
3. In **Passkeys**, choose **Register passkey**, name it when prompted, and complete the browser / authenticator prompt.
4. Rename or delete passkeys from the same list.

On the login screen, use **Sign in with passkey** (or the browser’s passkey autofill when available).

## Proton Pass

Proton Pass can store and sync passkeys in the Proton account / browser extension where supported.

1. Install Proton Pass (extension or app) and unlock it.
2. In Vulyk **Settings → Passkeys**, start registration; when the browser asks where to save the passkey, choose Proton Pass.
3. On a later visit to the login page, choose **Sign in with passkey** (or accept the Proton Pass prompt).

Use the same Proton account on each device that should share the passkey. Keep a password (or SSO) as backup.

## Bitwarden

Bitwarden supports passkeys in the browser extension and mobile/desktop apps (version and vault settings must allow passkey use).

**Browser extension**

1. Unlock the Bitwarden extension on the same browser profile you use for Vulyk.
2. Register from **Settings → Passkeys**; select Bitwarden when the OS/browser authenticator picker appears.
3. At login, trigger **Sign in with passkey** or Bitwarden’s passkey offer for this site.

**Apps**

Mobile/desktop Bitwarden can complete ceremonies when the OS routes WebAuthn to the app (platform-dependent). If the app never appears, register again from a browser with the extension unlocked, or use a platform/security-key passkey instead.

## Apple passkeys (iCloud Keychain)

On Apple devices with iCloud Keychain and passkeys enabled:

1. Register from Safari (or another browser that uses the system authenticator) while signed into iCloud.
2. Approve with Face ID / Touch ID / device passcode.
3. The passkey syncs to other Apple devices on the same iCloud account.

**Hybrid / QR:** When signing in on a non-Apple browser, the site may offer to use a nearby iPhone/iPad via QR or Bluetooth. Scan/approve on the Apple device that holds the passkey. The browser origin must match your Vulyk URL (see [Self-hosted RP ID](#self-hosted-rp-id--origin)).

## YubiKey (USB / NFC)

Hardware security keys work when the browser supports WebAuthn and the key supports discoverable credentials (resident keys) for passwordless login without typing email first.

| Topic | Notes |
|-------|--------|
| USB / NFC | Plug in or tap when the browser prompts; confirm with the key’s touch if required. |
| Discoverable vs non-discoverable | Vulyk registers **resident** credentials so “Sign in with passkey” can work without a prior password. Older keys or slots without resident-key support may fail registration or only work in identified flows — try another key or a software passkey. |
| PIN / user verification | Vulyk requires user verification (UV). Set a FIDO2 PIN on the YubiKey if the browser asks; complete UV on each sign-in. |

You can register more than one passkey (for example a YubiKey plus a phone passkey).

## Self-hosted RP ID / origin

WebAuthn binds credentials to a **relying party ID** (hostname) and an **expected origin** (scheme + host + port).

Defaults come from `VULYK_BASE_URL`:

- RP ID = host of that URL (`localhost` for loopback addresses)
- Origin = origin of that URL
- RP name = `VULYK_INSTANCE_NAME` (or `Vulyk`)

Optional overrides (only when the public host must differ from the browser URL, for example sharing passkeys across subdomains):

```bash
# VULYK_WEBAUTHN_RP_ID=example.com
# VULYK_WEBAUTHN_RP_ORIGIN=https://app.example.com
# VULYK_WEBAUTHN_RP_NAME=Vulyk
```

**Practical rules**

- Users must open Vulyk at the same origin the server expects (`VULYK_BASE_URL` / `VULYK_WEBAUTHN_RP_ORIGIN`). `http://127.0.0.1:8080` and `http://localhost:8080` are different origins.
- Changing RP ID after people have registered passkeys makes old credentials unusable for that RP; register again (password/SSO still work).
- Reverse proxies must preserve HTTPS and the public host so the browser origin matches the RP configuration.
