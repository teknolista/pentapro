//! Read-only comparison of installed factory profiles with package templates.

use crate::factory::Opts;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const ROLES: [&str; 6] = [
    "factory-spec",
    "factory-implementer",
    "factory-verifier",
    "factory-reviewer",
    "factory-retrospective",
    "factory-shipper",
];
const HOSTS: [(&str, &str, &str, &str); 6] = [
    ("codex", ".codex/agents", "codex.toml", ".toml"),
    ("claude-code", ".claude/agents", "claude-code.md", ".md"),
    ("cursor", ".cursor/agents", "cursor.md", ".md"),
    (
        "github-copilot",
        ".github/agents",
        "github-copilot.md",
        ".agent.md",
    ),
    ("opencode", ".opencode/agents", "opencode.md", ".md"),
    ("antigravity", ".agents/agents", "antigravity.md", ".md"),
];
const MAX_BYTES: u64 = 256 * 1024;
const MAX_TOML_NESTING: usize = 128;
const MAX_TOML_KEY_SEGMENTS: usize = 64;

enum ReadError {
    Missing,
    Invalid(String),
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn safe_read(path: &Path) -> Result<String, ReadError> {
    for ancestor in path.ancestors() {
        if ancestor.as_os_str().is_empty() {
            continue;
        }
        match fs::symlink_metadata(ancestor) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Err(ReadError::Invalid("symbolic-link path refused".into()));
            }
            Ok(_) | Err(_) => {}
        }
    }
    let metadata = fs::symlink_metadata(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            ReadError::Missing
        } else {
            ReadError::Invalid(e.to_string())
        }
    })?;
    if !metadata.is_file()
        || metadata.len() > MAX_BYTES
        || !crate::platform::single_link_path(path, &metadata)
            .map_err(|e| ReadError::Invalid(e.0))?
    {
        return Err(ReadError::Invalid(
            "expected a regular single-link profile within 256 KiB".into(),
        ));
    }
    let bytes = fs::read(path).map_err(|e| ReadError::Invalid(e.to_string()))?;
    String::from_utf8(bytes).map_err(|_| ReadError::Invalid("profile is not UTF-8".into()))
}

fn markdown_profile(text: &str) -> Result<(ProfileMetadata, String), String> {
    let mut lines = text.split_inclusive('\n');
    let first = lines
        .next()
        .ok_or_else(|| "expected Markdown frontmatter and workflow body".to_owned())?;
    if first.trim_end_matches(['\r', '\n']) != "---" {
        return Err("expected Markdown frontmatter and workflow body".into());
    }
    let mut front = String::new();
    let mut found = false;
    for line in lines.by_ref() {
        if line.trim_end_matches(['\r', '\n']) == "---" {
            found = true;
            break;
        }
        front.push_str(line);
    }
    if !found {
        return Err("expected Markdown frontmatter and workflow body".into());
    }
    let body: String = lines.collect();
    let front = front.trim().to_owned();
    let body = body.trim().to_owned();
    if front.is_empty() {
        return Err("expected Markdown frontmatter and workflow body".into());
    }
    if body.is_empty() {
        return Err("expected nonempty workflow instructions".into());
    }
    Ok((ProfileMetadata::Text(front), body))
}

#[derive(Debug, Clone)]
enum TomlValue {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Datetime(String),
    Array(Vec<TomlValue>),
    Table(BTreeMap<String, TomlValue>),
    InlineTable(BTreeMap<String, TomlValue>),
}

impl PartialEq for TomlValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::String(left), Self::String(right)) => left == right,
            (Self::Integer(left), Self::Integer(right)) => left == right,
            (Self::Float(left), Self::Float(right)) => left == right,
            (Self::Boolean(left), Self::Boolean(right)) => left == right,
            (Self::Datetime(left), Self::Datetime(right)) => left == right,
            (Self::Array(left), Self::Array(right)) => left == right,
            (
                Self::Table(left) | Self::InlineTable(left),
                Self::Table(right) | Self::InlineTable(right),
            ) => left == right,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum ProfileMetadata {
    Text(String),
    Toml(TomlValue),
}

struct TomlParser<'a> {
    source: &'a str,
    position: usize,
    explicit_tables: BTreeSet<Vec<String>>,
    dotted_tables: BTreeSet<Vec<String>>,
    nesting: usize,
}

impl<'a> TomlParser<'a> {
    fn error<T>(&self, message: &str) -> Result<T, String> {
        Err(format!("invalid TOML profile: {message}"))
    }

