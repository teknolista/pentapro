//! Strict YAML loading and the canonical emitter for Engine-managed state.
//!
//! Loading goes through `saphyr` directly; the emitter is ours because the
//! crate's emitter adds a document marker and differs in quoting and trailing
//! newline from the pinned `yaml@2.8.3` output these files must reproduce.

use saphyr::{LoadableYamlNode, MappingOwned, YamlOwned};
use std::{borrow::Cow, fmt};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YamlError {
    detail: String,
}

impl YamlError {
    pub fn new(detail: impl Into<String>) -> Self {
        Self {
            detail: detail.into(),
        }
    }

    pub fn detail(&self) -> &str {
        &self.detail
    }
}

impl fmt::Display for YamlError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.detail)
    }
}

impl std::error::Error for YamlError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaError {
    message: String,
}

impl SchemaError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for SchemaError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for SchemaError {}

pub struct YamlDocument {
    root: YamlOwned,
}

/// Load exactly one YAML document into owned data.
pub fn load_single_document(source: &str) -> Result<YamlDocument, YamlError> {
    let mut documents = YamlOwned::load_from_str(source)
        .map_err(|error| YamlError::new(format!("malformed YAML: {error}")))?;
    match documents.len() {
        0 => Err(YamlError::new("expected one YAML document, found none")),
        1 => Ok(YamlDocument {
            root: documents.remove(0),
        }),
        count => Err(YamlError::new(format!(
            "expected one YAML document, found {count}"
        ))),
    }
}

impl YamlDocument {
    pub fn root(&self) -> &YamlOwned {
        &self.root
    }
}

/// Load zero or one document. An empty or comments-only stream has no
/// document and is `Ok(None)`; two or more documents are an error, mirroring
/// `yaml.parse` refusing multiple documents.
pub fn load_optional_document(source: &str) -> Result<Option<YamlDocument>, YamlError> {
    let mut documents = YamlOwned::load_from_str(source)
        .map_err(|error| YamlError::new(format!("malformed YAML: {error}")))?;
    match documents.len() {
        0 => Ok(None),
        1 => Ok(Some(YamlDocument {
            root: documents.remove(0),
        })),
        count => Err(YamlError::new(format!(
            "expected at most one YAML document, found {count}"
        ))),
    }
}

/// Syntax-only parse check used by the `validate` project-config pre-check:
/// empty and comments-only content is valid (it carries no config), a single
/// malformed document is not, and multiple documents are rejected like
/// upstream `yaml.parse`.
pub fn check_parseable(source: &str) -> Result<(), YamlError> {
    load_optional_document(source).map(|_| ())
}

pub fn mapping<'a>(node: &'a YamlOwned, label: &str) -> Result<&'a MappingOwned, SchemaError> {
    node.as_mapping()
        .ok_or_else(|| SchemaError::new(format!("{label} must be a mapping")))
}

pub fn sequence<'a>(node: &'a YamlOwned, label: &str) -> Result<&'a [YamlOwned], SchemaError> {
    node.as_vec()
        .map(Vec::as_slice)
        .ok_or_else(|| SchemaError::new(format!("{label} must be a sequence")))
}

pub fn string<'a>(node: &'a YamlOwned, field: &str) -> Result<&'a str, SchemaError> {
    node.as_str()
        .ok_or_else(|| SchemaError::new(format!("'{field}' must be a string")))
}

pub fn integer(node: &YamlOwned, field: &str) -> Result<i64, SchemaError> {
    node.as_integer()
        .ok_or_else(|| SchemaError::new(format!("'{field}' must be an integer")))
}

/// The scalar string of a node, unwrapping YAML tags. A tagged scalar such
/// as `!<tag:yaml.org,2002:str> lifecycle` is still the key `lifecycle`.
pub fn scalar_str(node: &YamlOwned) -> Option<&str> {
    match node {
        YamlOwned::Tagged(_, inner) => scalar_str(inner),
        _ => node.as_str(),
    }
}

