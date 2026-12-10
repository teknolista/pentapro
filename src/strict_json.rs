//! Ordered, strict JSON reader and emitter used for run/plan state.
//!
//! The factory helpers preserve object member order and reject duplicate
//! fields. `serde_json` alone does neither, so this module provides a small
//! owned AST with Python-compatible pretty printing and canonical compact
//! output for append-only records.

use std::fmt::Write as _;

#[derive(Clone, Debug)]
pub enum Value {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

#[derive(Debug, Clone)]
pub struct Error(pub String);

type Result<T> = std::result::Result<T, Error>;

fn err(message: impl Into<String>) -> Error {
    Error(message.into())
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Null, Value::Null) => true,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Number(a), Value::Number(b)) => a == b,
            (Value::String(a), Value::String(b)) => a == b,
            (Value::Array(a), Value::Array(b)) => a == b,
            (Value::Object(a), Value::Object(b)) => {
                a.len() == b.len()
                    && a.iter().all(|(key, value)| {
                        b.iter().any(|(other_key, other_value)| {
                            key == other_key && value == other_value
                        })
                    })
            }
            _ => false,
        }
    }
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Object(items) => items.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        match self {
            Value::Object(items) => items.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&[(String, Value)]> {
        match self {
            Value::Object(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Value]> {
        match self {
            Value::Array(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Number(value)
                if !value.contains('.') || value.contains('e') || value.contains('E') =>
            {
                value.parse().ok()
            }
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Value::Number(value)
                if !value.contains('.')
                    || value.contains('e')
                    || value.contains('E') && !value.starts_with('-') =>
            {
                value.parse().ok()
            }
            _ => None,
        }
    }

    #[allow(dead_code)] // Used by event/receipt parsing in the next slice.
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Number(value) => value.parse::<f64>().ok().filter(|v| v.is_finite()),
            _ => None,
        }
    }

    pub fn object(items: impl IntoIterator<Item = (&'static str, Value)>) -> Value {
        Value::Object(items.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
    }

    pub fn string(value: impl Into<String>) -> Value {
        Value::String(value.into())
    }

    pub fn int(value: i64) -> Value {
        Value::Number(value.to_string())
    }

    pub fn uint(value: u64) -> Value {
        Value::Number(value.to_string())
    }

    pub fn pretty(&self) -> String {
        let mut out = String::new();
        self.write_pretty(&mut out, 0);
        out.push('\n');
        out
    }

    pub fn compact(&self) -> String {
        let mut out = String::new();
        self.write_compact(&mut out, false);
        out
    }

    #[allow(dead_code)] // Canonical events/TDD use sorted keys in the next slice.
    pub fn compact_sorted(&self) -> String {
        let mut out = String::new();
        self.write_compact(&mut out, true);
        out
    }

    fn write_pretty(&self, out: &mut String, indent: usize) {
        match self {
            Value::Null => out.push_str("null"),
            Value::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
            Value::Number(value) => write_number(out, value),
            Value::String(value) => write_string(out, value, false),
            Value::Array(items) => {
                if items.is_empty() {
                    out.push_str("[]");
                    return;
                }
                out.push_str("[\n");
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        out.push_str(",\n");
                    }
                    for _ in 0..indent + 2 {
                        out.push(' ');
                    }
                    item.write_pretty(out, indent + 2);
                }
                out.push('\n');
                for _ in 0..indent {
                    out.push(' ');
                }
                out.push(']');
            }
            Value::Object(items) => {
                if items.is_empty() {
                    out.push_str("{}");
                    return;
                }
                out.push_str("{\n");
                for (index, (key, value)) in items.iter().enumerate() {
                    if index > 0 {
                        out.push_str(",\n");
                    }
                    for _ in 0..indent + 2 {
                        out.push(' ');
                    }
                    write_string(out, key, false);
                    out.push_str(": ");
                    value.write_pretty(out, indent + 2);
                }
                out.push('\n');
                for _ in 0..indent {
                    out.push(' ');
                }
                out.push('}');
            }
        }
    }

    fn write_compact(&self, out: &mut String, sort: bool) {
        match self {
            Value::Null => out.push_str("null"),
            Value::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
            Value::Number(value) => write_number(out, value),
            Value::String(value) => write_string(out, value, false),
            Value::Array(items) => {
                out.push('[');
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    item.write_compact(out, sort);
                }
                out.push(']');
            }
            Value::Object(items) => {
                out.push('{');
                let mut ordered: Vec<&(String, Value)> = items.iter().collect();
                if sort {
                    ordered.sort_by(|a, b| a.0.cmp(&b.0));
                }
                for (index, (key, value)) in ordered.into_iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    write_string(out, key, false);
                    out.push(':');
                    value.write_compact(out, sort);
                }
                out.push('}');
            }
        }
    }
}

