//! Minimal insertion-order-preserving JSON value for the global config.
//!
//! `serde_json::Map` sorts keys, but the pinned global-config bytes preserve
//! the file's key order. The strict validator stays `serde_json`; saphyr
//! (already a dependency for YAML) parses the same JSON into an ordered tree.

use saphyr::{LoadableYamlNode, Scalar, Yaml};
use serde_json::Number;

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(Number),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    /// Parse strict JSON (validated by `serde_json`) while retaining object
    /// insertion order.
    pub fn parse(source: &str) -> Result<Self, String> {
        serde_json::from_str::<serde_json::Value>(source).map_err(|error| error.to_string())?;
        let documents = Yaml::load_from_str(source).map_err(|error| error.to_string())?;
        let document = documents
            .into_iter()
            .next()
            .ok_or_else(|| "empty document".to_owned())?;
        from_yaml(document)
    }

    pub fn object(entries: Vec<(String, Json)>) -> Self {
        Self::Object(entries)
    }

    pub fn as_object(&self) -> Option<&[(String, Json)]> {
        match self {
            Self::Object(entries) => Some(entries),
            _ => None,
        }
    }

    pub fn as_object_mut(&mut self) -> Option<&mut Vec<(String, Json)>> {
        match self {
            Self::Object(entries) => Some(entries),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    /// Insert or replace a key. Replacing keeps the original position, which
    /// is what JavaScript object assignment does.
    pub fn insert(&mut self, key: impl Into<String>, value: Json) -> Option<Json> {
        let key = key.into();
        let entries = self.as_object_mut()?;
        if let Some((_, existing)) = entries.iter_mut().find(|(name, _)| *name == key) {
            return Some(std::mem::replace(existing, value));
        }
        entries.push((key, value));
        None
    }

    pub fn get(&self, key: &str) -> Option<&Json> {
        self.as_object()?
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut Json> {
        self.as_object_mut()?
            .iter_mut()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }

    pub fn remove(&mut self, key: &str) -> Option<Json> {
        let entries = self.as_object_mut()?;
        let index = entries.iter().position(|(name, _)| name == key)?;
        Some(entries.remove(index).1)
    }

    /// `config get` rendering: objects and arrays compact, scalars raw.
    pub fn to_compact(&self) -> String {
        let mut output = String::new();
        write_compact(self, &mut output);
        output
    }

    /// Two-space JSON with no trailing newline.
    pub fn to_pretty(&self) -> String {
        let mut output = String::new();
        write_pretty(self, 0, &mut output);
        output
    }

    /// JavaScript `String(value)` for the simple `config get` scalars.
    pub fn to_js_string(&self) -> String {
        match self {
            Self::Null => "null".to_owned(),
            Self::Bool(value) => value.to_string(),
            Self::Number(value) => value.to_string(),
            Self::String(value) => value.clone(),
            Self::Array(values) => values
                .iter()
                .map(|value| match value {
                    Self::Null => String::new(),
                    other => other.to_js_string(),
                })
                .collect::<Vec<_>>()
                .join(","),
            Self::Object(_) => "[object Object]".to_owned(),
        }
    }
}

fn from_yaml(node: Yaml<'_>) -> Result<Json, String> {
    match node {
        Yaml::Value(Scalar::Null) => Ok(Json::Null),
        Yaml::Value(Scalar::Boolean(value)) => Ok(Json::Bool(value)),
        Yaml::Value(Scalar::Integer(value)) => Ok(Json::Number(Number::from(value))),
        Yaml::Value(Scalar::FloatingPoint(value)) => {
            let value = value.into_inner();
            let integral = value.is_finite()
                && value.fract() == 0.0
                && value >= i64::MIN as f64
                && value <= i64::MAX as f64;
            let number = if integral {
                Number::from(value as i64)
            } else {
                Number::from_f64(value).ok_or_else(|| "unsupported number".to_owned())?
            };
            Ok(Json::Number(number))
        }
        Yaml::Value(Scalar::String(value)) => Ok(Json::String(value.into_owned())),
        Yaml::Sequence(values) => values
            .into_iter()
            .map(from_yaml)
            .collect::<Result<Vec<_>, _>>()
            .map(Json::Array),
        Yaml::Mapping(entries) => {
            let mut output = Vec::with_capacity(entries.len());
            for (key, value) in entries {
                let key = match key {
                    Yaml::Value(Scalar::String(value)) => value.into_owned(),
                    Yaml::Representation(value, _, _) => value.into_owned(),
                    Yaml::Tagged(_, inner) => match *inner {
                        Yaml::Value(Scalar::String(value)) => value.into_owned(),
                        _ => return Err("object keys must be strings".to_owned()),
                    },
                    _ => return Err("object keys must be strings".to_owned()),
                };
                output.push((key, from_yaml(value)?));
            }
            Ok(Json::Object(output))
        }
        Yaml::Tagged(_, inner) => from_yaml(*inner),
        Yaml::Representation(_, _, _) | Yaml::Alias(_) | Yaml::BadValue => {
            Err("unsupported JSON scalar".to_owned())
        }
    }
}

fn write_compact(value: &Json, output: &mut String) {
    match value {
        Json::Null => output.push_str("null"),
        Json::Bool(value) => output.push_str(if *value { "true" } else { "false" }),
        Json::Number(value) => output.push_str(&value.to_string()),
        Json::String(value) => output.push_str(&quote(value)),
        Json::Array(values) => {
            output.push('[');
            for (index, value) in values.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                write_compact(value, output);
            }
            output.push(']');
        }
        Json::Object(entries) => {
            output.push('{');
            for (index, (key, value)) in entries.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                output.push_str(&quote(key));
                output.push(':');
                write_compact(value, output);
            }
            output.push('}');
        }
    }
}