/// A mapping node, unwrapping YAML tags. A tagged mapping root such as
/// `--- !<tag:yaml.org,2002:map>` is still a mapping.
pub fn mapping_node(node: &YamlOwned) -> Option<&MappingOwned> {
    match node {
        YamlOwned::Tagged(_, inner) => mapping_node(inner),
        _ => node.as_mapping(),
    }
}

/// Whether a node is null, unwrapping YAML tags.
pub fn is_null_node(node: &YamlOwned) -> bool {
    match node {
        YamlOwned::Tagged(_, inner) => is_null_node(inner),
        YamlOwned::Representation(text, _, _) => text == "null" || text == "~",
        _ => node.is_null(),
    }
}

/// A sequence node, unwrapping YAML tags.
pub fn sequence_node(node: &YamlOwned) -> Option<&[YamlOwned]> {
    match node {
        YamlOwned::Tagged(_, inner) => sequence_node(inner),
        _ => node.as_vec().map(Vec::as_slice),
    }
}

pub fn get<'a>(map: &'a MappingOwned, key: &str) -> Option<&'a YamlOwned> {
    map.iter()
        .find(|(node, _)| scalar_str(node) == Some(key))
        .map(|(_, value)| value)
}

pub fn required<'a>(map: &'a MappingOwned, key: &str) -> Result<&'a YamlOwned, SchemaError> {
    get(map, key).ok_or_else(|| SchemaError::new(format!("missing required key '{key}'")))
}

/// An optional string value; absence is `None`, but a present non-string is an
/// error. Emptiness is a schema decision left to the caller.
pub fn optional_string<'a>(
    map: &'a MappingOwned,
    field: &str,
) -> Result<Option<&'a str>, SchemaError> {
    match get(map, field) {
        Some(node) => string(node, field).map(Some),
        None => Ok(None),
    }
}

pub fn only_keys(map: &MappingOwned, allowed: &[&str], label: &str) -> Result<(), SchemaError> {
    for key in map.keys() {
        let Some(name) = key.as_str() else {
            return Err(SchemaError::new(format!(
                "{label} contains a non-string key"
            )));
        };
        if !allowed.contains(&name) {
            return Err(SchemaError::new(format!(
                "{label} has an unrecognized key '{name}'"
            )));
        }
    }
    Ok(())
}

/// Line-oriented writer for the canonical block layout.
pub struct Emitter {
    out: String,
}

impl Emitter {
    pub fn new() -> Self {
        Self { out: String::new() }
    }

    /// `key:` and a newline; callers write the indented block next.
    pub fn key(&mut self, indent: usize, key: &str) {
        self.write_key(indent, key);
        self.out.push_str(":\n");
    }

    /// `key: scalar`.
    pub fn scalar(&mut self, indent: usize, key: &str, value: &str) {
        self.write_key(indent, key);
        self.out.push_str(": ");
        self.out.push_str(&quote_scalar(value));
        self.out.push('\n');
    }

    /// `key: <integer>`.
    pub fn integer(&mut self, indent: usize, key: &str, value: i64) {
        self.write_key(indent, key);
        self.out.push_str(": ");
        self.out.push_str(&value.to_string());
        self.out.push('\n');
    }

    /// `key: {}`.
    pub fn empty_mapping(&mut self, indent: usize, key: &str) {
        self.write_key(indent, key);
        self.out.push_str(": {}\n");
    }

    /// `key: []`.
    pub fn empty_sequence(&mut self, indent: usize, key: &str) {
        self.write_key(indent, key);
        self.out.push_str(": []\n");
    }

    /// `- key: scalar`, the first line of a sequence item.
    pub fn sequence_item(&mut self, indent: usize, key: &str, value: &str) {
        self.write_indent(indent);
        self.out.push_str("- ");
        self.out.push_str(&quote_scalar(key));
        self.out.push_str(": ");
        self.out.push_str(&quote_scalar(value));
        self.out.push('\n');
    }

    /// The canonical file bytes, ending with exactly one newline.
    pub fn finish(mut self) -> String {
        if !self.out.ends_with('\n') {
            self.out.push('\n');
        }
        self.out
    }

