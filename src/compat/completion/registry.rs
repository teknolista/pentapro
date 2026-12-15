//! Typed view of the pinned completion command registry.

use super::assets::COMMAND_REGISTRY_JSON;
use serde::Deserialize;

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct Command {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, rename = "acceptsPositional")]
    pub accepts_positional: bool,
    #[serde(default, rename = "positionalType")]
    pub positional_type: Option<String>,
    #[serde(default)]
    pub positionals: Vec<Positional>,
    #[serde(default)]
    pub flags: Vec<Flag>,
    #[serde(default)]
    pub subcommands: Vec<Command>,
    #[serde(default)]
    pub hidden: bool,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct Positional {
    pub name: String,
    #[serde(default)]
    pub r#type: Option<String>,
    #[serde(default)]
    pub optional: bool,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct Flag {
    pub name: String,
    #[serde(default)]
    pub short: Option<String>,
    #[serde(default, rename = "takesValue")]
    pub takes_value: bool,
    #[serde(default)]
    pub values: Vec<String>,
    #[serde(default)]
    pub hidden: bool,
}

pub fn commands() -> Vec<Command> {
    serde_json::from_str(COMMAND_REGISTRY_JSON).expect("embedded completion registry parses")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_has_the_pinned_top_level_commands() {
        let commands = commands();
        assert_eq!(commands.len(), 26);
        for name in [
            "init",
            "update",
            "version",
            "completion",
            "config",
            "show",
            "lifecycle",
            "preset",
            "store",
        ] {
            assert!(
                commands.iter().any(|command| command.name == name),
                "{name}"
            );
        }
        let completion = commands
            .iter()
            .find(|command| command.name == "completion")
            .unwrap();
        assert_eq!(
            completion
                .subcommands
                .iter()
                .map(|command| command.name.as_str())
                .collect::<Vec<_>>(),
            ["generate", "install", "uninstall"]
        );
    }

    #[test]
    fn flags_keep_values_and_shorts() {
        let commands = commands();
        let show = commands
            .iter()
            .find(|command| command.name == "show")
            .unwrap();
        let flag = show
            .flags
            .iter()
            .find(|flag| flag.name == "requirement")
            .unwrap();
        assert_eq!(flag.short.as_deref(), Some("r"));
        assert!(flag.takes_value);
        let kind = show.flags.iter().find(|flag| flag.name == "type").unwrap();
        assert_eq!(kind.values, ["change", "spec"]);
    }
}
