// SPDX-License-Identifier: MIT OR Apache-2.0
//! `/about` and `/health` replies for any HTTP server: tagmata makes the status, type and body, you send them.

use crate::Identity;

/// What to answer with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    /// The HTTP status code.
    pub status: u16,
    /// The `content-type` header's value.
    pub content_type: &'static str,
    /// The body.
    pub body: String,
}

const JSON: &str = "application/json";

/// 200 and `{"name":…,"version":…,"about":…}`.
pub fn about(identity: &Identity) -> Reply {
    let mut body = String::from("{\"name\":");
    push_string(&mut body, identity.name());
    body.push_str(",\"version\":");
    push_string(&mut body, identity.version());
    body.push_str(",\"about\":");
    push_string(&mut body, identity.about());
    body.push('}');
    Reply {
        status: 200,
        content_type: JSON,
        body,
    }
}

/// 200 and `{"status":"ok"}`, or 503 and `{"status":"failing"}`. What counts as healthy is yours to decide.
pub fn health(healthy: bool) -> Reply {
    let (status, body) = if healthy {
        (200, r#"{"status":"ok"}"#)
    } else {
        (503, r#"{"status":"failing"}"#)
    };
    Reply {
        status,
        content_type: JSON,
        body: body.into(),
    }
}

// A JSON string: quote, backslash and the control characters are all that must be escaped.
fn push_string(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\0'..='\x1f' => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            _ => out.push(c),
        }
    }
    out.push('"');
}
