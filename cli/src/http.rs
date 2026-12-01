//! Blocking HTTP helpers for the Vulyk CLI.

use std::time::Duration;

use anyhow::{bail, Context, Result};
use serde_json::Value;

pub struct HttpClient {
    base: String,
    token: Option<String>,
    inner: reqwest::blocking::Client,
}

impl HttpClient {
    pub fn new(base: &str, token: Option<&str>) -> Result<Self> {
        Ok(Self {
            base: base.trim_end_matches('/').to_string(),
            token: token.map(|s| s.to_string()),
            inner: reqwest::blocking::Client::builder()
                .timeout(Duration::from_secs(120))
                .build()?,
        })
    }

    pub fn get_json(&self, path: &str) -> Result<Value> {
        self.request_json(reqwest::Method::GET, path, None)
            .and_then(|v| v.context("expected JSON body"))
    }

    pub fn get_json_query(&self, path: &str, query: &[(&str, String)]) -> Result<Value> {
        let mut req = self.inner.get(format!("{}{path}", self.base));
        if !query.is_empty() {
            req = req.query(query);
        }
        if let Some(ref t) = self.token {
            req = req.bearer_auth(t);
        }
        let res = req.send().context("HTTP GET")?;
        Self::decode_json_response("GET", path, res).and_then(|v| v.context("expected JSON body"))
    }

    pub fn post_json(&self, path: &str, body: &Value) -> Result<Value> {
        self.request_json(reqwest::Method::POST, path, Some(body))
            .and_then(|v| v.context("expected JSON body"))
    }

    pub fn put_json(&self, path: &str, body: &Value) -> Result<Value> {
        self.request_json(reqwest::Method::PUT, path, Some(body))
            .and_then(|v| v.context("expected JSON body"))
    }

    /// DELETE that tolerates empty (204) bodies.
    pub fn delete(&self, path: &str) -> Result<Option<Value>> {
        self.request_json(reqwest::Method::DELETE, path, None)
    }

    pub fn download_query(&self, path: &str, query: &[(&str, String)]) -> Result<Vec<u8>> {
        let mut req = self.inner.get(format!("{}{path}", self.base));
        if !query.is_empty() {
            req = req.query(query);
        }
        if let Some(ref t) = self.token {
            req = req.bearer_auth(t);
        }
        let res = req.send().context("HTTP GET (download)")?;
        let status = res.status();
        if !status.is_success() {
            let text = res.text().unwrap_or_default();
            bail!("GET {path} failed ({status}): {text}");
        }
        Ok(res.bytes().context("read download body")?.to_vec())
    }

    pub fn post_download(&self, path: &str, body: &Value) -> Result<Vec<u8>> {
        let mut req = self.inner.post(format!("{}{path}", self.base)).json(body);
        if let Some(ref t) = self.token {
            req = req.bearer_auth(t);
        }
        let res = req.send().context("HTTP POST (download)")?;
        let status = res.status();
        if !status.is_success() {
            let text = res.text().unwrap_or_default();
            bail!("POST {path} failed ({status}): {text}");
        }
        Ok(res.bytes().context("read download body")?.to_vec())
    }

    fn request_json(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Option<Value>> {
        let mut req = self
            .inner
            .request(method.clone(), format!("{}{path}", self.base));
        if let Some(b) = body {
            req = req.json(b);
        }
        if let Some(ref t) = self.token {
            req = req.bearer_auth(t);
        }
        let res = req.send().with_context(|| format!("HTTP {method}"))?;
        Self::decode_json_response(method.as_str(), path, res)
    }

    fn decode_json_response(
        method: &str,
        path: &str,
        res: reqwest::blocking::Response,
    ) -> Result<Option<Value>> {
        let status = res.status();
        let text = res.text().unwrap_or_default();
        if !status.is_success() {
            bail!("{method} {path} failed ({status}): {text}");
        }
        if text.trim().is_empty() {
            return Ok(None);
        }
        let value =
            serde_json::from_str(&text).with_context(|| format!("decode {method} {path}"))?;
        Ok(Some(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_strips_trailing_slash() {
        let c = HttpClient::new("http://127.0.0.1:8080/", None).unwrap();
        assert_eq!(c.base, "http://127.0.0.1:8080");
    }
}