    fn rest(&self) -> &'a str {
        &self.source[self.position..]
    }

    fn peek(&self) -> Option<u8> {
        self.source.as_bytes().get(self.position).copied()
    }

    fn starts_with(&self, text: &str) -> bool {
        self.rest().starts_with(text)
    }

    fn advance(&mut self, bytes: usize) {
        self.position += bytes;
    }

    fn skip_inline_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t')) {
            self.position += 1;
        }
    }

    fn skip_comment(&mut self) -> Result<(), String> {
        if self.peek() == Some(b'#') {
            while let Some(ch) = self.rest().chars().next() {
                if ch == '\n' {
                    break;
                }
                if ch == '\r' {
                    if self.rest().starts_with("\r\n") {
                        self.position += 1;
                        break;
                    }
                    return self.error("invalid carriage return in comment");
                }
                if ch.is_control() && ch != '\t' {
                    return self.error("control character in comment");
                }
                self.position += ch.len_utf8();
            }
        }
        Ok(())
    }

    fn skip_ws_comments_newlines(&mut self) -> Result<(), String> {
        loop {
            while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
                self.position += 1;
            }
            if self.peek() == Some(b'#') {
                self.skip_comment()?;
                continue;
            }
            break;
        }
        Ok(())
    }

    fn finish_line(&mut self) -> Result<(), String> {
        self.skip_inline_ws();
        if self.peek() == Some(b'#') {
            self.skip_comment()?;
        }
        if self.position >= self.source.len() {
            return Ok(());
        }
        if self.starts_with("\r\n") {
            self.advance(2);
            return Ok(());
        }
        if self.peek() == Some(b'\n') {
            self.advance(1);
            return Ok(());
        }
        self.error("unexpected trailing content")
    }

    fn parse_key_path(&mut self) -> Result<Vec<String>, String> {
        let mut path = Vec::new();
        loop {
            self.skip_inline_ws();
            path.push(self.parse_key_segment()?);
            if path.len() > MAX_TOML_KEY_SEGMENTS {
                return self.error("key segment limit exceeded");
            }
            self.skip_inline_ws();
            if self.peek() == Some(b'.') {
                self.advance(1);
                continue;
            }
            break;
        }
        Ok(path)
    }

    fn parse_key_segment(&mut self) -> Result<String, String> {
        match self.peek() {
            Some(b'"') => self.parse_basic_string(),
            Some(b'\'') => self.parse_literal_string(),
            Some(_) => {
                let start = self.position;
                while let Some(ch) = self.rest().chars().next() {
                    if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
                        self.position += ch.len_utf8();
                    } else {
                        break;
                    }
                }
                if self.position == start {
                    self.error("invalid key")
                } else {
                    Ok(self.source[start..self.position].to_owned())
                }
            }
            None => self.error("invalid key"),
        }
    }

    fn read_hex_scalar(&mut self, digits: usize) -> Result<char, String> {
        if self.position + digits > self.source.len() {
            return self.error("invalid unicode escape");
        }
        let bytes = &self.source.as_bytes()[self.position..self.position + digits];
        if !bytes.iter().all(|byte| byte.is_ascii_hexdigit()) {
            return self.error("invalid unicode escape");
        }
        let raw = &self.source[self.position..self.position + digits];
        let value = u32::from_str_radix(raw, 16)
            .map_err(|_| "invalid TOML profile: invalid unicode escape".to_owned())?;
        let ch = char::from_u32(value)
            .ok_or_else(|| "invalid TOML profile: invalid unicode escape".to_owned())?;
        self.advance(digits);
        Ok(ch)
    }

    fn parse_escape(&mut self, out: &mut String) -> Result<(), String> {
        let Some(ch) = self.rest().chars().next() else {
            return self.error("unterminated escape");
        };
        self.advance(ch.len_utf8());
        match ch {
            'b' => out.push('\u{08}'),
            't' => out.push('\t'),
            'n' => out.push('\n'),
            'f' => out.push('\u{0c}'),
            'r' => out.push('\r'),
            '"' => out.push('"'),
            '\\' => out.push('\\'),
            'u' => out.push(self.read_hex_scalar(4)?),
            'U' => out.push(self.read_hex_scalar(8)?),
            _ => return self.error("invalid escape"),
        }
        Ok(())
    }

    fn parse_basic_string(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return self.error("invalid string");
        }
        self.advance(1);
        let mut out = String::new();
        loop {
            let Some(ch) = self.rest().chars().next() else {
                return self.error("unterminated string");
            };
            match ch {
                '"' => {
                    self.advance(1);
                    return Ok(out);
                }
                '\n' | '\r' => return self.error("newline in string"),
                '\\' => {
                    self.advance(1);
                    self.parse_escape(&mut out)?;
                }
                ch if ch.is_control() && ch != '\t' => {
                    return self.error("control character in string");
                }
                ch => {
                    out.push(ch);
                    self.advance(ch.len_utf8());
                }
            }
        }
    }

    fn parse_literal_string(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'\'') {
            return self.error("invalid string");
        }
        self.advance(1);
        let mut out = String::new();
        loop {
            let Some(ch) = self.rest().chars().next() else {
                return self.error("unterminated string");
            };
            match ch {
                '\'' => {
                    self.advance(1);
                    return Ok(out);
                }
                '\n' | '\r' => return self.error("newline in string"),
                ch if ch.is_control() && ch != '\t' => {
                    return self.error("control character in string");
                }
                ch => {
                    out.push(ch);
                    self.advance(ch.len_utf8());
                }
            }
        }
    }

    fn skip_multiline_continuation_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.position += 1;
        }
    }

    fn parse_multiline_basic(&mut self) -> Result<String, String> {
        self.advance(3);
        if self.starts_with("\r\n") {
            self.advance(2);
        } else if self.peek() == Some(b'\n') {
            self.advance(1);
        }
        let mut out = String::new();
        loop {
            if self.starts_with("\"\"\"") {
                let run = self.rest().bytes().take_while(|byte| *byte == b'"').count();
                if run > 5 {
                    return self.error("too many quotes in multiline string");
                }
                for _ in 0..run - 3 {
                    out.push('"');
                }
                self.advance(run);
                return Ok(out);
            }
            let Some(ch) = self.rest().chars().next() else {
                return self.error("unterminated multiline string");
            };
            match ch {
                '\r' if self.starts_with("\r\n") => {
                    out.push('\n');
                    self.advance(2);
                }
                '\r' => return self.error("invalid carriage return"),
                '\n' => {
                    out.push('\n');
                    self.advance(1);
                }
                '\\' => {
                    self.advance(1);
                    let after_backslash = self.position;
                    let mut probe = self.position;
                    while probe < self.source.len()
                        && matches!(self.source.as_bytes()[probe], b' ' | b'\t')
                    {
                        probe += 1;
                    }
                    if self.source[probe..].starts_with("\r\n") {
                        self.position = probe + 2;
                        self.skip_multiline_continuation_ws();
                    } else if self.source.as_bytes().get(probe) == Some(&b'\n') {
                        self.position = probe + 1;
                        self.skip_multiline_continuation_ws();
                    } else {
                        self.position = after_backslash;
                        self.parse_escape(&mut out)?;
                    }
                }
                ch if ch.is_control() && ch != '\t' => {
                    return self.error("control character in string");
                }
                ch => {
                    out.push(ch);
                    self.advance(ch.len_utf8());
                }
            }
        }
    }

    fn parse_multiline_literal(&mut self) -> Result<String, String> {
        self.advance(3);
        if self.starts_with("\r\n") {
            self.advance(2);
        } else if self.peek() == Some(b'\n') {
            self.advance(1);
        }
        let mut out = String::new();
        loop {
            if self.starts_with("'''") {
                let run = self
                    .rest()
                    .bytes()
                    .take_while(|byte| *byte == b'\'')
                    .count();
                if run > 5 {
                    return self.error("too many quotes in multiline string");
                }
                for _ in 0..run - 3 {
                    out.push('\'');
                }
                self.advance(run);
                return Ok(out);
            }
            let Some(ch) = self.rest().chars().next() else {
                return self.error("unterminated multiline string");
            };
            match ch {
                '\r' if self.starts_with("\r\n") => {
                    out.push('\n');
                    self.advance(2);
                }
                '\r' => return self.error("invalid carriage return"),
                '\n' => {
                    out.push('\n');
                    self.advance(1);
                }
                ch if ch.is_control() && ch != '\t' => {
                    return self.error("control character in string");
                }
                ch => {
                    out.push(ch);
                    self.advance(ch.len_utf8());
                }
            }
        }
    }

    fn parse_value(&mut self) -> Result<TomlValue, String> {
        match self.peek() {
            None => self.error("missing value"),
            Some(b'"') => {
                if self.starts_with("\"\"\"") {
                    Ok(TomlValue::String(self.parse_multiline_basic()?))
                } else {
                    Ok(TomlValue::String(self.parse_basic_string()?))
                }
            }
            Some(b'\'') => {
                if self.starts_with("'''") {
                    Ok(TomlValue::String(self.parse_multiline_literal()?))
                } else {
                    Ok(TomlValue::String(self.parse_literal_string()?))
                }
            }
            Some(b'[') => self.parse_array(),
            Some(b'{') => self.parse_inline_table(),
            Some(_) => self.parse_bare_value(),
        }
    }

    fn parse_array(&mut self) -> Result<TomlValue, String> {
        if self.nesting >= MAX_TOML_NESTING {
            return self.error("nesting limit exceeded");
        }
        self.nesting += 1;
        let result = self.parse_array_inner();
        self.nesting -= 1;
        result
    }

    fn parse_array_inner(&mut self) -> Result<TomlValue, String> {
        self.advance(1);
        let mut items = Vec::new();
        loop {
            self.skip_ws_comments_newlines()?;
            if self.peek() == Some(b']') {
                self.advance(1);
                return Ok(TomlValue::Array(items));
            }
            if self.position >= self.source.len() {
                return self.error("unterminated array");
            }
            items.push(self.parse_value()?);
            self.skip_ws_comments_newlines()?;
            match self.peek() {
                Some(b',') => {
                    self.advance(1);
                }
                Some(b']') => {
                    self.advance(1);
                    return Ok(TomlValue::Array(items));
                }
                _ => return self.error("expected ',' or ']' in array"),
            }
        }
    }

    fn parse_inline_table(&mut self) -> Result<TomlValue, String> {
        if self.nesting >= MAX_TOML_NESTING {
            return self.error("nesting limit exceeded");
        }
        self.nesting += 1;
        let result = self.parse_inline_table_inner();
        self.nesting -= 1;
        result
    }

    fn parse_inline_table_inner(&mut self) -> Result<TomlValue, String> {
        self.advance(1);
        let mut table = BTreeMap::new();
        self.skip_inline_ws();
        if self.peek() == Some(b'}') {
            self.advance(1);
            return Ok(TomlValue::InlineTable(table));
        }
        loop {
            self.skip_inline_ws();
            let key = self.parse_key_path()?;
            self.skip_inline_ws();
            if self.peek() != Some(b'=') {
                return self.error("expected '=' in inline table");
            }
            self.advance(1);
            self.skip_inline_ws();
            let value = self.parse_value()?;
            insert_dotted_key(&mut table, &key, value)?;
            self.skip_inline_ws();
            match self.peek() {
                Some(b',') => {
                    self.advance(1);
                    self.skip_inline_ws();
                    if self.peek() == Some(b'}') {
                        return self.error("trailing comma in inline table");
                    }
                }
                Some(b'}') => {
                    self.advance(1);
                    return Ok(TomlValue::InlineTable(table));
                }
                _ => return self.error("expected ',' or '}' in inline table"),
            }
        }
    }

    fn parse_bare_value(&mut self) -> Result<TomlValue, String> {
        let start = self.position;
        while let Some(byte) = self.peek() {
            if matches!(
                byte,
                b' ' | b'\t' | b'\n' | b'\r' | b'#' | b',' | b']' | b'}'
            ) {
                break;
            }
            self.position += 1;
        }
        let token = &self.source[start..self.position];
        if token.is_empty() {
            return self.error("missing value");
        }
        if is_date_token(token) && self.peek() == Some(b' ') {
            let saved = self.position;
            self.advance(1);
            let time_start = self.position;
            while let Some(byte) = self.peek() {
                if matches!(
                    byte,
                    b' ' | b'\t' | b'\n' | b'\r' | b'#' | b',' | b']' | b'}'
                ) {
                    break;
                }
                self.position += 1;
            }
            let time = &self.source[time_start..self.position];
            if let Some(normalized) = normalize_datetime(token, time) {
                return Ok(TomlValue::Datetime(normalized));
            }
            self.position = saved;
        }
        scalar_value(token)
    }

    fn parse_document(&mut self) -> Result<(ProfileMetadata, String), String> {
        let mut root = BTreeMap::new();
        let mut current_table: Vec<String> = Vec::new();
        loop {
            self.skip_ws_comments_newlines()?;
            if self.position >= self.source.len() {
                break;
            }
            if self.peek() == Some(b'[') {
                if self.starts_with("[[") {
                    self.advance(2);
                    self.skip_inline_ws();
                    let path = self.parse_key_path()?;
                    self.skip_inline_ws();
                    if !self.starts_with("]]") {
                        return self.error("unterminated array table header");
                    }
                    self.advance(2);
                    self.finish_line()?;
                    ensure_array_table(&mut root, &path)?;
                    current_table = path;
                } else {
                    self.advance(1);
                    self.skip_inline_ws();
                    let path = self.parse_key_path()?;
                    self.skip_inline_ws();
                    if self.peek() != Some(b']') {
                        return self.error("unterminated table header");
                    }
                    self.advance(1);
                    self.finish_line()?;
                    if self.dotted_tables.contains(&path) {
                        return self.error("table redefines a dotted-key table");
                    }
                    if !self.explicit_tables.insert(path.clone()) {
                        return self.error("duplicate table header");
                    }
                    ensure_table(&mut root, &path)?;
                    current_table = path;
                }
            } else {
                let key = self.parse_key_path()?;
                self.skip_inline_ws();
                if self.peek() != Some(b'=') {
                    return self.error("expected '='");
                }
                self.advance(1);
                self.skip_inline_ws();
                let value = self.parse_value()?;
                self.finish_line()?;
                let full_key: Vec<String> =
                    current_table.iter().chain(key.iter()).cloned().collect();
                for end in (current_table.len() + 1)..full_key.len() {
                    self.dotted_tables.insert(full_key[..end].to_vec());
                }
                let table = table_at_mut(&mut root, &current_table)?;
                insert_dotted_key(table, &key, value)?;
            }
        }
        let instructions = match root.remove("developer_instructions") {
            Some(TomlValue::String(value)) => value,
            Some(_) => return Err("expected nonempty workflow instructions".into()),
            None => return Err("expected nonempty workflow instructions".into()),
        };
        let body = instructions.trim().to_owned();
        if body.is_empty() {
            return Err("expected nonempty workflow instructions".into());
        }
        Ok((ProfileMetadata::Toml(TomlValue::Table(root)), body))
    }
}

