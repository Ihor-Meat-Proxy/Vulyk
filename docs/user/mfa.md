# Authenticator MFA (TOTP)

Optional second factor for **password** accounts. MFA works **alongside** passkeys —
you can use both. SSO (OIDC/SAML) accounts rely on the IdP instead of Vulyk TOTP.

## Enroll

1. Sign in with email and password.
2. Open the gear menu → **Settings**.
3. Under **Authenticator app (TOTP)**, choose **Set up authenticator**.
4. Enter the secret (or open the otpauth URL) in your authenticator app.
5. Confirm with a 6-digit code.
6. **Save the recovery codes** shown once. Store them offline.

## Sign in

After password login, when MFA is enabled the API returns **202** and the UI asks for
an authenticator code **or** a recovery code. Each recovery code works once.

## Regenerate recovery codes

In **Settings**, enter your password and a current authenticator (or remaining
recovery) code, then **Regenerate recovery codes**. Old codes stop working immediately;
save the new list.

## Disable

Same password + authenticator/recovery code fields, then **Disable MFA**.

## Related

- [Passkeys](passkeys.md) — WebAuthn, independent of TOTP
- [SSO setup](../guides/sso.md) — OIDC and SAML SP
- [Auth & RBAC](../auth-and-rbac.md)
