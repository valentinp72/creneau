//! Optional shared access code required to create events.
//!
//! When `ACCESS_CODE` is set, creating an event requires sending it in the
//! `X-Access-Code` header. Viewing and answering events stays open to anyone
//! with an event's link.

use std::{env, sync::OnceLock};

use axum::http::HeaderMap;

pub const HEADER: &str = "x-access-code";

static ACCESS_CODE: OnceLock<Option<String>> = OnceLock::new();

/// Read the access code from the environment, call once at startup
pub fn init() {
    let code = env::var("ACCESS_CODE")
        .ok()
        .map(|c| c.trim().to_owned())
        .filter(|c| !c.is_empty());
    if code.is_some() {
        println!("🔒 An access code is required to create events");
    } else {
        println!("🔓 Anyone can create events (set ACCESS_CODE to restrict)");
    }
    ACCESS_CODE.set(code).ok();
}

pub fn is_required() -> bool {
    matches!(ACCESS_CODE.get(), Some(Some(_)))
}

/// Whether the request carries the right access code (always true if none is set)
pub fn is_valid(headers: &HeaderMap) -> bool {
    match ACCESS_CODE.get() {
        Some(Some(code)) => headers
            .get(HEADER)
            .and_then(|v| v.to_str().ok())
            .map(|given| constant_time_eq(given.trim().as_bytes(), code.as_bytes()))
            .unwrap_or(false),
        _ => true,
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_codes() {
        assert!(constant_time_eq(b"pommes", b"pommes"));
        assert!(!constant_time_eq(b"pommes", b"pomme"));
        assert!(!constant_time_eq(b"pommes", b"Pommes"));
    }
}