fn valid_underscored_digits(raw: &str, radix: u32) -> bool {
    if raw.is_empty() || raw.starts_with('_') || raw.ends_with('_') {
        return false;
    }
    let mut previous_underscore = false;
    for ch in raw.chars() {
        if ch == '_' {
            if previous_underscore {
                return false;
            }
            previous_underscore = true;
        } else if ch.is_digit(radix) {
            previous_underscore = false;
        } else {
            return false;
        }
    }
    true
}

fn validate_decimal_integer(raw: &str) -> Result<i64, String> {
    let (sign, digits) = if let Some(rest) = raw.strip_prefix('-') {
        ("-", rest)
    } else if let Some(rest) = raw.strip_prefix('+') {
        ("+", rest)
    } else {
        ("", raw)
    };
    if !valid_underscored_digits(digits, 10) {
        return Err("invalid TOML integer".into());
    }
    let cleaned: String = digits.chars().filter(|ch| *ch != '_').collect();
    if cleaned.len() > 1 && cleaned.starts_with('0') {
        return Err("invalid TOML integer".into());
    }
    let text = format!("{sign}{cleaned}");
    text.parse::<i64>()
        .map_err(|_| "invalid TOML integer".into())
}

fn validate_float(raw: &str) -> Result<f64, String> {
    if matches!(raw, "inf" | "+inf") {
        return Ok(f64::INFINITY);
    }
    if raw == "-inf" {
        return Ok(f64::NEG_INFINITY);
    }
    if matches!(raw, "nan" | "+nan" | "-nan") {
        return Ok(f64::NAN);
    }
    let unsigned = raw
        .strip_prefix('+')
        .or_else(|| raw.strip_prefix('-'))
        .unwrap_or(raw);
    let (mantissa, exponent) = match unsigned.find(['e', 'E']) {
        Some(index) => {
            let exponent = &unsigned[index + 1..];
            let exponent_digits = exponent
                .strip_prefix('+')
                .or_else(|| exponent.strip_prefix('-'))
                .unwrap_or(exponent);
            if !valid_underscored_digits(exponent_digits, 10) {
                return Err("invalid TOML float".into());
            }
            (&unsigned[..index], true)
        }
        None => (unsigned, false),
    };
    if let Some((integer, fraction)) = mantissa.split_once('.') {
        if !valid_underscored_digits(integer, 10) || !valid_underscored_digits(fraction, 10) {
            return Err("invalid TOML float".into());
        }
        let integer_clean: String = integer.chars().filter(|ch| *ch != '_').collect();
        if integer_clean.len() > 1 && integer_clean.starts_with('0') {
            return Err("invalid TOML float".into());
        }
    } else {
        if !exponent {
            return Err("invalid TOML float".into());
        }
        if !valid_underscored_digits(mantissa, 10) {
            return Err("invalid TOML float".into());
        }
        let integer_clean: String = mantissa.chars().filter(|ch| *ch != '_').collect();
        if integer_clean.len() > 1 && integer_clean.starts_with('0') {
            return Err("invalid TOML float".into());
        }
    }
    let cleaned: String = raw.chars().filter(|ch| *ch != '_').collect();
    cleaned
        .parse::<f64>()
        .map_err(|_| "invalid TOML float".into())
}

