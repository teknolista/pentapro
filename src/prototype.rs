//! Declared-pair token checker and optional offline UI prototype gallery builder.

use crate::strict_json::{self, Value};
use regex::Regex;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_FRAGMENT_DEPTH: usize = 32;
const MAX_FRAGMENT_READS: usize = 512;
const MAX_FRAGMENT_BYTES: usize = 2 * 1024 * 1024;

fn ident_re() -> Regex {
    Regex::new(r"^[A-Za-z][A-Za-z0-9_-]*$").unwrap()
}
fn hex_re() -> Regex {
    Regex::new(r"^#(?:[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$").unwrap()
}
fn include_re() -> Regex {
    Regex::new(r"<!--\s*include:\s*(\S+)\s*-->").unwrap()
}
fn placeholder_re() -> Regex {
    Regex::new(r"@@([a-z]+)@@").unwrap()
}
fn var_color_re() -> Regex {
    Regex::new(r"var\(\s*--color-([A-Za-z][A-Za-z0-9_-]*)").unwrap()
}
fn script_re() -> Regex {
    Regex::new(r"(?s)<script>(.*?)</script>").unwrap()
}
fn css_bad_re() -> Regex {
    Regex::new(r"(?i)@import|url\s*\(|expression\s*\(|</style").unwrap()
}
fn font_family_re() -> Regex {
    Regex::new(r"^[A-Za-z0-9 ,_-]+$").unwrap()
}

fn obj<'a>(v: &'a Value, label: &str) -> Result<&'a [(String, Value)], String> {
    v.as_object()
        .ok_or_else(|| format!("{label} must be an object"))
}
fn arr<'a>(v: &'a Value, label: &str) -> Result<&'a [Value], String> {
    v.as_array()
        .ok_or_else(|| format!("{label} must be an array"))
}
fn text<'a>(v: Option<&'a Value>, label: &str) -> Result<&'a str, String> {
    v.and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| format!("{label} must be nonempty text"))
}
#[derive(Clone, Debug)]
struct NumberValue {
    text: String,
}

fn python_number_text(raw: &str, value: f64) -> String {
    if !raw.contains('.') && !raw.contains('e') && !raw.contains('E') {
        return if value.fract() == 0.0 && value >= i64::MIN as f64 && value <= i64::MAX as f64 {
            (value as i64).to_string()
        } else {
            raw.to_owned()
        };
    }
    let mut text = format!("{value:?}");
    if let Some((mantissa, exponent)) = text.split_once('e') {
        let (sign, digits) = if let Some(rest) = exponent.strip_prefix('-') {
            ('-', rest)
        } else if let Some(rest) = exponent.strip_prefix('+') {
            ('+', rest)
        } else {
            ('+', exponent)
        };
        let mut padded = digits.to_owned();
        while padded.len() < 2 {
            padded.insert(0, '0');
        }
        let mantissa = if mantissa.contains('.') {
            mantissa.to_owned()
        } else {
            format!("{mantissa}.0")
        };
        text = format!("{mantissa}e{sign}{padded}");
    } else if !text.contains('.') {
        text.push_str(".0");
    }
    text
}

fn number_value(v: Option<&Value>, label: &str, min: f64, max: f64) -> Result<NumberValue, String> {
    let parsed = match v {
        Some(Value::Number(raw)) => raw
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .map(|value| (raw.clone(), value)),
        _ => None,
    };
    match parsed {
        Some((raw, value)) if value >= min && value <= max => Ok(NumberValue {
            text: python_number_text(&raw, value),
        }),
        _ => Err(format!("invalid {label}: {}", render_value(v))),
    }
}

fn render_value(v: Option<&Value>) -> String {
    match v {
        Some(Value::Number(s)) => s.clone(),
        Some(Value::String(s)) => format!("\"{s}\""),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Null) | None => "None".into(),
        Some(Value::Array(_)) => "list".into(),
        Some(Value::Object(_)) => "object".into(),
    }
}
fn name_value(v: Option<&Value>, label: &str) -> Result<String, String> {
    let s = v
        .and_then(Value::as_str)
        .ok_or_else(|| format!("invalid {label}: {}", render_value(v)))?;
    if !ident_re().is_match(s) {
        return Err(format!("invalid {label}: {s:?}"));
    }
    Ok(s.to_owned())
}
fn get<'a>(items: &'a [(String, Value)], key: &str) -> Option<&'a Value> {
    items.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}
fn read_json(path: &Path) -> Result<Value, String> {
    let bytes = fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    strict_json::parse(&bytes).map_err(|e| format!("duplicate JSON key or invalid JSON: {}", e.0))
}

fn parse_color(value: &Value) -> Result<(f64, f64, f64, f64), String> {
    let s = value.as_str().ok_or_else(|| {
        format!(
            "unsupported color: {}; use #rrggbb[aa]",
            render_value(Some(value))
        )
    })?;
    if !hex_re().is_match(s) {
        return Err(format!("unsupported color: {s:?}; use #rrggbb[aa]"));
    }
    let channel =
        |start: usize| u8::from_str_radix(&s[start..start + 2], 16).unwrap() as f64 / 255.0;
    let a = if s.len() == 9 { channel(7) } else { 1.0 };
    Ok((channel(1), channel(3), channel(5), a))
}
fn luminance(rgb: (f64, f64, f64)) -> f64 {
    let linear = |v: f64| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(rgb.0) + 0.7152 * linear(rgb.1) + 0.0722 * linear(rgb.2)
}
fn contrast(fg: &str, bg: &str) -> Result<f64, String> {
    let fg = parse_color(&Value::String(fg.into()))?;
    let bg = parse_color(&Value::String(bg.into()))?;
    if bg.3 != 1.0 {
        return Err("background must be opaque; specify its actual composited color".into());
    }
    let rgb = (
        fg.0 * fg.3 + bg.0 * (1.0 - fg.3),
        fg.1 * fg.3 + bg.1 * (1.0 - fg.3),
        fg.2 * fg.3 + bg.2 * (1.0 - fg.3),
    );
    let a = luminance(rgb);
    let b = luminance((bg.0, bg.1, bg.2));
    Ok((a.max(b) + 0.05) / (a.min(b) + 0.05))
}