    fn write_indent(&mut self, indent: usize) {
        self.out.extend(std::iter::repeat_n(' ', indent));
    }

    fn write_key(&mut self, indent: usize, key: &str) {
        self.write_indent(indent);
        self.out.push_str(&quote_scalar(key));
    }
}

impl Default for Emitter {
    fn default() -> Self {
        Self::new()
    }
}

/// Render a scalar the way `yaml@2.8.3` stringifies it: plain when safe,
/// otherwise double-quoted, or single-quoted when only a double quote forces
/// quoting.
pub fn quote_scalar(value: &str) -> Cow<'_, str> {
    if value.is_empty() {
        return Cow::Borrowed("\"\"");
    }
    if is_plain_safe(value) {
        return Cow::Borrowed(value);
    }
    if value.contains('"') && !value.contains('\'') && !value.chars().any(char::is_control) {
        return Cow::Owned(format!("'{value}'"));
    }
    Cow::Owned(double_quote(value))
}

fn is_plain_safe(value: &str) -> bool {
    let Some(first) = value.chars().next() else {
        return false;
    };
    let last = value.chars().next_back().unwrap_or(first);
    if is_yaml_space(first) || is_yaml_space(last) {
        return false;
    }
    if value.chars().any(is_forbidden_plain_char) {
        return false;
    }
    if matches!(
        first,
        ',' | '['
            | ']'
            | '{'
            | '}'
            | '#'
            | '&'
            | '*'
            | '!'
            | '|'
            | '>'
            | '\''
            | '"'
            | '%'
            | '@'
            | '`'
    ) {
        return false;
    }
    if matches!(first, '-' | '?' | ':') {
        let mut rest = value.chars();
        rest.next();
        match rest.next() {
            None => return false,
            Some(next) if is_yaml_space(next) => return false,
            Some(_) => {}
        }
    }
    if last == ':' {
        return false;
    }
    if value.contains(": ") || value.contains(":\t") {
        return false;
    }
    if value.contains(" #") || value.contains("\t#") {
        return false;
    }
    !is_core_non_string(value)
}

fn is_yaml_space(value: char) -> bool {
    value == ' ' || value == '\t'
}

fn is_forbidden_plain_char(value: char) -> bool {
    value.is_control() && value != '\t'
}

fn is_core_non_string(value: &str) -> bool {
    matches!(
        value,
        "null" | "Null" | "NULL" | "~" | "true" | "True" | "TRUE" | "false" | "False" | "FALSE"
    ) || is_core_integer(value)
        || is_core_float(value)
}