fn valid_date_shape(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
        && {
            let year = value[0..4].parse::<u32>().unwrap_or(0);
            let month = value[5..7].parse::<u32>().unwrap_or(0);
            let day = value[8..10].parse::<u32>().unwrap_or(0);
            let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
            let max_day = match month {
                1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
                4 | 6 | 9 | 11 => 30,
                2 if leap => 29,
                2 => 28,
                _ => 0,
            };
            year >= 1 && (1..=12).contains(&month) && (1..=max_day).contains(&day)
        }
}

fn fraction_micros(fraction: &str) -> u32 {
    let mut micros = 0u32;
    let mut count = 0usize;
    for ch in fraction.chars().take(6) {
        micros = micros * 10 + ch.to_digit(10).unwrap_or(0);
        count += 1;
    }
    for _ in count..6 {
        micros *= 10;
    }
    micros
}

fn parse_time_parts(value: &str, allow_offset: bool) -> Option<(u32, u32, u32, u32, Option<i64>)> {
    let bytes = value.as_bytes();
    if bytes.len() < 8
        || bytes[2] != b':'
        || bytes[5] != b':'
        || !bytes[0..2].iter().all(u8::is_ascii_digit)
        || !bytes[3..5].iter().all(u8::is_ascii_digit)
        || !bytes[6..8].iter().all(u8::is_ascii_digit)
    {
        return None;
    }
    let hour = value[0..2].parse::<u32>().ok()?;
    let minute = value[3..5].parse::<u32>().ok()?;
    let second = value[6..8].parse::<u32>().ok()?;
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let mut rest = &value[8..];
    let mut micros = 0u32;
    if let Some(after) = rest.strip_prefix('.') {
        let digits = after
            .bytes()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        if digits == 0 {
            return None;
        }
        micros = fraction_micros(&after[..digits]);
        rest = &after[digits..];
    }
    if rest.is_empty() {
        return Some((hour, minute, second, micros, None));
    }
    if !allow_offset {
        return None;
    }
    if rest == "Z" || rest == "z" {
        return Some((hour, minute, second, micros, Some(0)));
    }
    let (sign, offset) = if let Some(offset) = rest.strip_prefix('+') {
        (1i64, offset)
    } else {
        let offset = rest.strip_prefix('-')?;
        (-1i64, offset)
    };
    let offset_bytes = offset.as_bytes();
    if offset_bytes.len() != 5
        || offset_bytes[2] != b':'
        || !offset_bytes[0..2].iter().all(u8::is_ascii_digit)
        || !offset_bytes[3..5].iter().all(u8::is_ascii_digit)
    {
        return None;
    }
    let offset_hour = offset[0..2].parse::<u32>().ok()?;
    let offset_minute = offset[3..5].parse::<u32>().ok()?;
    if offset_hour > 23 || offset_minute > 59 {
        return None;
    }
    Some((
        hour,
        minute,
        second,
        micros,
        Some(sign * (i64::from(offset_hour) * 60 + i64::from(offset_minute))),
    ))
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month_index = i64::from((month + 9) % 12);
    let day_of_year = (153 * month_index + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

fn normalize_date(value: &str) -> Option<String> {
    valid_date_shape(value).then(|| format!("d:{value}"))
}

fn normalize_local_time(value: &str) -> Option<String> {
    let (hour, minute, second, micros, offset) = parse_time_parts(value, false)?;
    if offset.is_some() {
        return None;
    }
    Some(format!("t:{hour:02}:{minute:02}:{second:02}.{micros:06}"))
}

fn normalize_datetime(date: &str, time: &str) -> Option<String> {
    if !valid_date_shape(date) {
        return None;
    }
    let (hour, minute, second, micros, offset) = parse_time_parts(time, true)?;
    if let Some(offset_minutes) = offset {
        let year = date[0..4].parse::<i64>().ok()?;
        let month = date[5..7].parse::<u32>().ok()?;
        let day = date[8..10].parse::<u32>().ok()?;
        let seconds = days_from_civil(year, month, day) * 86_400
            + i64::from(hour) * 3_600
            + i64::from(minute) * 60
            + i64::from(second)
            - offset_minutes * 60;
        Some(format!("dt:{seconds}.{micros:06}Z"))
    } else {
        Some(format!(
            "dtl:{date}T{hour:02}:{minute:02}:{second:02}.{micros:06}"
        ))
    }
}

fn is_date_token(value: &str) -> bool {
    valid_date_shape(value)
}

fn scalar_value(raw: &str) -> Result<TomlValue, String> {
    match raw {
        "true" => return Ok(TomlValue::Boolean(true)),
        "false" => return Ok(TomlValue::Boolean(false)),
        _ => {}
    }
    if let Some(digits) = raw.strip_prefix("0x") {
        if !valid_underscored_digits(digits, 16) {
            return Err("invalid TOML integer".into());
        }
        let cleaned: String = digits.chars().filter(|ch| *ch != '_').collect();
        return i64::from_str_radix(&cleaned, 16)
            .map(TomlValue::Integer)
            .map_err(|_| "invalid TOML integer".into());
    }
    if let Some(digits) = raw.strip_prefix("0o") {
        if !valid_underscored_digits(digits, 8) {
            return Err("invalid TOML integer".into());
        }
        let cleaned: String = digits.chars().filter(|ch| *ch != '_').collect();
        return i64::from_str_radix(&cleaned, 8)
            .map(TomlValue::Integer)
            .map_err(|_| "invalid TOML integer".into());
    }
    if let Some(digits) = raw.strip_prefix("0b") {
        if !valid_underscored_digits(digits, 2) {
            return Err("invalid TOML integer".into());
        }
        let cleaned: String = digits.chars().filter(|ch| *ch != '_').collect();
        return i64::from_str_radix(&cleaned, 2)
            .map(TomlValue::Integer)
            .map_err(|_| "invalid TOML integer".into());
    }
    if let Some((date, time)) = raw.split_once('T').or_else(|| raw.split_once('t')) {
        if let Some(normalized) = normalize_datetime(date, time) {
            return Ok(TomlValue::Datetime(normalized));
        }
        return Err("invalid TOML datetime".into());
    }
    if let Some(normalized) = normalize_date(raw) {
        return Ok(TomlValue::Datetime(normalized));
    }
    if raw.contains(':')
        && let Some(normalized) = normalize_local_time(raw)
    {
        return Ok(TomlValue::Datetime(normalized));
    }
    if raw.contains('.') || raw.contains('e') || raw.contains('E') {
        return validate_float(raw).map(TomlValue::Float);
    }
    if matches!(raw, "inf" | "+inf" | "-inf" | "nan" | "+nan" | "-nan") {
        return validate_float(raw).map(TomlValue::Float);
    }
    validate_decimal_integer(raw).map(TomlValue::Integer)
}

fn ensure_table(map: &mut BTreeMap<String, TomlValue>, path: &[String]) -> Result<(), String> {
    let Some((head, tail)) = path.split_first() else {
        return Err("invalid TOML profile: empty table".into());
    };
    if tail.is_empty() {
        match map.get_mut(head) {
            None => {
                map.insert(head.clone(), TomlValue::Table(BTreeMap::new()));
                Ok(())
            }
            Some(TomlValue::Table(_)) => Ok(()),
            Some(_) => Err("invalid TOML profile: table conflicts with value".into()),
        }
    } else {
        if !map.contains_key(head) {
            map.insert(head.clone(), TomlValue::Table(BTreeMap::new()));
        }
        let next = match map.get_mut(head).unwrap() {
            TomlValue::Table(table) => table,
            TomlValue::Array(items) => match items.last_mut() {
                Some(TomlValue::Table(table)) => table,
                _ => return Err("invalid TOML profile: table conflicts with value".into()),
            },
            _ => return Err("invalid TOML profile: table conflicts with value".into()),
        };
        ensure_table(next, tail)
    }
}

fn ensure_array_table(
    map: &mut BTreeMap<String, TomlValue>,
    path: &[String],
) -> Result<(), String> {
    let Some((head, tail)) = path.split_first() else {
        return Err("invalid TOML profile: empty table".into());
    };
    if tail.is_empty() {
        match map.get_mut(head) {
            None => {
                map.insert(
                    head.clone(),
                    TomlValue::Array(vec![TomlValue::Table(BTreeMap::new())]),
                );
                Ok(())
            }
            Some(TomlValue::Array(items)) => {
                if items
                    .iter()
                    .any(|item| !matches!(item, TomlValue::Table(_)))
                {
                    return Err("invalid TOML profile: array table conflicts with value".into());
                }
                items.push(TomlValue::Table(BTreeMap::new()));
                Ok(())
            }
            Some(_) => Err("invalid TOML profile: array table conflicts with value".into()),
        }
    } else {
        if !map.contains_key(head) {
            map.insert(head.clone(), TomlValue::Table(BTreeMap::new()));
        }
        let next = match map.get_mut(head).unwrap() {
            TomlValue::Table(table) => table,
            TomlValue::Array(items) => match items.last_mut() {
                Some(TomlValue::Table(table)) => table,
                _ => return Err("invalid TOML profile: table conflicts with value".into()),
            },
            _ => return Err("invalid TOML profile: table conflicts with value".into()),
        };
        ensure_array_table(next, tail)
    }
}

fn table_at_mut<'a>(
    map: &'a mut BTreeMap<String, TomlValue>,
    path: &[String],
) -> Result<&'a mut BTreeMap<String, TomlValue>, String> {
    let Some((head, tail)) = path.split_first() else {
        return Ok(map);
    };
    let entry = map
        .get_mut(head)
        .ok_or_else(|| "invalid TOML profile: unknown table".to_owned())?;
    let next = match entry {
        TomlValue::Table(table) => table,
        TomlValue::Array(items) => match items.last_mut() {
            Some(TomlValue::Table(table)) => table,
            _ => return Err("invalid TOML profile: table conflicts with value".into()),
        },
        _ => return Err("invalid TOML profile: table conflicts with value".into()),
    };
    table_at_mut(next, tail)
}