struct TokenData {
    themes: Vec<(String, Vec<(String, String)>)>,
    space: Vec<(String, NumberValue)>,
    radius: Vec<(String, NumberValue)>,
    types: Vec<(String, TypeRole)>,
}
struct TypeRole {
    family: String,
    size: NumberValue,
    line: NumberValue,
    weight: NumberValue,
}
struct PairRow {
    theme: String,
    fg: String,
    bg: String,
    use_: String,
    ratio: f64,
    required: f64,
    passed: bool,
}

fn load_tokens(path: &Path) -> Result<(TokenData, Vec<PairRow>), String> {
    let data = read_json(path)?;
    let root = obj(&data, &path.display().to_string())?;
    let primitives = match get(root, "primitives") {
        Some(v) => obj(v, "primitives")?.to_vec(),
        None => Vec::new(),
    };
    let mut primitive_map: BTreeMap<String, Value> = primitives.iter().cloned().collect();
    let mut resolved_primitives: BTreeMap<String, String> = BTreeMap::new();
    fn resolve(
        value: &Value,
        primitives: &mut BTreeMap<String, Value>,
        resolved: &mut BTreeMap<String, String>,
        path: &mut Vec<String>,
    ) -> Result<String, String> {
        let mut current = value.clone();
        let mut steps: Vec<String> = Vec::new();
        while let Some(text) = current.as_str() {
            if text.starts_with('{') && text.ends_with('}') && text.len() >= 2 {
                let key = name_value(
                    Some(&Value::String(text[1..text.len() - 1].into())),
                    "primitive reference",
                )?;
                if !primitives.contains_key(&key) {
                    return Err(format!("missing primitive {key}"));
                }
                if let Some(done) = resolved.get(&key) {
                    current = Value::String(done.clone());
                    break;
                }
                if path.contains(&key) {
                    let mut chain = path.clone();
                    chain.push(key.clone());
                    return Err(format!(
                        "cyclic primitive reference: {}",
                        chain.join(" -> ")
                    ));
                }
                path.push(key.clone());
                steps.push(key.clone());
                current = primitives.get(&key).cloned().unwrap();
            } else {
                break;
            }
        }
        parse_color(&current)?;
        let normalized = current.as_str().unwrap().to_lowercase();
        for step in steps {
            resolved.insert(step, normalized.clone());
        }
        for key in path.drain(..) {
            resolved.entry(key).or_insert_with(|| normalized.clone());
        }
        Ok(normalized)
    }
    let primitive_keys: Vec<String> = primitives.iter().map(|(k, _)| k.clone()).collect();
    for key in &primitive_keys {
        name_value(Some(&Value::String(key.clone())), "primitive name")?;
    }
    for key in &primitive_keys {
        let mut path = Vec::new();
        let value = primitive_map.get(key).cloned().unwrap();
        resolve(
            &value,
            &mut primitive_map,
            &mut resolved_primitives,
            &mut path,
        )?;
    }
    let themes_raw = obj(
        get(root, "themes").ok_or("themes must be an object")?,
        "themes",
    )?;
    if themes_raw.is_empty() {
        return Err("at least one theme is required".into());
    }
    let mut themes = Vec::new();
    for (theme, roles_value) in themes_raw {
        name_value(Some(&Value::String(theme.clone())), "theme")?;
        let roles = obj(roles_value, &format!("theme {theme}"))?;
        if roles.is_empty() {
            return Err(format!("theme {theme} has no roles"));
        }
        let mut resolved_roles = Vec::new();
        for (role, value) in roles {
            name_value(Some(&Value::String(role.clone())), "role")?;
            let mut path = Vec::new();
            let value = resolve(
                value,
                &mut primitive_map,
                &mut resolved_primitives,
                &mut path,
            )?;
            resolved_roles.push((role.clone(), value));
        }
        themes.push((theme.clone(), resolved_roles));
    }
    let pairs_raw = arr(
        get(root, "pairs").ok_or("declare at least one foreground/background pair")?,
        "pairs",
    )?;
    if pairs_raw.is_empty() {
        return Err("declare at least one foreground/background pair".into());
    }
    let mut report = Vec::new();
    for pair in pairs_raw {
        let pair_obj = obj(pair, "pair")?;
        let fg = name_value(get(pair_obj, "fg"), "foreground role")?;
        let bg = name_value(get(pair_obj, "bg"), "background role")?;
        let use_ = get(pair_obj, "use")
            .and_then(Value::as_str)
            .ok_or("unknown pair use")?
            .to_owned();
        let required = match use_.as_str() {
            "text" => 4.5,
            "large-text" => 3.0,
            "nontext" => 3.0,
            other => return Err(format!("unknown pair use: {other:?}")),
        };
        let selected: Vec<String> = match get(pair_obj, "themes") {
            Some(v) => {
                let items = arr(v, "pair themes")?;
                if items.is_empty() {
                    return Err("pair themes must be a nonempty list of names".into());
                }
                let mut names = Vec::new();
                for item in items {
                    let theme = item
                        .as_str()
                        .ok_or("pair themes must be a nonempty list of names")?
                        .to_owned();
                    if names.contains(&theme) {
                        return Err("pair themes must be unique".into());
                    }
                    names.push(theme);
                }
                names
            }
            None => themes.iter().map(|(theme, _)| theme.clone()).collect(),
        };
        for theme in selected {
            let Some((_, roles)) = themes.iter().find(|(name, _)| *name == theme) else {
                return Err(format!("unknown pair theme: {theme:?}"));
            };
            let lookup = |role: &str| {
                roles
                    .iter()
                    .find(|(name, _)| name == role)
                    .map(|(_, v)| v.clone())
                    .ok_or_else(|| format!("missing pair role in {theme}: {fg:?} on {bg:?}"))
            };
            let ratio = contrast(&lookup(&fg)?, &lookup(&bg)?)?;
            report.push(PairRow {
                theme,
                fg: fg.clone(),
                bg: bg.clone(),
                use_: use_.clone(),
                ratio,
                required,
                passed: ratio >= required,
            });
        }
    }
    let number_group = |key: &str| -> Result<Vec<(String, NumberValue)>, String> {
        let mut out = Vec::new();
        if let Some(value) = get(root, key) {
            for (name, value) in obj(value, key)? {
                name_value(Some(&Value::String(name.clone())), &format!("{key} name"))?;
                let n = number_value(Some(value), key, 0.0, 10000.0)?;
                out.push((name.clone(), n));
            }
        }
        Ok(out)
    };
    let space = number_group("space")?;
    let radius = number_group("radius")?;
    let mut types = Vec::new();
    if let Some(value) = get(root, "type") {
        for (role, style_value) in obj(value, "type")? {
            name_value(Some(&Value::String(role.clone())), "type role")?;
            let style = obj(style_value, &format!("type {role}"))?;
            let family = match get(style, "family") {
                Some(v) => text(Some(v), "font family")?.to_owned(),
                None => "system-ui, sans-serif".into(),
            };
            if !font_family_re().is_match(&family) {
                return Err("use an unquoted system/local font-family stack".into());
            }
            let size = number_value(get(style, "size"), "font size", 1.0, 256.0)?;
            let line = number_value(get(style, "line"), "unitless line height", 0.5, 5.0)?;
            let weight = match get(style, "weight") {
                Some(v) => number_value(Some(v), "font weight", 1.0, 1000.0)?,
                None => NumberValue { text: "400".into() },
            };
            types.push((
                role.clone(),
                TypeRole {
                    family,
                    size,
                    line,
                    weight,
                },
            ));
        }
    }
    Ok((
        TokenData {
            themes,
            space,
            radius,
            types,
        },
        report,
    ))
}

