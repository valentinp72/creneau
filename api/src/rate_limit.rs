//! Rate limiting key: the visitor's IP address.
//!
//! Behind a Cloudflare tunnel every connection comes from `cloudflared`, so the
//! connection's IP would put all visitors in the same bucket. Cloudflare sends
//! the real visitor IP in `CF-Connecting-IP` (overwriting any value the visitor
//! sent), so that header is used when present, falling back to the connection's
//! IP otherwise (e.g. when accessed directly on the local network).

use std::net::{IpAddr, SocketAddr};

use axum::{extract::ConnectInfo, http::Request};
use tower_governor::{errors::GovernorError, key_extractor::KeyExtractor};

const CF_CONNECTING_IP: &str = "cf-connecting-ip";

#[derive(Debug, Clone, Copy)]
pub struct ClientIpKeyExtractor;

impl KeyExtractor for ClientIpKeyExtractor {
    type Key = IpAddr;
    type KeyExtractionError = GovernorError;

    fn extract<T>(&self, req: &Request<T>) -> Result<Self::Key, GovernorError> {
        cloudflare_ip(req)
            .or_else(|| {
                req.extensions()
                    .get::<ConnectInfo<SocketAddr>>()
                    .map(|ConnectInfo(addr)| addr.ip())
            })
            .ok_or(GovernorError::UnableToExtractKey)
    }
}

fn cloudflare_ip<T>(req: &Request<T>) -> Option<IpAddr> {
    req.headers()
        .get(CF_CONNECTING_IP)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse().ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(header: Option<&str>) -> Request<()> {
        let mut builder = Request::builder();
        if let Some(h) = header {
            builder = builder.header(CF_CONNECTING_IP, h);
        }
        let mut req = builder.body(()).unwrap();
        req.extensions_mut()
            .insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 5000))));
        req
    }

    #[test]
    fn uses_cloudflare_header() {
        let ip = ClientIpKeyExtractor
            .extract(&request(Some("203.0.113.7")))
            .unwrap();
        assert_eq!(ip, "203.0.113.7".parse::<IpAddr>().unwrap());
    }

    #[test]
    fn falls_back_to_connection_ip() {
        let localhost = "127.0.0.1".parse::<IpAddr>().unwrap();
        assert_eq!(
            ClientIpKeyExtractor.extract(&request(None)).unwrap(),
            localhost
        );
        // Invalid header value also falls back
        assert_eq!(
            ClientIpKeyExtractor
                .extract(&request(Some("garbage")))
                .unwrap(),
            localhost
        );
    }
}
