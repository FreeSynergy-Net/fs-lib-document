//! The ONE flat form of a call in Markdown: `fs:<command key>?<name>=<value>&...`, the key dotted, the values percent-encoded.
//!
//! Pattern: Value Object (a parsed call) with its two pure functions. One scheme for every module: a scheme per module would collide
//! with real schemes (`file`, `mailto`, `geo`) and break on `10:30`, IPv6 and URNs. Only the shape is read here; whether the key is
//! known, readable and allowed is the host's table (an unknown key stays plain text).

use std::fmt::Write as _;

/// The scheme of the form.
pub const FS_SCHEME: &str = "fs";

/// The longest target text read (abuse limit).
const MAX_TARGET: usize = 2048;

/// A call as written in the flat form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsCall {
    /// The dotted command key, e.g. `place.get`.
    pub key: String,
    /// The major version the text was written for (`key@2`), if said.
    pub major: Option<u32>,
    /// The named parameters in the order written.
    pub params: Vec<(String, String)>,
}

fn unreserved(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~')
}

fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        if unreserved(b) {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

fn decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = text.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// A major is digits only, from 1, with no sign and no leading zero.
fn major_of(text: &str) -> Option<u32> {
    (text.bytes().all(|b| b.is_ascii_digit()) && !text.starts_with('0'))
        .then(|| text.parse().ok())
        .flatten()
}

fn key_ok(key: &str) -> bool {
    !key.is_empty()
        && key.split('.').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}

impl FsCall {
    /// The flat text of this call (`None` for a key that is not a dotted word, so nothing odd is ever written).
    #[must_use]
    pub fn write(&self) -> Option<String> {
        key_ok(&self.key).then(|| {
            let mut out = format!("{FS_SCHEME}:{}", self.key);
            if let Some(major) = self.major {
                let _ = write!(out, "@{major}");
            }
            for (i, (name, value)) in self.params.iter().enumerate() {
                out.push(if i == 0 { '?' } else { '&' });
                let _ = write!(out, "{}={}", encode(name), encode(value));
            }
            out
        })
    }

    /// Read a target text: `None` when it is not this scheme or does not have the shape (it then stays a plain link).
    #[must_use]
    pub fn read(target: &str) -> Option<Self> {
        if target.len() > MAX_TARGET {
            return None;
        }
        let (scheme, rest) = target.trim().split_once(':')?;
        if !scheme.eq_ignore_ascii_case(FS_SCHEME) {
            return None;
        }
        let (word, query) = match rest.split_once('?') {
            Some((k, q)) => (k, Some(q)),
            None => (rest, None),
        };
        let (key, major) = match word.split_once('@') {
            Some((k, m)) => (k, Some(major_of(m)?)),
            None => (word, None),
        };
        if !key_ok(key) {
            return None;
        }
        let mut params = Vec::new();
        for pair in query.into_iter().flat_map(|q| q.split('&')) {
            let (name, value) = pair.split_once('=')?;
            let name = decode(name)?;
            if params.iter().any(|(n, _)| *n == name) {
                return None; // a name given twice is no call
            }
            params.push((name, decode(value)?));
        }
        Some(Self {
            key: key.to_owned(),
            major,
            params,
        })
    }
}