fn pair_json(rows: &[PairRow]) -> serde_json::Value {
    serde_json::Value::Array(rows.iter().map(|row| json!({"theme":row.theme,"fg":row.fg,"bg":row.bg,"use":row.use_,"ratio":row.ratio,"required":row.required,"passed":row.passed})).collect())
}

fn fragment_expand(
    root: &Path,
    path: &Path,
    stack: &mut [PathBuf],
    consumed: &mut BTreeSet<PathBuf>,
    reads: &mut usize,
    remaining: &mut usize,
) -> Result<String, String> {
    if stack.contains(&path.to_path_buf()) {
        return Err(format!("include cycle at {}", path.display()));
    }
    if stack.len() >= MAX_FRAGMENT_DEPTH {
        return Err(format!(
            "fragment nesting exceeds {MAX_FRAGMENT_DEPTH} files"
        ));
    }
    if *reads >= MAX_FRAGMENT_READS {
        return Err(format!("build exceeds {MAX_FRAGMENT_READS} fragment reads"));
    }
    *reads += 1;
    consumed.insert(path.to_path_buf());
    let file = fs::File::open(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(*remaining as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if bytes.len() > *remaining {
        return Err(format!(
            "build exceeds {MAX_FRAGMENT_BYTES} bytes of fragment input"
        ));
    }
    *remaining -= bytes.len();
    let value = String::from_utf8(bytes)
        .map_err(|_| "fragment is not UTF-8".to_owned())?
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let mut result = String::new();
    let mut last = 0;
    for capture in include_re().captures_iter(&value) {
        let m = capture.get(0).unwrap();
        result.push_str(&value[last..m.start()]);
        let relative = &capture[1];
        let candidate = path.parent().unwrap_or(root).join(relative);
        let canonical =
            fs::canonicalize(&candidate).map_err(|_| format!("missing local file: {relative}"))?;
        if !canonical.starts_with(root) {
            return Err(format!("file escapes manifest directory: {relative}"));
        }
        if !canonical.is_file() {
            return Err(format!("missing local file: {relative}"));
        }
        let mut next_stack = stack.to_vec();
        next_stack.push(path.to_path_buf());
        result.push_str(&fragment_expand(
            root,
            &canonical,
            &mut next_stack,
            consumed,
            reads,
            remaining,
        )?);
        last = m.end();
    }
    result.push_str(&value[last..]);
    Ok(result)
}

fn local_path(
    root: &Path,
    parent: &Path,
    value: Option<&Value>,
    label: &str,
) -> Result<PathBuf, String> {
    let relative = value
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("{label} must be nonempty text"))?;
    let path = fs::canonicalize(parent.join(relative))
        .map_err(|_| format!("missing local file: {relative}"))?;
    if !path.starts_with(root) {
        return Err(format!("file escapes manifest directory: {relative}"));
    }
    if !path.is_file() {
        return Err(format!("missing local file: {relative}"));
    }
    Ok(path)
}

fn allowed_tag(tag: &str) -> bool {
    matches!(
        tag,
        "a" | "abbr"
            | "article"
            | "aside"
            | "b"
            | "blockquote"
            | "br"
            | "button"
            | "caption"
            | "code"
            | "dd"
            | "details"
            | "dialog"
            | "div"
            | "dl"
            | "dt"
            | "em"
            | "fieldset"
            | "figcaption"
            | "figure"
            | "footer"
            | "form"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "header"
            | "hr"
            | "i"
            | "input"
            | "label"
            | "legend"
            | "li"
            | "main"
            | "nav"
            | "ol"
            | "option"
            | "p"
            | "pre"
            | "progress"
            | "section"
            | "select"
            | "small"
            | "span"
            | "strong"
            | "summary"
            | "table"
            | "tbody"
            | "td"
            | "textarea"
            | "th"
            | "thead"
            | "time"
            | "tr"
            | "ul"
    )
}

fn named_html_entity(name: &str) -> Option<&'static str> {
    match name {
        "AMP" => Some("&"),
        "amp" => Some("&"),
        "apos" => Some("'"),
        "ast" => Some("*"),
        "bsol" => Some("\\"),
        "colon" => Some(":"),
        "comma" => Some(","),
        "commat" => Some("@"),
        "DiacriticalGrave" => Some("`"),
        "dollar" => Some("$"),
        "emsp" => Some("\u{2003}"),
        "emsp13" => Some("\u{2004}"),
        "emsp14" => Some("\u{2005}"),
        "ensp" => Some("\u{2002}"),
        "equals" => Some("="),
        "excl" => Some("!"),
        "fjlig" => Some("fj"),
        "grave" => Some("`"),
        "GT" => Some(">"),
        "gt" => Some(">"),
        "hairsp" => Some("\u{200a}"),
        "Hat" => Some("^"),
        "lbrace" => Some("{"),
        "lbrack" => Some("["),
        "lcub" => Some("{"),
        "lowbar" => Some("_"),
        "lpar" => Some("("),
        "lsqb" => Some("["),
        "LT" => Some("<"),
        "lt" => Some("<"),
        "MediumSpace" => Some("\u{205f}"),
        "midast" => Some("*"),
        "nbsp" => Some("\u{a0}"),
        "NegativeMediumSpace" => Some("\u{200b}"),
        "NegativeThickSpace" => Some("\u{200b}"),
        "NegativeThinSpace" => Some("\u{200b}"),
        "NegativeVeryThinSpace" => Some("\u{200b}"),
        "NewLine" => Some("\n"),
        "NonBreakingSpace" => Some("\u{a0}"),
        "num" => Some("#"),
        "numsp" => Some("\u{2007}"),
        "percnt" => Some("%"),
        "period" => Some("."),
        "plus" => Some("+"),
        "puncsp" => Some("\u{2008}"),
        "quest" => Some("?"),
        "QUOT" => Some("\""),
        "quot" => Some("\""),
        "rbrace" => Some("}"),
        "rbrack" => Some("]"),
        "rcub" => Some("}"),
        "rpar" => Some(")"),
        "rsqb" => Some("]"),
        "semi" => Some(";"),
        "sol" => Some("/"),
        "Tab" => Some("\t"),
        "thinsp" => Some("\u{2009}"),
        "ThinSpace" => Some("\u{2009}"),
        "UnderBar" => Some("_"),
        "verbar" => Some("|"),
        "vert" => Some("|"),
        "VerticalLine" => Some("|"),
        "VeryThinSpace" => Some("\u{200a}"),
        "ZeroWidthSpace" => Some("\u{200b}"),
        _ => None,
    }
}