fn write_pretty(value: &Json, indent: usize, output: &mut String) {
    match value {
        Json::Array(values) if values.is_empty() => output.push_str("[]"),
        Json::Object(entries) if entries.is_empty() => output.push_str("{}"),
        Json::Array(values) => {
            output.push_str("[\n");
            for (index, value) in values.iter().enumerate() {
                output.push_str(&"  ".repeat(indent + 1));
                write_pretty(value, indent + 1, output);
                if index + 1 < values.len() {
                    output.push(',');
                }
                output.push('\n');
            }
            output.push_str(&"  ".repeat(indent));
            output.push(']');
        }
        Json::Object(entries) => {
            output.push_str("{\n");
            for (index, (key, value)) in entries.iter().enumerate() {
                output.push_str(&"  ".repeat(indent + 1));
                output.push_str(&quote(key));
                output.push_str(": ");
                write_pretty(value, indent + 1, output);
                if index + 1 < entries.len() {
                    output.push(',');
                }
                output.push('\n');
            }
            output.push_str(&"  ".repeat(indent));
            output.push('}');
        }
        other => write_compact(other, output),
    }
}

fn quote(value: &str) -> String {
    serde_json::to_string(value).expect("string serialization")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_pretty_preserve_object_order() {
        let value = Json::parse(r#"{"featureFlags":{},"profile":"core","zeta":1,"alpha":2}"#)
            .expect("valid json");
        assert_eq!(
            value.to_pretty(),
            "{\n  \"featureFlags\": {},\n  \"profile\": \"core\",\n  \"zeta\": 1,\n  \"alpha\": 2\n}"
        );
    }

    #[test]
    fn replace_keeps_position_and_remove_drops_key() {
        let mut value = Json::parse(r#"{"a":1,"b":2}"#).unwrap();
        value.insert("a", Json::Bool(true));
        assert_eq!(value.to_compact(), r#"{"a":true,"b":2}"#);
        assert_eq!(value.remove("a"), Some(Json::Bool(true)));
        assert_eq!(value.to_compact(), r#"{"b":2}"#);
    }

    #[test]
    fn arrays_and_scalars_round_trip() {
        let value =
            Json::parse(r#"{"a":[1,true,null,"x"],"b":1.5,"c":1000.0}"#).expect("valid json");
        assert_eq!(
            value.to_compact(),
            r#"{"a":[1,true,null,"x"],"b":1.5,"c":1000}"#
        );
    }

    #[test]
    fn invalid_json_is_rejected() {
        assert!(Json::parse("{ not json").is_err());
        assert!(Json::parse("{").is_err());
    }
}
