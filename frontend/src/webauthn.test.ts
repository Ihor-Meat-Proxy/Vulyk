import { describe, expect, it } from 'vitest'
import { base64urlToBuffer, bufferToBase64url } from './webauthn'

describe('webauthn base64url', () => {
  it('round-trips bytes', () => {
    const raw = new Uint8Array([0, 1, 2, 250, 255, 10, 61])
    const encoded = bufferToBase64url(raw)
    expect(encoded).not.toMatch(/[+/=]/)
    const decoded = new Uint8Array(base64urlToBuffer(encoded))
    expect([...decoded]).toEqual([...raw])
  })

  it('decodes padded and unpadded input', () => {
    const encoded = bufferToBase64url(new TextEncoder().encode('hi'))
    const withPad = encoded + '='.repeat((4 - (encoded.length % 4)) % 4)
    expect(new TextDecoder().decode(base64urlToBuffer(encoded))).toBe('hi')
    expect(new TextDecoder().decode(base64urlToBuffer(withPad))).toBe('hi')
  })
})
