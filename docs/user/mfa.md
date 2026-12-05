# Authenticator MFA (TOTP)

Optional second factor for **password** accounts: a time-based one-time password
(TOTP) from an authenticator app, plus one-time recovery codes. MFA is
**additive** to [passkeys](passkeys.md) and SSO — it does not replace them.

API/CI tokens (`vulyk_at_…`) are **not** gated by MFA enrollment.

## Enroll

1. Sign in with email and password.
2. Open the gear menu → **Settings**.
3. Under **Authenticator app**, start setup, scan the QR code (or enter the
   secret), then confirm with a 6-digit code.
4. Save the **recovery codes** shown once. Store them offline; each code works
   only once.

To disable MFA later, use the same Settings section (password + a current code
or unused recovery code).

## Sign in with MFA

After a successful password check, Vulyk asks for a TOTP code (or a recovery
code). Enter it to finish login. Wrong or reused codes are rejected.

## Regenerate recovery codes

In **Settings**, enter your password and a current authenticator (or remaining
recovery) code, then **Regenerate recovery codes**. Old codes stop working
immediately; save the new list.

## Required by role (admins)

System admins can require MFA for selected roles under **Admin → Settings**:

- **System admin**
- Any project role (Admin, Test Architect, …)

Users who match a required role and have not enrolled TOTP can only reach MFA
setup (and logout) until they confirm a code. Clear the role checkboxes to turn
enforcement off (empty list = off).

## Recovery codes

Treat recovery codes like passwords. If you lose the authenticator and the
codes, ask a system admin to reset your password / MFA, or sign in via SSO or a
registered [passkey](passkeys.md) when those are available for your account.

Related: [Passkeys](passkeys.md), [Admin](admin.md), [SSO guide](../guides/sso.md),
[Authentication & RBAC](../auth-and-rbac.md).
