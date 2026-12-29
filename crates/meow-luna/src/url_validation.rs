//! Loopback URL validation for Local-Only Mode.
//!
//! Enforces that, when Local-Only Mode is enabled, only loopback hosts
//! (`localhost`, `127.0.0.1`, `::1`) may be contacted — checked before any
//! network call is attempted.

use url::Url;

/// Validate that a base URL points at a loopback host. Returns `Ok(())` when
/// the URL is a loopback address (or has no host), `Err` with a clear message
/// otherwise.
pub fn validate_loopback_url(base_url: &str) -> Result<(), String> {
    let Ok(url) = Url::parse(base_url) else {
        return Err(format!("invalid base URL: {base_url}"));
    };
    let host = match url.host_str() {
        Some(h) => h,
        None => return Ok(()),
    };
    // Note: the `url` crate returns IPv6 loopback with brackets (`[::1]`).
    let is_loopback = host == "localhost"
        || host == "127.0.0.1"
        || host == "::1"
        || host == "[::1]"
        || host.starts_with("127.");
    if is_loopback || url.scheme() == "file" {
        Ok(())
    } else {
        Err(format!(
            "Local-Only Mode blocks remote host `{host}`. Use a loopback endpoint (localhost, 127.0.0.1, ::1) or disable Local-Only Mode."
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_url_allows_localhost() {
        assert!(validate_loopback_url("http://localhost:11434").is_ok());
        assert!(validate_loopback_url("http://127.0.0.1:8080").is_ok());
        assert!(validate_loopback_url("http://[::1]:11434").is_ok());
        assert!(validate_loopback_url("http://127.0.0.1/").is_ok());
    }

    #[test]
    fn loopback_url_rejects_remote() {
        assert!(validate_loopback_url("https://api.openai.com/v1").is_err());
        assert!(validate_loopback_url("https://evil.localhost.example.com").is_err());
        assert!(validate_loopback_url("not-a-url").is_err());
    }
}