fn insert_dotted_key(
    map: &mut BTreeMap<String, TomlValue>,
    path: &[String],
    value: TomlValue,
) -> Result<(), String> {
    let Some((head, tail)) = path.split_first() else {
        return Err("invalid TOML profile: empty key".into());
    };
    if tail.is_empty() {
        if map.contains_key(head) {
            return Err("invalid TOML profile: duplicate key".into());
        }
        map.insert(head.clone(), value);
        return Ok(());
    }
    if !map.contains_key(head) {
        map.insert(head.clone(), TomlValue::Table(BTreeMap::new()));
    }
    let next = match map.get_mut(head).unwrap() {
        TomlValue::Table(table) => table,
        _ => return Err("invalid TOML profile: key conflicts with value".into()),
    };
    insert_dotted_key(next, tail, value)
}

fn toml_profile(text: &str) -> Result<(ProfileMetadata, String), String> {
    let mut parser = TomlParser {
        source: text,
        position: 0,
        explicit_tables: BTreeSet::new(),
        dotted_tables: BTreeSet::new(),
        nesting: 0,
    };
    parser.parse_document()
}

fn split_profile(text: &str, host: &str) -> Result<(ProfileMetadata, String), String> {
    if host == "codex" {
        toml_profile(text)
    } else {
        markdown_profile(text)
    }
}

