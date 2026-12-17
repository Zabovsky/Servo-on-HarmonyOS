/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Minimal blocking HTTP/1.1 JSON client for local AI daemons.
//!
//! Intentionally small: localhost (or explicitly allowed remote) GET/POST only.
//! Avoids pulling `ureq`/`reqwest` into the product layer for Phase 3.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

use url::Url;

use crate::error::AiError;

#[derive(Clone, Copy, Debug)]
pub struct HttpTimeouts {
    pub connect_ms: u64,
    pub read_ms: u64,
}

impl Default for HttpTimeouts {
    fn default() -> Self {
        Self {
            connect_ms: 3_000,
            read_ms: 120_000,
        }
    }
}

/// GET `url`, return response body text.
pub fn http_get(url: &Url, timeouts: HttpTimeouts) -> Result<String, AiError> {
    request("GET", url, None, timeouts)
}

/// POST JSON body to `url`, return response body text.
pub fn http_post_json(url: &Url, body: &str, timeouts: HttpTimeouts) -> Result<String, AiError> {
    request("POST", url, Some(body), timeouts)
}

fn request(
    method: &str,
    url: &Url,
    body: Option<&str>,
    timeouts: HttpTimeouts,
) -> Result<String, AiError> {
    let host = url
        .host_str()
        .ok_or_else(|| AiError::InvalidEndpoint("missing host".into()))?;
    let port = url
        .port_or_known_default()
        .ok_or_else(|| AiError::InvalidEndpoint("missing port".into()))?;
    if url.scheme() == "https" {
        return Err(AiError::Backend(
            "HTTPS local AI endpoints are not supported by the Phase 3 HTTP helper; use http://127.0.0.1"
                .into(),
        ));
    }

    let path = if url.query().is_some() {
        format!("{}?{}", url.path(), url.query().unwrap_or(""))
    } else {
        url.path().to_string()
    };
    let path = if path.is_empty() {
        "/".to_string()
    } else {
        path
    };

    let addr = resolve_first(host, port)?;
    let mut stream = TcpStream::connect_timeout(
        &addr,
        Duration::from_millis(timeouts.connect_ms.max(1)),
    )?;
    stream.set_read_timeout(Some(Duration::from_millis(timeouts.read_ms.max(1))))?;
    stream.set_write_timeout(Some(Duration::from_millis(timeouts.connect_ms.max(1))))?;

    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {host}:{port}\r\nConnection: close\r\nAccept: application/json\r\nUser-Agent: servo-ai-core/0.9\r\n"
    );
    if let Some(body) = body {
        req.push_str("Content-Type: application/json\r\n");
        req.push_str(&format!("Content-Length: {}\r\n", body.len()));
        req.push_str("\r\n");
        req.push_str(body);
    } else {
        req.push_str("\r\n");
    }

    stream.write_all(req.as_bytes())?;
    stream.flush()?;

    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;
    let text = String::from_utf8_lossy(&raw);
    parse_http_response(&text)
}

fn resolve_first(host: &str, port: u16) -> Result<SocketAddr, AiError> {
    (host, port)
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| AiError::InvalidEndpoint(format!("could not resolve {host}:{port}")))
}

fn parse_http_response(raw: &str) -> Result<String, AiError> {
    let (header, body) = raw
        .split_once("\r\n\r\n")
        .or_else(|| raw.split_once("\n\n"))
        .ok_or_else(|| AiError::Backend("malformed HTTP response".into()))?;

    let status_line = header.lines().next().unwrap_or("");
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);

    let body = strip_chunked_if_needed(header, body);

    if !(200..300).contains(&status) {
        return Err(AiError::Http {
            status,
            body: body.chars().take(512).collect(),
        });
    }
    Ok(body)
}

fn strip_chunked_if_needed(header: &str, body: &str) -> String {
    let chunked = header.lines().any(|line| {
        let lower = line.to_ascii_lowercase();
        lower.starts_with("transfer-encoding:") && lower.contains("chunked")
    });
    if !chunked {
        return body.to_string();
    }
    decode_chunked(body).unwrap_or_else(|| body.to_string())
}

fn decode_chunked(body: &str) -> Option<String> {
    let mut rest = body;
    let mut out = String::new();
    loop {
        let (size_line, after) = rest.split_once("\r\n").or_else(|| rest.split_once('\n'))?;
        let size = usize::from_str_radix(size_line.trim(), 16).ok()?;
        if size == 0 {
            break;
        }
        if after.len() < size {
            return None;
        }
        out.push_str(&after[..size]);
        rest = after.get(size..)?;
        if let Some(stripped) = rest.strip_prefix("\r\n") {
            rest = stripped;
        } else if let Some(stripped) = rest.strip_prefix('\n') {
            rest = stripped;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_simple_ok() {
        let raw = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}";
        assert_eq!(parse_http_response(raw).unwrap(), "{}");
    }

    #[test]
    fn maps_http_error() {
        let raw = "HTTP/1.1 500 ERR\r\n\r\nboom";
        match parse_http_response(raw) {
            Err(AiError::Http { status, body }) => {
                assert_eq!(status, 500);
                assert_eq!(body, "boom");
            },
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn decodes_chunked() {
        let raw = "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\n{}\r\n0\r\n\r\n";
        assert_eq!(parse_http_response(raw).unwrap(), "{}");
    }
}
