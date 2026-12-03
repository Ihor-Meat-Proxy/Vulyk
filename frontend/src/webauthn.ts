/**
 * Minimal WebAuthn JSON ↔ ArrayBuffer helpers (Part of #458).
 * No npm dependency — matches webauthn-rs base64url JSON on the wire.
 */

export function bufferToBase64url(data: BufferSource): string {
  const bytes =
    data instanceof ArrayBuffer
      ? new Uint8Array(data)
      : new Uint8Array(data.buffer, data.byteOffset, data.byteLength)
  let binary = ''
  for (let i = 0; i < bytes.length; i++) {
    binary += String.fromCharCode(bytes[i]!)
  }
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '')
}

export function base64urlToBuffer(value: string): ArrayBuffer {
  const padded = value.replace(/-/g, '+').replace(/_/g, '/')
  const pad =
    padded.length % 4 === 0 ? '' : '='.repeat(4 - (padded.length % 4))
  const binary = atob(padded + pad)
  const bytes = new Uint8Array(binary.length)
  for (let i = 0; i < binary.length; i++) {
    bytes[i] = binary.charCodeAt(i)
  }
  return bytes.buffer
}

function cloneJson<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T
}

function decodeCredentialDescriptors(list: unknown): void {
  if (!Array.isArray(list)) return
  for (const item of list) {
    if (
      item &&
      typeof item === 'object' &&
      typeof (item as { id?: unknown }).id === 'string'
    ) {
      ;(item as { id: ArrayBuffer }).id = base64urlToBuffer(
        (item as { id: string }).id,
      )
    }
  }
}

/** Server `CreationChallengeResponse` / `{ publicKey }` → browser create() options. */
export function creationOptionsFromServer(
  options: unknown,
): CredentialCreationOptions {
  const cloned = cloneJson(options) as CredentialCreationOptions & {
    publicKey?: Record<string, unknown>
  }
  const pk = cloned.publicKey
  if (!pk || typeof pk !== 'object') {
    throw new Error('missing publicKey in creation options')
  }
  if (typeof pk.challenge === 'string') {
    pk.challenge = base64urlToBuffer(pk.challenge)
  }
  const user = pk.user as unknown as Record<string, unknown> | undefined
  if (user && typeof user.id === 'string') {
    user.id = base64urlToBuffer(user.id)
  }
  decodeCredentialDescriptors(pk.excludeCredentials)
  return cloned
}

/** Server `RequestChallengeResponse` / `{ publicKey, mediation? }` → get() options. */
export function requestOptionsFromServer(
  options: unknown,
): CredentialRequestOptions {
  const cloned = cloneJson(options) as CredentialRequestOptions & {
    publicKey?: Record<string, unknown>
  }
  const pk = cloned.publicKey
  if (!pk || typeof pk !== 'object') {
    throw new Error('missing publicKey in request options')
  }
  if (typeof pk.challenge === 'string') {
    pk.challenge = base64urlToBuffer(pk.challenge)
  }
  decodeCredentialDescriptors(pk.allowCredentials)
  return cloned
}

/** Browser PublicKeyCredential → JSON the server expects (base64url fields). */
export function credentialToJson(
  credential: PublicKeyCredential,
): Record<string, unknown> {
  const withToJson = credential as PublicKeyCredential & {
    toJSON?: () => Record<string, unknown>
  }
  if (typeof withToJson.toJSON === 'function') {
    return withToJson.toJSON()
  }

  const response = credential.response
  if (response instanceof AuthenticatorAttestationResponse) {
    const transports =
      typeof response.getTransports === 'function'
        ? response.getTransports()
        : undefined
    return {
      id: credential.id,
      rawId: bufferToBase64url(credential.rawId),
      type: credential.type,
      authenticatorAttachment: credential.authenticatorAttachment ?? undefined,
      clientExtensionResults: credential.getClientExtensionResults(),
      response: {
        clientDataJSON: bufferToBase64url(response.clientDataJSON),
        attestationObject: bufferToBase64url(response.attestationObject),
        ...(transports && transports.length > 0 ? { transports } : {}),
      },
    }
  }

  const assertion = response as AuthenticatorAssertionResponse
  return {
    id: credential.id,
    rawId: bufferToBase64url(credential.rawId),
    type: credential.type,
    authenticatorAttachment: credential.authenticatorAttachment ?? undefined,
    clientExtensionResults: credential.getClientExtensionResults(),
    response: {
      clientDataJSON: bufferToBase64url(assertion.clientDataJSON),
      authenticatorData: bufferToBase64url(assertion.authenticatorData),
      signature: bufferToBase64url(assertion.signature),
      userHandle: assertion.userHandle
        ? bufferToBase64url(assertion.userHandle)
        : null,
    },
  }
}

export function isWebAuthnSupported(): boolean {
  return (
    typeof window !== 'undefined' &&
    typeof window.PublicKeyCredential !== 'undefined' &&
    typeof navigator.credentials?.create === 'function' &&
    typeof navigator.credentials?.get === 'function'
  )
}

export async function isConditionalMediationAvailable(): Promise<boolean> {
  if (!isWebAuthnSupported()) return false
  const pk = window.PublicKeyCredential as typeof PublicKeyCredential & {
    isConditionalMediationAvailable?: () => Promise<boolean>
  }
  if (typeof pk.isConditionalMediationAvailable !== 'function') return false
  try {
    return await pk.isConditionalMediationAvailable()
  } catch {
    return false
  }
}

/** User cancelled the ceremony or conditional UI was aborted. */
export function isWebAuthnCancel(err: unknown): boolean {
  if (err instanceof DOMException) {
    return err.name === 'NotAllowedError' || err.name === 'AbortError'
  }
  if (err instanceof Error) {
    return err.name === 'NotAllowedError' || err.name === 'AbortError'
  }
  return false
}