fn write_number(out: &mut String, value: &str) {
    if (value.contains('.') || value.contains('e') || value.contains('E'))
        && let Ok(number) = value.parse::<f64>()
        && number.is_finite()
    {
        let text = format!("{number:?}");
        if let Some((mantissa, exponent)) = text.split_once('e') {
            let (sign, digits) = if let Some(rest) = exponent.strip_prefix('-') {
                ('-', rest)
            } else {
                ('+', exponent)
            };
            out.push_str(mantissa);
            out.push('e');
            out.push(sign);
            if digits.len() < 2 {
                out.push('0');
            }
            out.push_str(digits);
        } else if !text.contains('.') {
            out.push_str(&text);
            out.push_str(".0");
        } else {
            out.push_str(&text);
        }
        return;
    }
    out.push_str(value);
}

fn write_string(out: &mut String, value: &str, ascii: bool) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", ch as u32);
            }
            ch if ascii && (ch as u32) > 0x7f => {
                let mut units = [0u16; 2];
                for unit in ch.encode_utf16(&mut units) {
                    let _ = write!(out, "\\u{:04x}", unit);
                }
            }
            ch => out.push(ch),
        }
    }
    out.push('"');
}

/// JSON-escape a string for the fingerprint item, matching Python
/// `json.dumps(..., ensure_ascii=True)`: all non-ASCII is `\uXXXX`.
#[allow(dead_code)] // Convenience wrapper kept for unit coverage of the byte encoder.
pub fn python_ascii_string(value: &str) -> String {
    python_ascii_bytes(value.as_bytes())
}

fn push_ascii_escaped(out: &mut String, byte: u8) {
    match byte {
        b'"' => out.push_str("\\\""),
        b'\\' => out.push_str("\\\\"),
        0x08 => out.push_str("\\b"),
        0x0c => out.push_str("\\f"),
        b'\n' => out.push_str("\\n"),
        b'\r' => out.push_str("\\r"),
        b'\t' => out.push_str("\\t"),
        byte if byte < 0x20 || byte == 0x7f => {
            let _ = write!(out, "\\u{byte:04x}");
        }
        byte => out.push(byte as char),
    }
}

pub fn python_ascii_bytes(bytes: &[u8]) -> String {
    let mut out = String::from("\"");
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte < 0x80 {
            push_ascii_escaped(&mut out, byte);
            index += 1;
            continue;
        }
        let width = if byte & 0xE0 == 0xC0 {
            2
        } else if byte & 0xF0 == 0xE0 {
            3
        } else if byte & 0xF8 == 0xF0 {
            4
        } else {
            0
        };
        if width > 0
            && index + width <= bytes.len()
            && let Ok(text) = std::str::from_utf8(&bytes[index..index + width])
            && let Some(ch) = text.chars().next()
        {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                ch if (ch as u32) < 0x20 => {
                    let _ = write!(out, "\\u{:04x}", ch as u32);
                }
                ch if (ch as u32) > 0x7f => {
                    let mut units = [0u16; 2];
                    for unit in ch.encode_utf16(&mut units) {
                        let _ = write!(out, "\\u{:04x}", unit);
                    }
                }
                ch => out.push(ch),
            }
            index += width;
            continue;
        }
        out.push_str(&format!("\\u{:04x}", 0xDC00 + byte as u32));
        index += 1;
    }
    out.push('\"');
    out
}

/// Maximum number of nested arrays/objects accepted by the strict reader.
///
/// Committed PentaPRO records are shallow (measured maximum depth 5); the bound
/// only stops adversarial or accidental recursion from exhausting the stack.
pub const MAX_DEPTH: usize = 128;

pub fn parse(bytes: &[u8]) -> Result<Value> {
    let mut parser = Parser { bytes, index: 0 };
    let value = parser.value(0)?;
    parser.whitespace();
    if parser.index != bytes.len() {
        return Err(err("trailing characters after JSON value"));
    }
    Ok(value)
}

struct Parser<'a> {
    bytes: &'a [u8],
    index: usize,
}

impl<'a> Parser<'a> {
    fn whitespace(&mut self) {
        while matches!(
            self.bytes.get(self.index),
            Some(b' ' | b'\n' | b'\r' | b'\t')
        ) {
            self.index += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.index).copied()
    }