fn decode_char_reference(tail: &str) -> Option<(String, usize)> {
    if let Some(after) = tail.strip_prefix("#x").or_else(|| tail.strip_prefix("#X")) {
        let digits = after
            .bytes()
            .take_while(|byte| byte.is_ascii_hexdigit())
            .count();
        if digits == 0 {
            return None;
        }
        let mut consumed = 2 + digits;
        if tail.as_bytes().get(consumed) == Some(&b';') {
            consumed += 1;
        }
        let value = u32::from_str_radix(&after[..digits], 16).ok()?;
        let ch = char::from_u32(value)?;
        return Some((ch.to_string(), consumed));
    }
    if let Some(after) = tail.strip_prefix('#') {
        let digits = after
            .bytes()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        if digits == 0 {
            return None;
        }
        let mut consumed = 1 + digits;
        if tail.as_bytes().get(consumed) == Some(&b';') {
            consumed += 1;
        }
        let value = after[..digits].parse::<u32>().ok()?;
        let ch = char::from_u32(value)?;
        return Some((ch.to_string(), consumed));
    }
    let mut name_end = 0usize;
    let tail_bytes = tail.as_bytes();
    while name_end < tail_bytes.len() && name_end <= 32 {
        let byte = tail_bytes[name_end];
        if byte == b';' {
            let name = &tail[..name_end];
            if let Some(decoded) = named_html_entity(name) {
                return Some((decoded.to_owned(), name_end + 1));
            }
            break;
        }
        if !byte.is_ascii_alphanumeric() {
            break;
        }
        name_end += 1;
    }
    for (name, decoded) in [
        ("AMP", "&"),
        ("amp", "&"),
        ("GT", ">"),
        ("gt", ">"),
        ("LT", "<"),
        ("lt", "<"),
        ("QUOT", "\""),
        ("quot", "\""),
    ] {
        if tail.starts_with(name) {
            let next = tail.as_bytes().get(name.len()).copied();
            if next.is_none_or(|byte| !byte.is_ascii_alphanumeric() && byte != b'=') {
                return Some((decoded.to_owned(), name.len()));
            }
        }
    }
    None
}

fn decode_html_attr(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut index = 0usize;
    while let Some(offset) = value[index..].find('&') {
        let amp = index + offset;
        out.push_str(&value[index..amp]);
        let tail = &value[amp + 1..];
        if let Some((decoded, consumed)) = decode_char_reference(tail) {
            out.push_str(&decoded);
            index = amp + 1 + consumed;
        } else {
            out.push('&');
            index = amp + 1;
        }
    }
    out.push_str(&value[index..]);
    out
}

struct MarkupInfo {
    ids: Vec<String>,
    links: Vec<String>,
    targets: Vec<(String, String)>,
    openers: Vec<String>,
    dialogs: BTreeSet<String>,
}

type ParsedTag = (String, Vec<(String, String)>, usize);

fn parse_start_tag(rest: &str) -> Result<ParsedTag, String> {
    let bytes = rest.as_bytes();
    let mut index = 1;
    let name_start = index;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte.is_ascii_whitespace() || byte == b'/' || byte == b'>' {
            break;
        }
        index += 1;
    }
    if index == name_start {
        return Err("invalid HTML tag".into());
    }
    let tag = rest[name_start..index].to_ascii_lowercase();
    let mut attrs = Vec::new();
    let mut seen_names = HashSet::new();
    loop {
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= bytes.len() {
            return Err("unterminated HTML tag".into());
        }
        if bytes[index] == b'>' {
            return Ok((tag, attrs, index + 1));
        }
        if bytes[index] == b'/' {
            index += 1;
            continue;
        }
        let attr_start = index;
        while index < bytes.len() {
            let byte = bytes[index];
            if byte.is_ascii_whitespace() || byte == b'=' || byte == b'/' || byte == b'>' {
                break;
            }
            index += 1;
        }
        if index == attr_start {
            return Err("invalid HTML attribute".into());
        }
        let name = rest[attr_start..index].to_ascii_lowercase();
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        let mut value = String::new();
        if index < bytes.len() && bytes[index] == b'=' {
            index += 1;
            while index < bytes.len() && bytes[index].is_ascii_whitespace() {
                index += 1;
            }
            if index >= bytes.len() {
                return Err("unterminated HTML tag".into());
            }
            let byte = bytes[index];
            if byte == b'"' || byte == b'\'' {
                index += 1;
                let value_start = index;
                while index < bytes.len() && bytes[index] != byte {
                    index += 1;
                }
                if index >= bytes.len() {
                    return Err("unterminated HTML attribute".into());
                }
                value = rest[value_start..index].to_owned();
                index += 1;
            } else if byte != b'>' {
                let value_start = index;
                while index < bytes.len() {
                    let current = bytes[index];
                    if current.is_ascii_whitespace() || current == b'>' {
                        break;
                    }
                    index += 1;
                }
                value = rest[value_start..index].to_owned();
            }
        }
        if !seen_names.insert(name.clone()) {
            return Err("duplicate HTML attribute".into());
        }
        attrs.push((name, decode_html_attr(&value)));
    }
}