fn is_core_integer(value: &str) -> bool {
    let unsigned = value.strip_prefix(['+', '-']).unwrap_or(value);
    if unsigned.is_empty() {
        return false;
    }
    if let Some(hex) = unsigned.strip_prefix("0x") {
        return !hex.is_empty() && hex.bytes().all(|byte| byte.is_ascii_hexdigit());
    }
    if let Some(octal) = unsigned.strip_prefix("0o") {
        return !octal.is_empty() && octal.bytes().all(|byte| (b'0'..=b'7').contains(&byte));
    }
    unsigned.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_core_float(value: &str) -> bool {
    let unsigned = value.strip_prefix(['+', '-']).unwrap_or(value);
    if matches!(
        unsigned,
        ".inf" | ".Inf" | ".INF" | ".nan" | ".NaN" | ".NAN"
    ) {
        return true;
    }

    let (mantissa, exponent) = match unsigned.find(['e', 'E']) {
        Some(index) => (&unsigned[..index], Some(&unsigned[index + 1..])),
        None => (unsigned, None),
    };
    let mut digits = 0usize;
    let mut dots = 0usize;
    for byte in mantissa.bytes() {
        match byte {
            b'0'..=b'9' => digits += 1,
            b'.' => dots += 1,
            _ => return false,
        }
    }
    if digits == 0 || dots > 1 {
        return false;
    }
    if dots == 0 && exponent.is_none() {
        return false;
    }
    match exponent {
        Some(exponent) => {
            let exponent = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
            !exponent.is_empty() && exponent.bytes().all(|byte| byte.is_ascii_digit())
        }
        None => true,
    }
}

fn double_quote(value: &str) -> String {
    let mut quoted = String::with_capacity(value.len() + 2);
    quoted.push('"');
    for character in value.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            '\0' => quoted.push_str("\\0"),
            character if character.is_control() => {
                quoted.push_str(&format!("\\u{:04X}", character as u32));
            }
            character => quoted.push(character),
        }
    }
    quoted.push('"');
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_one_document() {
        let document = load_single_document("version: 1\nid: acme\n").expect("document");
        let map = mapping(document.root(), "state").expect("mapping");
        assert_eq!(map.len(), 2);
        assert_eq!(get(map, "id").and_then(YamlOwned::as_str), Some("acme"));
    }

    #[test]
    fn rejects_empty_and_multi_document_input() {
        for source in ["", "# only a comment\n", "---\na: 1\n---\nb: 2\n"] {
            let error = load_single_document(source).err().expect("error");
            assert!(
                error.detail().contains("one YAML document"),
                "unexpected error: {error}"
            );
        }
    }

    #[test]
    fn parseability_accepts_empty_but_rejects_multiple_documents() {
        assert!(check_parseable("").is_ok());
        assert!(check_parseable("# only a comment\n").is_ok());
        assert!(check_parseable("schema: spec-driven\n").is_ok());
        let error = check_parseable("schema: spec-driven\n---\nschema: spec-driven\n")
            .expect_err("multiple documents");
        assert!(error.detail().contains("one YAML document"), "{error}");
    }

    #[test]
    fn rejects_duplicate_keys() {
        let error = load_single_document("version: 1\nid: a\nid: b\n")
            .err()
            .expect("error");
        assert!(
            error.detail().contains("duplicated key"),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn merge_key_stays_a_literal_key() {
        let document =
            load_single_document("base: &b\n  x: 1\nother:\n  <<: *b\n  y: 2\n").expect("document");
        let root = mapping(document.root(), "document").expect("root mapping");
        let other = mapping(get(root, "other").expect("other"), "other").expect("other mapping");
        assert!(get(other, "<<").is_some());
        assert!(get(other, "x").is_none());
        assert!(get(other, "y").is_some());
    }

    #[test]
    fn quoted_flow_and_commented_documents_parse() {
        let document = load_single_document(
            "# leading comment\n{\"version\": 1, id: \"a: b\", remote: 'yes'}\n",
        )
        .expect("document");
        let root = mapping(document.root(), "document").expect("mapping");
        assert_eq!(
            integer(required(root, "version").expect("version"), "version"),
            Ok(1)
        );
        assert_eq!(string(required(root, "id").expect("id"), "id"), Ok("a: b"));
        assert_eq!(
            string(required(root, "remote").expect("remote"), "remote"),
            Ok("yes")
        );
    }

    #[test]
    fn strict_helpers_reject_wrong_types_and_unknown_keys() {
        let document =
            load_single_document("version: 1\nid: acme\nlist: [1, 2]\n").expect("document");
        let map = mapping(document.root(), "state").expect("mapping");

        assert_eq!(
            integer(required(map, "version").expect("version"), "version"),
            Ok(1)
        );
        assert_eq!(string(required(map, "id").expect("id"), "id"), Ok("acme"));
        assert!(string(required(map, "version").expect("version"), "version").is_err());
        assert!(integer(required(map, "id").expect("id"), "id").is_err());
        assert!(mapping(required(map, "list").expect("list"), "list").is_err());
        assert!(sequence(required(map, "list").expect("list"), "list").is_ok());
        assert!(sequence(required(map, "id").expect("id"), "id").is_err());
        assert!(required(map, "missing").is_err());
        assert_eq!(optional_string(map, "id"), Ok(Some("acme")));
        assert_eq!(optional_string(map, "missing"), Ok(None));
        assert!(optional_string(map, "version").is_err());
        assert!(only_keys(map, &["version", "id", "list"], "state").is_ok());
        assert!(only_keys(map, &["version", "id"], "state").is_err());
    }

    #[test]
    fn only_keys_rejects_non_string_keys() {
        let document = load_single_document("{1: a}\n").expect("document");
        let map = mapping(document.root(), "state").expect("mapping");
        let error = only_keys(map, &["version"], "state").expect_err("non-string key");
        assert!(error.message().contains("non-string key"));
    }

    #[test]
    fn emitter_writes_the_block_layout() {
        let mut emitter = Emitter::new();
        emitter.integer(0, "version", 1);
        emitter.key(0, "stores");
        emitter.key(2, "acme");
        emitter.key(4, "backend");
        emitter.scalar(6, "type", "git");
        emitter.scalar(6, "local_path", "/tmp/acme");
        emitter.key(4, "members");
        emitter.sequence_item(6, "name", "app");
        emitter.scalar(8, "path", "/srv/app");
        assert_eq!(
            emitter.finish(),
            "version: 1\nstores:\n  acme:\n    backend:\n      type: git\n      local_path: /tmp/acme\n    members:\n      - name: app\n        path: /srv/app\n"
        );
    }

    #[test]
    fn emitter_writes_empty_collections() {
        let mut emitter = Emitter::new();
        emitter.integer(0, "version", 1);
        emitter.empty_mapping(0, "stores");
        emitter.empty_sequence(2, "members");
        assert_eq!(emitter.finish(), "version: 1\nstores: {}\n  members: []\n");
    }

    #[test]
    fn quote_scalar_matches_the_pinned_style() {
        let cases = [
            ("acme", "acme"),
            (
                "git@example.com:acme/specs.git",
                "git@example.com:acme/specs.git",
            ),
            ("/tmp/zed path", "/tmp/zed path"),
            ("yes", "yes"),
            ("2020-01-01", "2020-01-01"),
            ("0b101", "0b101"),
            ("1_000", "1_000"),
            ("1:30", "1:30"),
            ("a,b", "a,b"),
            ("[a]", "\"[a]\""),
            ("{a}", "\"{a}\""),
            ("a:b", "a:b"),
            (":x", ":x"),
            ("-dash", "-dash"),
            ("?q", "?q"),
            ("--flag", "--flag"),
            ("a#b", "a#b"),
            ("~x", "~x"),
            ("x~", "x~"),
            ("a\"b", "a\"b"),
            ("a\\b", "a\\b"),
            ("my app", "my app"),
            ("a\tb", "a\tb"),
            ("", "\"\""),
            ("a: b", "\"a: b\""),
            ("x: y", "\"x: y\""),
            ("a #b", "\"a #b\""),
            ("#a", "\"#a\""),
            ("true", "\"true\""),
            ("False", "\"False\""),
            ("null", "\"null\""),
            ("~", "\"~\""),
            ("1.5", "\"1.5\""),
            ("1e3", "\"1e3\""),
            ("0x1f", "\"0x1f\""),
            ("0777", "\"0777\""),
            ("-1", "\"-1\""),
            ("+1", "\"+1\""),
            (".inf", "\".inf\""),
            ("*star", "\"*star\""),
            ("&amp", "\"&amp\""),
            ("!bang", "\"!bang\""),
            ("|pipe", "\"|pipe\""),
            (">gt", "\">gt\""),
            ("%pct", "\"%pct\""),
            ("@at", "\"@at\""),
            ("`tick", "\"`tick\""),
            ("-", "\"-\""),
            ("?", "\"?\""),
            (":", "\":\""),
            ("a:", "\"a:\""),
            ("- x", "\"- x\""),
            ("? x", "\"? x\""),
            (" lead", "\" lead\""),
            ("trail ", "\"trail \""),
            ("\"", "'\"'"),
            ("\"quoted\"", "'\"quoted\"'"),
            ("say \"hi\"", "say \"hi\""),
        ];
        for (value, expected) in cases {
            assert_eq!(quote_scalar(value).as_ref(), expected, "value: {value:?}");
        }
    }
}
