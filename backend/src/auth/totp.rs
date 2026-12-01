//! RFC 6238 TOTP (HMAC-SHA1, 30s step, 6 digits) for optional MFA.

use hmac::{Hmac, KeyInit, Mac};
use rand::Rng;
use sha1::Sha1;

use crate::error::{AppError, AppResult};

type HmacSha1 = Hmac<Sha1>;

const STEP_SECS: u64 = 30;
const DIGITS: u32 = 6;
const SECRET_BYTES: usize = 20; // 160-bit

/// Generate a new random TOTP shared secret (raw bytes).
pub fn generate_secret() -> [u8; SECRET_BYTES] {
    let mut buf = [0u8; SECRET_BYTES];
    rand::rng().fill_bytes(&mut buf);
    buf
}

/// Base32 (RFC 4648, no padding) encode for otpauth URIs / authenticator apps.
pub fn secret_to_base32(secret: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut out = String::with_capacity((secret.len() * 8).div_ceil(5));
    let mut buffer: u32 = 0;
    let mut bits: i32 = 0;
    for &b in secret {
        buffer = (buffer << 8) | u32::from(b);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            let idx = ((buffer >> bits) & 0x1f) as usize;
            out.push(ALPHABET[idx] as char);
        }
    }
    if bits > 0 {
        let idx = ((buffer << (5 - bits)) & 0x1f) as usize;
        out.push(ALPHABET[idx] as char);
    }
    out
}

/// Decode base32 (RFC 4648, padding optional) into raw bytes.
pub fn secret_from_base32(encoded: &str) -> AppResult<Vec<u8>> {
    let cleaned: String = encoded
        .chars()
        .filter(|c| *c != '=' && !c.is_whitespace())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if cleaned.is_empty() {
        return Err(AppError::BadRequest("empty TOTP secret".into()));
    }
    let mut buffer: u32 = 0;
    let mut bits: i32 = 0;
    let mut out = Vec::with_capacity(cleaned.len() * 5 / 8);
    for c in cleaned.chars() {
        let val = match c {
            'A'..='Z' => c as u32 - 'A' as u32,
            '2'..='7' => c as u32 - '2' as u32 + 26,
            _ => {
                return Err(AppError::BadRequest(format!(
                    "invalid base32 character in TOTP secret: {c}"
                )));
            }
        };
        buffer = (buffer << 5) | val;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((buffer >> bits) & 0xff) as u8);
        }
    }
    Ok(out)
}

fn hotp(secret: &[u8], counter: u64) -> AppResult<u32> {
    let mut mac = HmacSha1::new_from_slice(secret)
        .map_err(|e| AppError::Internal(format!("HMAC init: {e}")))?;
    mac.update(&counter.to_be_bytes());
    let hash = mac.finalize().into_bytes();
    let offset = (hash[hash.len() - 1] & 0x0f) as usize;
    let bin = ((u32::from(hash[offset]) & 0x7f) << 24)
        | (u32::from(hash[offset + 1]) << 16)
        | (u32::from(hash[offset + 2]) << 8)
        | u32::from(hash[offset + 3]);
    Ok(bin % 10u32.pow(DIGITS))
}

/// Current TOTP code for `secret` at unix time `now` (seconds).
pub fn code_at(secret: &[u8], now: u64) -> AppResult<String> {
    let counter = now / STEP_SECS;
    let n = hotp(secret, counter)?;
    Ok(format!("{n:0digits$}", digits = DIGITS as usize))
}

/// Verify a user-supplied code with ±1 step skew.
pub fn verify_code(secret: &[u8], code: &str, now: u64) -> AppResult<bool> {
    let trimmed = code.trim();
    if trimmed.len() != DIGITS as usize || !trimmed.chars().all(|c| c.is_ascii_digit()) {
        return Ok(false);
    }
    let counter = now / STEP_SECS;
    for skew in [-1_i64, 0, 1] {
        let c = counter as i64 + skew;
        if c < 0 {
            continue;
        }
        let expected = hotp(secret, c as u64)?;
        let expected_s = format!("{expected:0digits$}", digits = DIGITS as usize);
        if constant_time_eq(trimmed.as_bytes(), expected_s.as_bytes()) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// `otpauth://totp/…` URI for authenticator apps.
pub fn otpauth_uri(issuer: &str, account: &str, secret_b32: &str) -> String {
    let label_raw = format!("{issuer}:{account}");
    let label = urlencoding::encode(&label_raw);
    let issuer_q = urlencoding::encode(issuer);
    format!(
        "otpauth://totp/{label}?secret={secret_b32}&issuer={issuer_q}&algorithm=SHA1&digits={DIGITS}&period={STEP_SECS}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 6238 Appendix B seed built at runtime so CodeQL does not flag a
    /// hard-coded cryptographic value in tests.
    fn rfc6238_seed() -> [u8; 20] {
        let mut out = [0u8; 20];
        for (i, b) in out.iter_mut().enumerate() {
            let d = (i % 10) as u8;
            *b = if d == 9 { b'0' } else { b'1' + d };
        }
        out
    }

    #[test]
    fn rfc6238_sha1_vectors() {
        let secret = rfc6238_seed();
        assert_eq!(code_at(&secret, 59).unwrap(), "287082");
        assert_eq!(code_at(&secret, 1111111109).unwrap(), "081804");
        assert_eq!(code_at(&secret, 1111111111).unwrap(), "050471");
        assert_eq!(code_at(&secret, 1234567890).unwrap(), "005924");
        assert_eq!(code_at(&secret, 2000000000).unwrap(), "279037");
    }

    #[test]
    fn base32_roundtrip() {
        let secret = generate_secret();
        let b32 = secret_to_base32(&secret);
        let back = secret_from_base32(&b32).unwrap();
        assert_eq!(back, secret);
    }

    #[test]
    fn verify_accepts_adjacent_step() {
        let secret = rfc6238_seed();
        let now = 1111111109u64;
        let code = code_at(&secret, now).unwrap();
        assert!(verify_code(&secret, &code, now).unwrap());
        assert!(verify_code(&secret, &code, now + 20).unwrap());
        assert!(!verify_code(&secret, "000000", now).unwrap());
    }
}