fn scan_markup(markup: &str) -> Result<MarkupInfo, String> {
    let mut info = MarkupInfo {
        ids: Vec::new(),
        links: Vec::new(),
        targets: Vec::new(),
        openers: Vec::new(),
        dialogs: BTreeSet::new(),
    };
    let bytes = markup.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let Some(offset) = markup[index..].find('<') else {
            break;
        };
        let start = index + offset;
        let rest = &markup[start..];
        if let Some(comment) = rest.strip_prefix("<!--") {
            let end = comment.find("-->").ok_or("unterminated HTML comment")?;
            let data = &comment[..end];
            if data.starts_with('>') || data.starts_with("->") || data.contains("--!>") {
                return Err("malformed HTML comment".into());
            }
            index = start + 4 + end + 3;
            continue;
        }
        if rest.starts_with("<!") || rest.starts_with("<?") {
            let end = rest.find('>').ok_or("unterminated HTML declaration")?;
            index = start + end + 1;
            continue;
        }
        if let Some(after) = rest.strip_prefix("</") {
            let is_end_tag = after
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_alphabetic());
            if !is_end_tag {
                index = start + 1;
                continue;
            }
            let end = rest.find('>').ok_or("unterminated HTML tag")?;
            index = start + end + 1;
            continue;
        }
        let starts_tag = rest
            .chars()
            .nth(1)
            .is_some_and(|ch| ch.is_ascii_alphabetic());
        if !starts_tag {
            index = start + 1;
            continue;
        }
        let (tag, attrs, consumed) = parse_start_tag(rest)?;
        index = start + consumed;
        if !allowed_tag(&tag) {
            return Err(format!("unsupported active/embedded tag: {tag}"));
        }
        let attr = |name: &str| {
            attrs
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.as_str())
        };
        for (key, value) in &attrs {
            if key.starts_with("on")
                || matches!(
                    key.as_str(),
                    "src"
                        | "srcset"
                        | "srcdoc"
                        | "action"
                        | "formaction"
                        | "target"
                        | "contenteditable"
                        | "autofocus"
                )
            {
                return Err(format!("unsupported HTML attribute: {key}"));
            }
            if key == "id" {
                let id = name_value(Some(&Value::String(value.clone())), "HTML id")?;
                if id.starts_with("gallery-") {
                    return Err("gallery- is a reserved ID prefix".into());
                }
                info.ids.push(id);
            }
            if key == "href" {
                if !value.starts_with('#') {
                    return Err("links must be local hash links".into());
                }
                info.links.push(value[1..].to_owned());
            }
            if key == "style" && css_bad_re().is_match(value) {
                return Err("CSS must be local and contain no imports, URLs, expressions, or closing style tags".into());
            }
            if key == "data-dialog-open" {
                info.openers.push(name_value(
                    Some(&Value::String(value.clone())),
                    "dialog target",
                )?);
            }
            if key == "data-goto" || key == "data-state-to" {
                info.targets.push((
                    key.clone(),
                    text(Some(&Value::String(value.clone())), key)?.to_owned(),
                ));
            }
        }
        if tag == "dialog" {
            let id = attr("id").ok_or("dialog needs a unique id")?.to_owned();
            info.dialogs.insert(id);
        }
        if tag == "form" && attr("method") != Some("dialog") {
            return Err("only native dialog forms are supported".into());
        }
    }
    Ok(info)
}
fn html_escape(value: &str) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(ch),
        }
    }
    out
}
fn base64(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let triple = ((chunk[0] as u32) << 16)
            | ((chunk.get(1).copied().unwrap_or(0) as u32) << 8)
            | chunk.get(2).copied().unwrap_or(0) as u32;
        out.push(TABLE[((triple >> 18) & 63) as usize] as char);
        out.push(TABLE[((triple >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

struct Entry {
    route: String,
    title: String,
    label: String,
    purpose: String,
    trigger: String,
    kind: String,
    markup: String,
}

fn resolve_output_path(output: &Path) -> Result<PathBuf, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("cannot resolve output path: {e}"))?;
    let joined = if output.is_absolute() {
        output.to_path_buf()
    } else {
        cwd.join(output)
    };
    let mut ancestor = joined.as_path();
    loop {
        match fs::symlink_metadata(ancestor) {
            Ok(_) => break,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                ancestor = ancestor
                    .parent()
                    .ok_or_else(|| "output must name a file".to_owned())?;
            }
            Err(error) => return Err(format!("cannot resolve output path: {error}")),
        }
    }
    let canonical =
        fs::canonicalize(ancestor).map_err(|e| format!("cannot resolve output path: {e}"))?;
    let suffix = joined
        .strip_prefix(ancestor)
        .map_err(|_| "cannot resolve output path".to_owned())?;
    if suffix.components().next().is_some() && !canonical.is_dir() {
        return Err("output parent is not a directory".into());
    }
    let mut resolved = canonical;
    let mut appended = 0usize;
    for component in suffix.components() {
        match component {
            Component::Normal(part) => {
                resolved.push(part);
                appended += 1;
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if appended > 0 {
                    resolved.pop();
                    appended -= 1;
                } else {
                    resolved.pop();
                }
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err("cannot resolve output path".into());
            }
        }
    }
    match fs::symlink_metadata(&resolved) {
        Ok(metadata) => {
            if metadata.is_dir() {
                return Err("output path must name a file, not a directory".into());
            }
            if !metadata.file_type().is_file() {
                return Err("output path must name a regular file".into());
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("cannot inspect output path: {error}")),
    }
    Ok(resolved)
}

fn package_root_for_template(template: &Path) -> Option<PathBuf> {
    let prototype = template.parent()?;
    if prototype.file_name()? != "prototype" {
        return None;
    }
    let assets = prototype.parent()?;
    if assets.file_name()? != "assets" {
        return None;
    }
    let skill = assets.parent()?;
    (skill.file_name()? == "ui-design-web").then(|| skill.to_path_buf())
}

static TEMP_OUTPUT_COUNTER: AtomicU64 = AtomicU64::new(0);

fn write_output(output: &Path, rendered: &str) -> Result<(), String> {
    use std::hash::{BuildHasher, Hasher};

    let parent = output
        .parent()
        .ok_or_else(|| "output parent missing".to_owned())?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let pid = std::process::id();
    let mut created = None;
    for _ in 0..16 {
        let sequence = TEMP_OUTPUT_COUNTER.fetch_add(1, Ordering::Relaxed);
        let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
        hasher.write_u64(sequence);
        let random = hasher.finish();
        let candidate = parent.join(format!(".prototype-{pid}-{random:016x}.tmp"));
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => {
                created = Some((candidate, file));
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.to_string()),
        }
    }
    let Some((staged, mut file)) = created else {
        return Err("cannot create temporary output file".into());
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = file.set_permissions(fs::Permissions::from_mode(0o600));
    }
    let write_result = file
        .write_all(rendered.as_bytes())
        .and_then(|_| file.sync_all());
    drop(file);
    if let Err(error) = write_result {
        let _ = fs::remove_file(&staged);
        return Err(error.to_string());
    }
    if let Err(error) = fs::rename(&staged, output) {
        let _ = fs::remove_file(&staged);
        return Err(error.to_string());
    }
    Ok(())
}

fn build(manifest: &Path, output: &Path, template_path: &Path) -> Result<(usize, usize), String> {
    let manifest = fs::canonicalize(manifest)
        .map_err(|e| format!("cannot read {}: {e}", manifest.display()))?;
    let template_file = fs::canonicalize(template_path).map_err(|e| {
        format!(
            "cannot read viewer template {}: {e}",
            template_path.display()
        )
    })?;
    let protected_package = package_root_for_template(&template_file);
    let root = manifest.parent().unwrap().to_path_buf();
    let data = read_json(&manifest)?;
    let fields = obj(&data, &manifest.display().to_string())?;
    let title = text(get(fields, "title"), "title")?.to_owned();
    let language = match get(fields, "language") {
        None => "en".to_owned(),
        Some(Value::String(value)) => value.clone(),
        Some(_) => return Err("invalid document language".into()),
    };
    if !Regex::new(r"^[A-Za-z0-9-]+$").unwrap().is_match(&language) {
        return Err("invalid document language".into());
    }
    let token_path = local_path(&root, &root, get(fields, "tokens"), "tokens")?;
    let mut consumed = BTreeSet::new();
    consumed.insert(manifest.clone());
    consumed.insert(token_path.clone());
    consumed.insert(template_file.clone());
    let (tokens, report) = load_tokens(&token_path)?;
    if report.iter().any(|row| !row.passed) {
        return Err("declared contrast pair failed; inspect check output".into());
    }
    let widths: Vec<i64> = match get(fields, "widths") {
        Some(v) => {
            let items = arr(v, "widths")?;
            if items.is_empty() {
                return Err("widths must be a nonempty list".into());
            }
            let mut out = Vec::new();
            for item in items {
                let w = match item {
                    Value::Number(s) => s.parse::<i64>().ok(),
                    _ => None,
                }
                .ok_or("widths must be integer CSS pixels between 240 and 3840")?;
                if !(240..=3840).contains(&w) {
                    return Err("widths must be integer CSS pixels between 240 and 3840".into());
                }
                if out.contains(&w) {
                    return Err("duplicate widths".into());
                }
                out.push(w);
            }
            out
        }
        None => vec![360, 840],
    };
    let mut reads = 0usize;
    let mut remaining = MAX_FRAGMENT_BYTES;
    let mut stack = Vec::new();
    let mut css = String::new();
    if let Some(styles) = get(fields, "css") {
        for item in arr(styles, "css")? {
            let path = local_path(&root, &root, Some(item), "css path")?;
            let expanded = fragment_expand(
                &root,
                &path,
                &mut stack,
                &mut consumed,
                &mut reads,
                &mut remaining,
            )?;
            if css_bad_re().is_match(&expanded) {
                return Err("CSS must be local and contain no imports, URLs, expressions, or closing style tags".into());
            }
            if !css.is_empty() {
                css.push('\n');
            }
            css.push_str(&expanded);
        }
    }
    let screens = arr(
        get(fields, "screens").ok_or("screens must be a nonempty list")?,
        "screens",
    )?;
    if screens.is_empty() {
        return Err("screens must be a nonempty list".into());
    }
    let mut entries: Vec<Entry> = Vec::new();
    let mut all_ids = Vec::new();
    let mut links: Vec<(String, BTreeSet<String>, String)> = Vec::new();
    let mut targets: Vec<(String, String, String)> = Vec::new();
    let mut routes_seen = BTreeSet::new();
    let mut screen_ids = BTreeSet::new();
    for screen in screens {
        let so = obj(screen, "screen")?;
        let sid = name_value(get(so, "id"), "screen id")?;
        if !screen_ids.insert(sid.clone()) {
            return Err(format!("duplicate screen id {sid}"));
        }
        let title = text(get(so, "title"), "screen title")?.to_owned();
        let purpose = text(get(so, "purpose"), "screen purpose")?.to_owned();
        let kind = match get(so, "kind") {
            None => "feature".to_owned(),
            Some(Value::String(value)) => value.clone(),
            Some(_) => return Err("unknown screen kind".into()),
        };
        if !matches!(kind.as_str(), "feature" | "component" | "shell" | "system") {
            return Err("unknown screen kind".into());
        }
        let states = arr(
            get(so, "states").ok_or_else(|| format!("{sid} needs states"))?,
            "states",
        )?;
        if states.is_empty() {
            return Err(format!("{sid} needs states"));
        }
        for state in states {
            let st = obj(state, "state")?;
            let state_id = name_value(get(st, "id"), "state id")?;
            let route = format!("{sid}/{state_id}");
            if !routes_seen.insert(route.clone()) {
                return Err(format!("duplicate route {route}"));
            }
            let label = text(get(st, "label"), "state label")?.to_owned();
            let trigger = text(get(st, "trigger"), "state trigger")?.to_owned();
            let html_path = local_path(&root, &root, get(st, "html"), "html path")?;
            let mut stack = Vec::new();
            let markup = fragment_expand(
                &root,
                &html_path,
                &mut stack,
                &mut consumed,
                &mut reads,
                &mut remaining,
            )?;
            let info = scan_markup(&markup)?;
            for opener in &info.openers {
                if !info.dialogs.contains(opener) {
                    return Err(format!("dialog target missing from {route}"));
                }
            }
            all_ids.extend(info.ids.clone());
            let local_allowed: BTreeSet<String> = info
                .ids
                .iter()
                .filter(|id| !info.dialogs.contains(*id))
                .cloned()
                .collect();
            for link in &info.links {
                links.push((route.clone(), local_allowed.clone(), link.clone()));
            }
            for (key, value) in &info.targets {
                targets.push((route.clone(), key.clone(), value.clone()));
            }
            entries.push(Entry {
                route,
                title: title.clone(),
                label,
                purpose: purpose.clone(),
                trigger,
                kind: kind.clone(),
                markup,
            });
        }
    }
    if all_ids.len() != all_ids.iter().collect::<BTreeSet<_>>().len() {
        return Err("duplicate HTML ids across gallery states".into());
    }
    let authored = format!(
        "{css}\n{}",
        entries
            .iter()
            .map(|e| e.markup.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    );
    let theme_names: Vec<String> = tokens.themes.iter().map(|(t, _)| t.clone()).collect();
    for capture in var_color_re().captures_iter(&authored) {
        let variable = &capture[1];
        for (_, roles) in &tokens.themes {
            if !roles.iter().any(|(name, _)| name == variable) {
                return Err(format!(
                    "color role {variable} used in markup/CSS is missing from a theme"
                ));
            }
        }
    }
    for group in ["space", "radius", "type"] {
        let re = Regex::new(&format!("var\\(\\s*--{}-([A-Za-z][A-Za-z0-9_-]*)", group)).unwrap();
        for capture in re.captures_iter(&authored) {
            let variable = &capture[1];
            let exists = match group {
                "space" => tokens.space.iter().any(|(n, _)| n == variable),
                "radius" => tokens.radius.iter().any(|(n, _)| n == variable),
                _ => tokens.types.iter().any(|(n, _)| n == variable),
            };
            if !exists {
                return Err(format!("undefined {group} token {variable}"));
            }
        }
    }
    let routes: BTreeSet<String> = entries.iter().map(|e| e.route.clone()).collect();
    for (origin, key, value) in &targets {
        let target = if key == "data-goto" {
            value.clone()
        } else {
            format!("{}/{}", origin.split('/').next().unwrap_or(""), value)
        };
        if !routes.contains(&target) {
            return Err(format!("invalid navigation target {target}"));
        }
    }
    for (origin, local_ids, link) in &links {
        if !routes.contains(link) && !local_ids.contains(link) {
            return Err(format!(
                "invalid local link #{link} in {origin}; cross-state links must use screen/state routes and dialogs need data-dialog-open"
            ));
        }
    }
    let output = resolve_output_path(output)?;
    if consumed.contains(&output) {
        return Err("output would overwrite an input".into());
    }
    if protected_package
        .as_ref()
        .is_some_and(|package| output.starts_with(package))
    {
        return Err("write generated output in the target project, not the skill package".into());
    }
    let template = fs::read_to_string(&template_file).map_err(|e| {
        format!(
            "cannot read viewer template {}: {e}",
            template_file.display()
        )
    })?;
    let scripts: Vec<&str> = script_re()
        .captures_iter(&template)
        .map(|c| c.get(1).unwrap().as_str())
        .collect();
    if scripts.len() != 1 {
        return Err("viewer template must have one bundled executable script".into());
    }
    let viewer_hash = base64(&Sha256::digest(scripts[0].as_bytes()));
    let mut token_css = String::new();
    for (theme, roles) in &tokens.themes {
        let mut values: Vec<String> = roles
            .iter()
            .map(|(k, v)| format!("--color-{k}:{v}"))
            .collect();
        for (k, v) in &tokens.space {
            values.push(format!("--space-{k}:{}px", v.text));
        }
        for (k, v) in &tokens.radius {
            values.push(format!("--radius-{k}:{}px", v.text));
        }
        for (k, t) in &tokens.types {
            values.push(format!(
                "--type-{k}:{} {}px/{} {}",
                t.weight.text, t.size.text, t.line.text, t.family
            ));
        }
        if !token_css.is_empty() {
            token_css.push('\n');
        }
        token_css.push_str(&format!(
            "[data-theme=\"{theme}\"] .specimen{{{}}}",
            values.join(";")
        ));
    }
    let options = entries
        .iter()
        .map(|e| {
            format!(
                "<option value=\"{}\">{} — {}</option>",
                html_escape(&e.route),
                html_escape(&e.title),
                html_escape(&e.label)
            )
        })
        .collect::<Vec<_>>()
        .join("");
    let states_html = entries.iter().map(|e| format!("<section class=\"gallery-state\" data-route=\"{}\" hidden><h2>{} — {}</h2><p>{} · {}</p><p>Trigger: {}</p><div class=\"gallery-frame\"><div class=\"specimen\">{}</div></div></section>", html_escape(&e.route), html_escape(&e.title), html_escape(&e.label), html_escape(&e.kind), html_escape(&e.purpose), html_escape(&e.trigger), e.markup)).collect::<Vec<_>>().join("");
    let pairs_html = report
        .iter()
        .map(|r| {
            format!(
                "<tr><td>{}</td><td>{} / {}</td><td>{}</td><td>{:.4}:1</td><td>{:.1}:1</td></tr>",
                html_escape(&r.theme),
                html_escape(&r.fg),
                html_escape(&r.bg),
                html_escape(&r.use_),
                r.ratio,
                r.required
            )
        })
        .collect::<Vec<_>>()
        .join("");
    let roles_html = tokens.themes.iter().flat_map(|(theme, roles)| roles.iter().map(move |(role, value)| format!("<tr><td>{}</td><td>{}</td><td><span style=\"display:inline-block;width:2rem;height:1rem;background:{}\"></span> {}</td></tr>", html_escape(theme), html_escape(role), html_escape(value), html_escape(value)))).collect::<Vec<_>>().join("");
    let scales_html = tokens
        .space
        .iter()
        .map(|(k, v)| format!("<p>space / {}: {}px</p>", html_escape(k), v.text))
        .chain(
            tokens
                .radius
                .iter()
                .map(|(k, v)| format!("<p>radius / {}: {}px</p>", html_escape(k), v.text)),
        )
        .collect::<Vec<_>>()
        .join("");
    let typography = tokens
        .types
        .iter()
        .map(|(k, t)| {
            format!(
                "<p style=\"font:{} {}px/{} {}\">{} — Sample text 0123456789</p>",
                t.weight.text,
                t.size.text,
                t.line.text,
                html_escape(&t.family),
                html_escape(k)
            )
        })
        .collect::<Vec<_>>()
        .join("");
    let json_string_list = |items: Vec<String>| {
        items
            .iter()
            .map(|item| serde_json::to_string(item).unwrap_or_else(|_| "\"\"".into()))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let config = format!(
        "{{\"routes\": [{}], \"themes\": [{}], \"widths\": [{}]}}",
        json_string_list(entries.iter().map(|e| e.route.clone()).collect()),
        json_string_list(theme_names.clone()),
        widths
            .iter()
            .map(|w| w.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    )
    .replace('<', "\\u003c")
    .replace('&', "\\u0026");
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    map.insert("language".into(), language);
    map.insert("title".into(), html_escape(&title));
    map.insert("css".into(), format!("{token_css}\n{css}"));
    map.insert("options".into(), options);
    map.insert("viewerhash".into(), viewer_hash);
    map.insert(
        "themes".into(),
        theme_names
            .iter()
            .map(|t| format!("<option>{}</option>", html_escape(t)))
            .collect(),
    );
    map.insert(
        "widths".into(),
        widths
            .iter()
            .map(|w| format!("<option>{w}</option>"))
            .collect(),
    );
    map.insert("states".into(), states_html);
    map.insert("pairs".into(), pairs_html);
    map.insert("roles".into(), roles_html);
    map.insert("scales".into(), scales_html);
    map.insert("typography".into(), typography);
    map.insert("config".into(), config);
    let mut rendered = String::new();
    let mut last = 0;
    for capture in placeholder_re().captures_iter(&template) {
        let m = capture.get(0).unwrap();
        rendered.push_str(&template[last..m.start()]);
        let key = &capture[1];
        let value = map
            .get(key)
            .ok_or_else(|| format!("unknown viewer placeholder: {key}"))?;
        rendered.push_str(value);
        last = m.end();
    }
    rendered.push_str(&template[last..]);
    write_output(&output, &rendered)?;
    Ok((entries.len(), report.len()))
}

fn discover_template(
    explicit: Option<&str>,
    project: Option<&str>,
    manifest: &Path,
) -> Option<PathBuf> {
    if let Some(path) = explicit {
        return Some(PathBuf::from(path));
    }
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Some(p) = project {
        roots.push(PathBuf::from(p));
    }
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd);
    }
    if let Some(parent) = manifest.parent() {
        roots.push(parent.to_path_buf());
    }
    for root in roots {
        for candidate in [
            root.join("skills/ui-design-web/assets/prototype/viewer.html"),
            root.join(".agents/skills/ui-design-web/assets/prototype/viewer.html"),
        ] {
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

pub fn cli(args: &[String]) -> i32 {
    let json_requested = crate::factory::json_requested(args);
    let usage_line = "pro5 prototype check <tokens...> | pro5 prototype build <manifest> <output> [--template PATH] [--project ROOT] [--json]";
    if args.iter().any(|value| value == "--help" || value == "-h") {
        println!("usage: {usage_line}");
        return 0;
    }
    let usage_msg = |message: &str, command: &str| -> i32 {
        if json_requested {
            eprintln!(
                "{}",
                serde_json::json!({"schema_version": 1, "command": command, "error": {"code": "usage_error", "message": message}})
            );
        } else {
            eprintln!("usage: {message}");
        }
        2
    };
    let arg_msg = |message: &str, command: &str| -> i32 {
        if json_requested {
            eprintln!(
                "{}",
                serde_json::json!({"schema_version": 1, "command": command, "error": {"code": "usage_error", "message": message}})
            );
        } else {
            eprintln!("error: {message}");
        }
        2
    };
    let fail_msg = |message: &str, command: &str| -> i32 {
        if json_requested {
            eprintln!(
                "{}",
                serde_json::json!({"schema_version": 1, "command": command, "error": {"code": "invalid_content", "message": message}})
            );
        } else {
            eprintln!("error: {message}");
        }
        1
    };
    if args.is_empty() {
        return usage_msg(usage_line, "prototype");
    }
    let command = args[0].as_str();
    if !["check", "build"].contains(&command) {
        let message = if command.starts_with('-') {
            "missing command"
        } else {
            usage_line
        };
        return usage_msg(message, "prototype");
    }
    let full = format!("prototype {command}");
    let mut template: Option<String> = None;
    let mut project: Option<String> = None;
    let mut positional: Vec<String> = Vec::new();
    let json_out = json_requested;
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => {}
            "--template" => {
                index += 1;
                match args.get(index).filter(|v| !v.starts_with("--")) {
                    Some(v) => template = Some(v.clone()),
                    None => return arg_msg("--template requires a value", &full),
                }
            }
            "--project" => {
                index += 1;
                match args.get(index).filter(|v| !v.starts_with("--")) {
                    Some(v) => project = Some(v.clone()),
                    None => return arg_msg("--project requires a value", &full),
                }
            }
            other if other.starts_with("--") => {
                return arg_msg(&format!("unexpected argument: {other}"), &full);
            }
            other => positional.push(other.to_owned()),
        }
        index += 1;
    }
    if command == "check" {
        if positional.is_empty() {
            return arg_msg("provide at least one tokens file", &full);
        }
        let mut passed = true;
        let mut results = Vec::new();
        for filename in &positional {
            match load_tokens(Path::new(filename)) {
                Ok((_, rows)) => {
                    passed = passed && rows.iter().all(|r| r.passed);
                    results.push((filename.clone(), rows));
                }
                Err(message) => return fail_msg(&message, &full),
            }
        }
        if json_out {
            println!(
                "{}",
                serde_json::json!({"schema_version":1,"command":"prototype check","data":{"passed":passed,"files":results.iter().map(|(f, rows)| json!({"file":f,"scope":"declared token pairs only","pairs":pair_json(rows)})).collect::<Vec<_>>()}})
            );
        } else {
            for (filename, rows) in &results {
                println!("{}", serde_json::to_string_pretty(&json!({"file":filename,"scope":"declared token pairs only","pairs":pair_json(rows)})).unwrap());
            }
        }
        return if passed { 0 } else { 1 };
    }
    if positional.len() != 2 {
        return usage_msg(
            "pro5 prototype build <manifest> <output> [--template PATH]",
            &full,
        );
    }
    let manifest = Path::new(&positional[0]);
    let output = Path::new(&positional[1]);
    let Some(template_path) = discover_template(template.as_deref(), project.as_deref(), manifest)
    else {
        return fail_msg("viewer template not found; pass --template", &full);
    };
    match build(manifest, output, &template_path) {
        Ok((count, pairs)) => {
            if json_out {
                println!(
                    "{}",
                    serde_json::json!({"schema_version":1,"command":"prototype build","data":{"output":output.to_string_lossy(),"states":count,"pairs":pairs}})
                );
            } else {
                println!(
                    "Built {}: {count} states; {pairs} declared token pairs checked. Native/runtime behavior remains unverified.",
                    output.display()
                );
            }
            0
        }
        Err(message) => fail_msg(&message, &full),
    }
}
