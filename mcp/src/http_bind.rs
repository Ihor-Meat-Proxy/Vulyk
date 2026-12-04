//! Guard MCP HTTP bind addresses (#431).

/// True when `bind` targets loopback (IPv4/IPv6/localhost).
pub fn is_loopback_bind(bind: &str) -> bool {
    let host = bind_host(bind);
    matches!(
        host.to_ascii_lowercase().as_str(),
        "127.0.0.1" | "localhost" | "::1" | "[::1]"
    )
}

fn bind_host(bind: &str) -> &str {
    let bind = bind.trim();
    if let Some(rest) = bind.strip_prefix('[') {
        // [2001:db8::1]:8090 or [::1]:8090
        if let Some(end) = rest.find(']') {
            // `end` is an index into `rest`; include the leading '[' on `bind`.
            return &bind[..=end + 1];
        }
        return bind;
    }
    bind.rsplit_once(':').map(|(host, _)| host).unwrap_or(bind)
}

/// Non-loopback binds require a non-empty inbound shared secret.
pub fn validate_http_bind(bind: &str, inbound_secret: Option<&str>) -> Result<(), String> {
    if is_loopback_bind(bind) {
        return Ok(());
    }
    let secret = inbound_secret.map(str::trim).unwrap_or("");
    if secret.is_empty() {
        return Err(format!(
            "refusing non-loopback MCP bind '{bind}' without VULYK_MCP_HTTP_SECRET \
             (set a shared inbound secret, or bind 127.0.0.1 / ::1)"
        ));
    }
    Ok(())
}

/// Constant-time-ish compare for inbound MCP HTTP secret headers.
pub fn inbound_secret_matches(expected: &str, provided: Option<&str>) -> bool {
    let expected = expected.trim().as_bytes();
    let provided = provided.map(str::trim).unwrap_or("").as_bytes();
    if expected.is_empty() || expected.len() != provided.len() {
        return false;
    }
    expected
        .iter()
        .zip(provided.iter())
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_hosts_are_detected() {
        assert!(is_loopback_bind("127.0.0.1:8090"));
        assert!(is_loopback_bind("localhost:8090"));
        assert!(is_loopback_bind("[::1]:8090"));
        assert!(!is_loopback_bind("0.0.0.0:8090"));
        assert!(!is_loopback_bind("192.168.1.10:8090"));
        assert!(!is_loopback_bind("[2001:db8::1]:8090"));
    }

    #[test]
    fn non_loopback_without_secret_is_rejected() {
        let err = validate_http_bind("0.0.0.0:8090", None).unwrap_err();
        assert!(err.contains("VULYK_MCP_HTTP_SECRET"), "{err}");
        assert!(validate_http_bind("0.0.0.0:8090", Some("")).is_err());
        assert!(validate_http_bind("0.0.0.0:8090", Some("s3cret")).is_ok());
        assert!(validate_http_bind("127.0.0.1:8090", None).is_ok());
    }

    #[test]
    fn secret_compare_rejects_mismatch() {
        assert!(inbound_secret_matches("abc", Some("abc")));
        assert!(!inbound_secret_matches("abc", Some("abd")));
        assert!(!inbound_secret_matches("abc", None));
        assert!(!inbound_secret_matches("", Some("")));
    }
}