    fn expect(&mut self, byte: u8) -> Result<()> {
        if self.peek() == Some(byte) {
            self.index += 1;
            Ok(())
        } else {
            Err(err(format!(
                "expected '{}' at byte {}",
                byte as char, self.index
            )))
        }
    }

    fn value(&mut self, depth: usize) -> Result<Value> {
        self.whitespace();
        match self.peek() {
            Some(b'n') => self.literal(b"null", Value::Null),
            Some(b't') => self.literal(b"true", Value::Bool(true)),
            Some(b'f') => self.literal(b"false", Value::Bool(false)),
            Some(b'"') => self.string().map(Value::String),
            Some(b'[') => self.array(depth),
            Some(b'{') => self.object(depth),
            Some(b'-' | b'0'..=b'9') => self.number().map(Value::Number),
            Some(other) => Err(err(format!("unexpected byte {} at {}", other, self.index))),
            None => Err(err("unexpected end of JSON")),
        }
    }

    fn literal(&mut self, text: &[u8], value: Value) -> Result<Value> {
        if self.bytes[self.index..].starts_with(text) {
            self.index += text.len();
            Ok(value)
        } else {
            Err(err("invalid JSON literal"))
        }
    }

    fn number(&mut self) -> Result<String> {
        let start = self.index;
        if self.peek() == Some(b'-') {
            self.index += 1;
        }
        match self.peek() {
            Some(b'0') => self.index += 1,
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.index += 1;
                }
            }
            _ => return Err(err("invalid JSON number")),
        }
        if self.peek() == Some(b'.') {
            self.index += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(err("invalid JSON fraction"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.index += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.index += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.index += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(err("invalid JSON exponent"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.index += 1;
            }
        }
        Ok(String::from_utf8_lossy(&self.bytes[start..self.index]).into_owned())
    }

    fn string(&mut self) -> Result<String> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            match self.peek() {
                None => return Err(err("unterminated JSON string")),
                Some(b'"') => {
                    self.index += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.index += 1;
                    match self.peek() {
                        Some(b'"') => {
                            out.push('"');
                            self.index += 1;
                        }
                        Some(b'\\') => {
                            out.push('\\');
                            self.index += 1;
                        }
                        Some(b'/') => {
                            out.push('/');
                            self.index += 1;
                        }
                        Some(b'b') => {
                            out.push('\u{08}');
                            self.index += 1;
                        }
                        Some(b'f') => {
                            out.push('\u{0c}');
                            self.index += 1;
                        }
                        Some(b'n') => {
                            out.push('\n');
                            self.index += 1;
                        }
                        Some(b'r') => {
                            out.push('\r');
                            self.index += 1;
                        }
                        Some(b't') => {
                            out.push('\t');
                            self.index += 1;
                        }
                        Some(b'u') => {
                            self.index += 1;
                            let first = self.hex4()?;
                            let ch = if (0xD800..=0xDBFF).contains(&first) {
                                if self.peek() != Some(b'\\')
                                    || self.bytes.get(self.index + 1) != Some(&b'u')
                                {
                                    return Err(err("lone high surrogate"));
                                }
                                self.index += 2;
                                let second = self.hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&second) {
                                    return Err(err("invalid low surrogate"));
                                }
                                let code = 0x10000
                                    + (((first - 0xD800) as u32) << 10)
                                    + (second - 0xDC00) as u32;
                                char::from_u32(code).ok_or_else(|| err("invalid Unicode scalar"))?
                            } else if (0xDC00..=0xDFFF).contains(&first) {
                                return Err(err("lone low surrogate"));
                            } else {
                                char::from_u32(first as u32)
                                    .ok_or_else(|| err("invalid Unicode scalar"))?
                            };
                            out.push(ch);
                        }
                        _ => return Err(err("invalid JSON escape")),
                    }
                }
                Some(byte) if byte < 0x20 => return Err(err("control character in JSON string")),
                Some(byte) if byte < 0x80 => {
                    out.push(byte as char);
                    self.index += 1;
                }
                Some(_) => {
                    let remaining = &self.bytes[self.index..];
                    let text = std::str::from_utf8(remaining)
                        .map_err(|_| err("invalid UTF-8 in JSON string"))?;
                    let ch = text.chars().next().ok_or_else(|| err("invalid UTF-8"))?;
                    out.push(ch);
                    self.index += ch.len_utf8();
                }
            }
        }
    }

    fn hex4(&mut self) -> Result<u16> {
        let end = self.index + 4;
        if end > self.bytes.len() {
            return Err(err("truncated Unicode escape"));
        }
        let text = std::str::from_utf8(&self.bytes[self.index..end])
            .map_err(|_| err("invalid Unicode escape"))?;
        let value = u16::from_str_radix(text, 16).map_err(|_| err("invalid Unicode escape"))?;
        self.index = end;
        Ok(value)
    }

    fn array(&mut self, depth: usize) -> Result<Value> {
        self.expect(b'[')?;
        if depth + 1 > MAX_DEPTH {
            return Err(err(format!("JSON nesting exceeds {MAX_DEPTH}")));
        }
        self.whitespace();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.index += 1;
            return Ok(Value::Array(items));
        }
        loop {
            items.push(self.value(depth + 1)?);
            self.whitespace();
            match self.peek() {
                Some(b',') => {
                    self.index += 1;
                    self.whitespace();
                }
                Some(b']') => {
                    self.index += 1;
                    return Ok(Value::Array(items));
                }
                _ => return Err(err("expected ',' or ']' in JSON array")),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Value> {
        self.expect(b'{')?;
        if depth + 1 > MAX_DEPTH {
            return Err(err(format!("JSON nesting exceeds {MAX_DEPTH}")));
        }
        self.whitespace();
        let mut items: Vec<(String, Value)> = Vec::new();
        if self.peek() == Some(b'}') {
            self.index += 1;
            return Ok(Value::Object(items));
        }
        loop {
            if self.peek() != Some(b'"') {
                return Err(err("JSON object key must be a string"));
            }
            let key = self.string()?;
            if items.iter().any(|(existing, _)| existing == &key) {
                return Err(err(format!("duplicate JSON field: {key}")));
            }
            self.whitespace();
            self.expect(b':')?;
            let value = self.value(depth + 1)?;
            items.push((key, value));
            self.whitespace();
            match self.peek() {
                Some(b',') => {
                    self.index += 1;
                    self.whitespace();
                }
                Some(b'}') => {
                    self.index += 1;
                    return Ok(Value::Object(items));
                }
                _ => return Err(err("expected ',' or '}' in JSON object")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_order_and_rejects_duplicates() {
        let value = parse(br#"{"b":1,"a":2}"#).unwrap();
        assert_eq!(value.pretty(), "{\n  \"b\": 1,\n  \"a\": 2\n}\n");
        assert!(parse(br#"{"a":1,"a":2}"#).is_err());
    }

    #[test]
    fn compact_sorted_sorts_keys() {
        let value = parse(br#"{"b":1,"a":2}"#).unwrap();
        assert_eq!(value.compact_sorted(), r#"{"a":2,"b":1}"#);
    }

    #[test]
    fn python_ascii_escapes_non_ascii() {
        assert_eq!(python_ascii_string("aç"), r#""a\u00e7""#);
    }

    #[test]
    fn python_ascii_escapes_ascii_metacharacters() {
        assert_eq!(
            python_ascii_bytes(b"a\"b\\c\n\r\t\x08\x0c\x01 \x7f"),
            r#""a\"b\\c\n\r\t\b\f\u0001 \u007f""#
        );
        assert_eq!(python_ascii_bytes(b"bad-\xff"), r#""bad-\udcff""#);
    }

    #[test]
    fn rejects_trailing_data() {
        assert!(parse(br#"{} x"#).is_err());
    }

    #[test]
    fn enforces_the_nesting_bound() {
        let nested = |depth: usize| {
            let mut text = String::new();
            text.push_str(&"[".repeat(depth));
            text.push_str(&"]".repeat(depth));
            text
        };
        assert!(parse(nested(MAX_DEPTH - 1).as_bytes()).is_ok());
        assert!(parse(nested(MAX_DEPTH).as_bytes()).is_ok());
        let error = parse(nested(MAX_DEPTH + 1).as_bytes()).unwrap_err();
        assert!(error.0.contains("nesting exceeds"), "{}", error.0);

        let objects = |depth: usize| {
            let mut text = String::new();
            for _ in 0..depth {
                text.push_str("{\"k\":");
            }
            text.push_str("null");
            for _ in 0..depth {
                text.push('}');
            }
            text
        };
        assert!(parse(objects(MAX_DEPTH).as_bytes()).is_ok());
        assert!(parse(objects(MAX_DEPTH + 1).as_bytes()).is_err());
    }
}