fn validated_project(project: &Path) -> Result<PathBuf, String> {
    let absolute = if project.is_absolute() {
        project.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| e.to_string())?
            .join(project)
    };
    for ancestor in absolute.ancestors() {
        if let Ok(metadata) = fs::symlink_metadata(ancestor)
            && metadata.file_type().is_symlink()
        {
            return Err("project must be a real directory without symlink parents".into());
        }
    }
    if !fs::metadata(&absolute)
        .map(|metadata| metadata.is_dir())
        .unwrap_or(false)
    {
        return Err("project must be a real directory without symlink parents".into());
    }
    Ok(absolute)
}

fn discover_templates(project: &Path, explicit: Option<&str>) -> Result<Option<PathBuf>, String> {
    if let Some(path) = explicit {
        let candidate = PathBuf::from(path);
        for ancestor in candidate.ancestors() {
            if ancestor.as_os_str().is_empty() {
                continue;
            }
            if fs::symlink_metadata(ancestor)
                .is_ok_and(|metadata| metadata.file_type().is_symlink())
            {
                return Err(
                    "template directory must be a real directory without symlink parents".into(),
                );
            }
        }
        if !fs::metadata(&candidate)
            .map(|metadata| metadata.is_dir())
            .unwrap_or(false)
        {
            return Err("template directory must be an existing real directory".into());
        }
        return Ok(Some(candidate));
    }
    Ok([
        project.join("skills/setup-pentapro/assets/agents"),
        project.join(".agents/skills/setup-pentapro/assets/agents"),
    ]
    .into_iter()
    .find(|candidate| candidate.is_dir()))
}

pub(crate) fn run(parsed: &Opts) -> i32 {
    let root = match validated_project(&parsed.project) {
        Ok(root) => root,
        Err(reason) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({"status":"invalid","reason":reason})).unwrap()
            );
            return 2;
        }
    };
    let templates = match discover_templates(&root, parsed.get("templates")) {
        Ok(Some(path)) => path,
        Ok(None) => {
            println!("{}", serde_json::to_string_pretty(&json!({"status":"invalid","reason":"template directory not found; pass --templates"})).unwrap());
            return 2;
        }
        Err(reason) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({"status":"invalid","reason":reason})).unwrap()
            );
            return 2;
        }
    };
    let requested = parsed.all("host");
    let mut hosts: Vec<&str> = Vec::new();
    if requested.is_empty() {
        for (host, directory, _, _) in HOSTS {
            if fs::symlink_metadata(root.join(directory)).is_ok() {
                hosts.push(host);
            }
        }
    } else {
        for host in requested {
            if !HOSTS.iter().any(|(name, _, _, _)| *name == host) {
                println!(
                    "{}",
                    serde_json::to_string_pretty(
                        &json!({"status":"invalid","reason":"unknown host"})
                    )
                    .unwrap()
                );
                return 2;
            }
            if !hosts.contains(&host) {
                hosts.push(host);
            }
        }
    }
    let mut profiles = Vec::new();
    for host in &hosts {
        let (_, directory, template_name, suffix) =
            HOSTS.iter().find(|(name, _, _, _)| name == host).unwrap();
        for role in ROLES {
            let relative = format!("{directory}/{role}{suffix}");
            let item = (|| -> Value {
                let template_path = templates.join(role).join(template_name);
                let actual_path = root.join(&relative);
                let expected = match safe_read(&template_path)
                    .and_then(|text| split_profile(&text, host).map_err(ReadError::Invalid))
                {
                    Ok(value) => value,
                    Err(ReadError::Missing) => {
                        return json!({"host":host,"role":role,"path":relative,"status":"missing"});
                    }
                    Err(ReadError::Invalid(reason)) => {
                        return json!({"host":host,"role":role,"path":relative,"status":"invalid","reason":reason});
                    }
                };
                let actual = match safe_read(&actual_path)
                    .and_then(|text| split_profile(&text, host).map_err(ReadError::Invalid))
                {
                    Ok(value) => value,
                    Err(ReadError::Missing) => {
                        return json!({"host":host,"role":role,"path":relative,"status":"missing"});
                    }
                    Err(ReadError::Invalid(reason)) => {
                        return json!({"host":host,"role":role,"path":relative,"status":"invalid","reason":reason});
                    }
                };
                let customized = actual.0 != expected.0;
                if actual.1 == expected.1 {
                    json!({"host":host,"role":role,"path":relative,"metadata_customized":customized,"status":"current"})
                } else {
                    let expected_hash = hex(&Sha256::digest(expected.1.as_bytes()));
                    let actual_hash = hex(&Sha256::digest(actual.1.as_bytes()));
                    json!({"host":host,"role":role,"path":relative,"metadata_customized":customized,"status":"review-required","expected_body_sha256":expected_hash,"actual_body_sha256":actual_hash})
                }
            })();
            profiles.push(item);
        }
    }
    let code = if hosts.is_empty() {
        2
    } else if profiles.iter().any(|p| p["status"] != "current") {
        1
    } else {
        0
    };
    let status = if hosts.is_empty() {
        "unconfigured"
    } else if code == 0 {
        "current"
    } else {
        "review-required"
    };
    let result = json!({
        "project": root.to_string_lossy(),
        "hosts": hosts,
        "profiles": profiles,
        "status": status,
    });
    if parsed.json {
        println!("{}", serde_json::to_string_pretty(&result).unwrap());
    } else {
        println!("Project: {}", root.display());
        println!("Status: {status}");
        for profile in result["profiles"].as_array().unwrap() {
            if profile.get("metadata_customized").is_some() {
                println!(
                    "{} {}: {}{}",
                    profile["host"].as_str().unwrap_or(""),
                    profile["role"].as_str().unwrap_or(""),
                    profile["status"].as_str().unwrap_or(""),
                    if profile["metadata_customized"].as_bool() == Some(true) {
                        " (metadata customized)"
                    } else {
                        ""
                    }
                );
            } else {
                println!(
                    "{} {}: {} {}",
                    profile["host"].as_str().unwrap_or(""),
                    profile["role"].as_str().unwrap_or(""),
                    profile["status"].as_str().unwrap_or(""),
                    profile["reason"].as_str().unwrap_or("")
                );
            }
        }
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(extra: &str) -> Result<(ProfileMetadata, String), String> {
        toml_profile(&format!(
            "name = \"factory\"\ndeveloper_instructions = \"\"\"\nDo the work.\n\"\"\"\n{extra}"
        ))
    }

    #[test]
    fn toml_profile_accepts_valid_constructs_and_normalizes_metadata_equality() {
        let (inline, _) =
            profile("extra = { list = [1, 2], name = \"x\" }\nwhen = 2020-02-29T07:32:00Z\n")
                .unwrap();
        let (table, _) = profile(
            "when = 2020-02-29T07:32:00Z\n[extra] # comment\nlist = [\n  1, # comment\n  2,\n]\nname = 'x'\n",
        )
        .unwrap();
        assert_eq!(inline, table);
        assert_eq!(
            profile("[a.b]\nx = 1\n[a]\ny = 2\n").unwrap().0,
            profile("a.b.x = 1\na.y = 2\n").unwrap().0
        );
        assert!(profile("[[items]]\nid = 1\n[[items]]\nid = 2\n").is_ok());
        assert!(profile("hex = 0x10_ff\nlist = [1, 2,]\ntext = '''raw\\n'''\n").is_ok());
        assert!(profile("[\'a.b\']\nx = 1\n[a.b]\ny = 2\n").is_ok());
        assert!(profile("s = \"\"\"a\\   \nb\"\"\"\n").is_ok());
        assert!(profile("s = \"\"\"a\\\t\nb\"\"\"\n").is_ok());
        assert_eq!(
            profile("when = 1979-05-27T07:32:00Z\n").unwrap().0,
            profile("when = 1979-05-27t07:32:00+00:00\n").unwrap().0
        );
        assert_eq!(
            profile("when = 2020-01-01T00:00:00+01:00\n").unwrap().0,
            profile("when = 2019-12-31T23:00:00Z\n").unwrap().0
        );
        assert_eq!(
            profile("frac = 07:32:00.5\n").unwrap().0,
            profile("frac = 07:32:00.500000\n").unwrap().0
        );
    }

    #[test]
    fn toml_profile_rejects_malformed_documents() {
        for extra in [
            "[a]\nx = 1\n[a]\ny = 2\n",
            "a.b = 1\n[a]\nc = 2\n",
            "a = { b = 1 }\n[a.c]\nx = 2\n",
            "a = { b = 1 }\na.c = 2\n",
            "a = { x = 1, }\n",
            "a = { x = 1, x = 2 }\n",
            "x = \"\"\"unterminated\n",
            "x = \"\"\"closed\"\"\" trailing\n",
            "date = 2021-02-29\n",
            "time = 07:32:60\n",
            "t = 07:32:00+05:00\n",
            "\u{e9} = 1\n",
            "x = 1 # \u{0}\n",
            "x = \"\\u\u{20ac}\u{20ac}\"\n",
            "x = \"\\U\u{20ac}\u{20ac}\u{20ac}\"\n",
            "x = \"\"\"\\u\u{20ac}\u{20ac}\"\"\"\n",
        ] {
            assert!(profile(extra).is_err(), "accepted invalid TOML: {extra}");
        }
        let nested = format!("a = {}1{}\n", "[".repeat(1000), "]".repeat(1000));
        assert!(profile(&nested).is_err());
        let dotted = format!(
            "{} = 1\n",
            (0..100)
                .map(|index| format!("k{index}"))
                .collect::<Vec<_>>()
                .join(".")
        );
        assert!(profile(&dotted).is_err());
    }
}
