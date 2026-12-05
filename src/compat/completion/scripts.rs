//! Engine-native completion script generation.
//!
//! The scripts target `pentapro`, understand the native command tree and the
//! `compat openspec` subtree, and call the hidden `__complete` resolver for
//! dynamic ids. They are not byte-equal to the oracle's single-command scripts
//! (I5-D-11); command/flag coverage follows the pinned registry asset.

use super::registry::{self, Command, Flag, Positional};

#[derive(Debug, Clone)]
struct Node {
    name: String,
    flags: Vec<Flag>,
    positionals: Vec<Positional>,
    positional_type: Option<String>,
    children: Vec<Node>,
}

impl Node {
    fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            flags: Vec::new(),
            positionals: Vec::new(),
            positional_type: None,
            children: Vec::new(),
        }
    }

    fn from_command(command: &Command) -> Self {
        Self {
            name: command.name.clone(),
            flags: command.flags.clone(),
            positionals: command.positionals.clone(),
            positional_type: command.positional_type.clone(),
            children: command.subcommands.iter().map(Self::from_command).collect(),
        }
    }
}

fn native_tree() -> Node {
    let mut root = Node::new("");
    let mut compat = Node::new("compat");
    let mut openspec = Node::new("openspec");
    openspec.children = registry::commands()
        .iter()
        .map(Node::from_command)
        .collect();
    compat.children.push(openspec);
    root.children = vec![
        Node::new("init"),
        Node::new("new"),
        Node::new("list"),
        Node::new("show"),
        Node::new("validate"),
        compat,
    ];
    root
}

fn flatten<'a>(node: &'a Node, prefix: &str, output: &mut Vec<(String, &'a Node)>) {
    let path = if prefix.is_empty() {
        node.name.clone()
    } else if node.name.is_empty() {
        prefix.to_owned()
    } else {
        format!("{prefix} {}", node.name)
    };
    output.push((path.clone(), node));
    for child in &node.children {
        flatten(child, &path, output);
    }
}

fn flag_words(flags: &[Flag]) -> Vec<String> {
    let mut words = Vec::new();
    for flag in flags {
        words.push(format!("--{}", flag.name));
        if let Some(short) = &flag.short {
            words.push(format!("-{short}"));
        }
    }
    words
}

fn value_flags<'a>(nodes: &'a [(String, &'a Node)]) -> Vec<(&'a str, Vec<String>)> {
    let mut output: Vec<(&str, Vec<String>)> = Vec::new();
    for (_, node) in nodes {
        for flag in &node.flags {
            if flag.takes_value && !flag.values.is_empty() {
                if let Some((_, values)) = output
                    .iter_mut()
                    .find(|(name, _)| *name == flag.name.as_str())
                {
                    values.extend(flag.values.clone());
                } else {
                    output.push((flag.name.as_str(), flag.values.clone()));
                }
            }
        }
    }
    output
}

fn positional_kind(node: &Node) -> Option<&str> {
    node.positional_type.as_deref().or_else(|| {
        node.positionals
            .first()
            .and_then(|positional| positional.r#type.as_deref())
    })
}

fn dynamic_helper(kind: &str) -> Option<&'static str> {
    match kind {
        "change-id" => Some("_pentapro_complete_changes"),
        "spec-id" => Some("_pentapro_complete_specs"),
        "change-or-spec-id" => Some("_pentapro_complete_items"),
        "schema-name" => Some("_pentapro_complete_schemas"),
        "shell" => Some("_pentapro_complete_shells"),
        "path" => Some("_pentapro_complete_files"),
        _ => None,
    }
}

fn powershell_dynamic(kind: &str) -> Option<&'static str> {
    match kind {
        "change-id" => Some("$candidates += @($__pentaproCompleteChanges $command)"),
        "spec-id" => Some("$candidates += @($__pentaproCompleteSpecs $command)"),
        "change-or-spec-id" => Some("$candidates += @($__pentaproCompleteItems $command)"),
        "schema-name" => Some("$candidates += @($__pentaproCompleteSchemas $command)"),
        "shell" => Some("$candidates += @('zsh','bash','fish','powershell')"),
        _ => None,
    }
}

fn bash_script(root: &Node) -> String {
    let mut flat = Vec::new();
    flatten(root, "", &mut flat);
    let mut arms = String::new();
    for (path, node) in &flat {
        let flags = flag_words(&node.flags);
        let children: Vec<String> = node
            .children
            .iter()
            .map(|child| child.name.clone())
            .collect();
        let dynamic = positional_kind(node).and_then(dynamic_helper);
        arms.push_str(&format!("    \"{path}\")\n"));
        if !flags.is_empty() {
            arms.push_str(&format!(
                "      if [[ \"$cur\" == -* ]]; then COMPREPLY=($(compgen -W \"{}\" -- \"$cur\")); return 0; fi\n",
                flags.join(" ")
            ));
        }
        if !children.is_empty() {
            arms.push_str(&format!(
                "      COMPREPLY=($(compgen -W \"{}\" -- \"$cur\"))\n",
                children.join(" ")
            ));
        }
        if let Some(dynamic) = dynamic {
            arms.push_str(&format!("      {dynamic}\n"));
        }
        arms.push_str("      return 0\n      ;;\n");
    }
    let values = value_flags(&flat)
        .into_iter()
        .map(|(name, values)| {
            format!(
                "    --{name}) COMPREPLY=($(compgen -W \"{}\" -- \"$cur\")); return 0;;",
                values.join(" ")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        r#"# Bash completion for pentapro (engine-native; do not edit)
_pentapro_completion() {{
  local cur prev
  COMPREPLY=()
  cur="${{COMP_WORDS[COMP_CWORD]}}"
  prev="${{COMP_WORDS[COMP_CWORD-1]}}"
  local -a path=()
  local skip=0 i w
  for ((i=1; i<COMP_CWORD; i++)); do
    w="${{COMP_WORDS[i]}}"
    if ((skip)); then skip=0; continue; fi
    case "$w" in
      --type|--store|--store-path|--tools|--language|--profile|--scope|--sort|--requirement|--tool|--member|--path|--id|--name|--version|--shell) skip=1; continue;;
      -*) continue;;
    esac
    path+=("$w")
  done
  local key="${{path[*]}}"
  case "$prev" in
{values}
  esac
  case "$key" in
{arms}    *) ;;
  esac
  return 0
}}

_pentapro_complete_changes() {{
  local out
  out="$("${{COMP_WORDS[0]}}" __complete changes 2>/dev/null | cut -f1)"
  COMPREPLY+=($(compgen -W "$out" -- "$cur"))
}}
_pentapro_complete_specs() {{
  local out
  out="$("${{COMP_WORDS[0]}}" __complete specs 2>/dev/null | cut -f1)"
  COMPREPLY+=($(compgen -W "$out" -- "$cur"))
}}
_pentapro_complete_items() {{
  _pentapro_complete_changes
  _pentapro_complete_specs
}}
_pentapro_complete_schemas() {{
  local out
  out="$("${{COMP_WORDS[0]}}" __complete schemas 2>/dev/null | cut -f1)"
  COMPREPLY+=($(compgen -W "$out" -- "$cur"))
}}
_pentapro_complete_shells() {{
  COMPREPLY+=($(compgen -W "zsh bash fish powershell" -- "$cur"))
}}
_pentapro_complete_files() {{
  COMPREPLY+=($(compgen -f -- "$cur"))
}}
complete -F _pentapro_completion pentapro
"#
    )
}

fn zsh_script(root: &Node) -> String {
    let mut flat = Vec::new();
    flatten(root, "", &mut flat);
    let mut arms = String::new();
    for (path, node) in &flat {
        let flags = flag_words(&node.flags);
        let children: Vec<String> = node
            .children
            .iter()
            .map(|child| child.name.clone())
            .collect();
        let dynamic = positional_kind(node).and_then(dynamic_helper);
        arms.push_str(&format!("    \"{path}\")\n"));
        match (flags.is_empty(), children.is_empty(), dynamic) {
            (false, false, Some(dynamic)) => {
                arms.push_str(&format!(
                    "      if [[ ${{words[CURRENT]}} == -* ]]; then compadd -- {}; else compadd -- {}; fi\n",
                    flags.join(" "),
                    children.join(" ")
                ));
                arms.push_str(&format!("      {dynamic}\n"));
            }
            (false, false, None) => {
                arms.push_str(&format!(
                    "      if [[ ${{words[CURRENT]}} == -* ]]; then compadd -- {}; else compadd -- {}; fi\n",
                    flags.join(" "),
                    children.join(" ")
                ));
            }
            (false, true, Some(dynamic)) => {
                arms.push_str(&format!(
                    "      if [[ ${{words[CURRENT]}} == -* ]]; then compadd -- {}; else {dynamic}; fi\n",
                    flags.join(" ")
                ));
            }
            (false, true, None) => {
                arms.push_str(&format!("      compadd -- {}\n", flags.join(" ")));
            }
            (true, false, Some(dynamic)) => {
                arms.push_str(&format!("      compadd -- {}\n", children.join(" ")));
                arms.push_str(&format!("      {dynamic}\n"));
            }
            (true, false, None) => {
                arms.push_str(&format!("      compadd -- {}\n", children.join(" ")));
            }
            (true, true, Some(dynamic)) => {
                arms.push_str(&format!("      {dynamic}\n"));
            }
            (true, true, None) => {}
        }
        arms.push_str("      ;;\n");
    }
    format!(
        r#"#compdef pentapro
# Zsh completion for pentapro (engine-native; do not edit)
_pentapro() {{
  local -a path
  local i key
  for ((i=2; i<CURRENT; i++)); do
    [[ "${{words[i]}}" == -* ]] && continue
    path+=("${{words[i]}}")
  done
  key="${{(j: :)path}}"
  case "$key" in
{arms}  esac
}}
_pentapro_complete_changes() {{
  local -a ids
  ids=(${{(f)"$(_pentapro_cmd __complete changes 2>/dev/null)"}})
  compadd -- ${{ids%%$'\t'*}}
}}
_pentapro_complete_specs() {{
  local -a ids
  ids=(${{(f)"$(_pentapro_cmd __complete specs 2>/dev/null)"}})
  compadd -- ${{ids%%$'\t'*}}
}}
_pentapro_complete_items() {{
  _pentapro_complete_changes
  _pentapro_complete_specs
}}
_pentapro_complete_schemas() {{
  local -a ids
  ids=(${{(f)"$(_pentapro_cmd __complete schemas 2>/dev/null)"}})
  compadd -- ${{ids%%$'\t'*}}
}}
_pentapro_complete_shells() {{ compadd -- zsh bash fish powershell }}
_pentapro_complete_files() {{ _files }}
_pentapro_cmd() {{ "${{words[1]}}" "$@" }}
compdef _pentapro pentapro
"#
    )
}

fn fish_script(root: &Node) -> String {
    let mut flat = Vec::new();
    flatten(root, "", &mut flat);
    let mut arms = String::new();
    for (path, node) in &flat {
        let flags = flag_words(&node.flags);
        let children: Vec<String> = node
            .children
            .iter()
            .map(|child| child.name.clone())
            .collect();
        let dynamic = positional_kind(node).and_then(|kind| match kind {
            "change-id" => Some("(__pentapro_complete_changes)"),
            "spec-id" => Some("(__pentapro_complete_specs)"),
            "change-or-spec-id" => Some("(__pentapro_complete_items)"),
            "schema-name" => Some("(__pentapro_complete_schemas)"),
            "shell" => Some("(__pentapro_complete_shells)"),
            "path" => Some("(__pentapro_complete_files)"),
            _ => None,
        });
        arms.push_str(&format!("    case '{path}'\n"));
        match (flags.is_empty(), children.is_empty(), dynamic) {
            (false, false, Some(dynamic)) => {
                arms.push_str(&format!(
                    "      if string match -q -- '-*' (commandline -ct)\n        printf '%s\\n' {}\n      else\n        printf '%s\\n' {}\n        printf '%s\\n' {dynamic}\n      end\n",
                    flags.join(" "),
                    children.join(" ")
                ));
            }
            (false, false, None) => {
                arms.push_str(&format!(
                    "      if string match -q -- '-*' (commandline -ct)\n        printf '%s\\n' {}\n      else\n        printf '%s\\n' {}\n      end\n",
                    flags.join(" "),
                    children.join(" ")
                ));
            }
            (false, true, Some(dynamic)) => {
                arms.push_str(&format!(
                    "      if string match -q -- '-*' (commandline -ct)\n        printf '%s\\n' {}\n      else\n        printf '%s\\n' {dynamic}\n      end\n",
                    flags.join(" ")
                ));
            }
            (false, true, None) => {
                arms.push_str(&format!("      printf '%s\\n' {}\n", flags.join(" ")));
            }
            (true, false, Some(dynamic)) => {
                arms.push_str(&format!(
                    "      printf '%s\\n' {}\n      printf '%s\\n' {dynamic}\n",
                    children.join(" ")
                ));
            }
            (true, false, None) => {
                arms.push_str(&format!("      printf '%s\\n' {}\n", children.join(" ")));
            }
            (true, true, Some(dynamic)) => {
                arms.push_str(&format!("      printf '%s\\n' {dynamic}\n"));
            }
            (true, true, None) => {}
        }
    }
    format!(
        r#"# Fish completion for pentapro (engine-native; do not edit)
function __pentapro_complete
  set -l tokens (commandline -opc)
  set -e tokens[1]
  set -l path
  for token in $tokens
    switch $token
      case '-*'
      case '*'
        set -a path $token
    end
  end
  set -l key (string join ' ' $path)
  switch "$key"
{arms}    case '*'
  end
end
function __pentapro_complete_changes
  command pentapro __complete changes 2>/dev/null | string replace -r '\t.*$' ''
end
function __pentapro_complete_specs
  command pentapro __complete specs 2>/dev/null | string replace -r '\t.*$' ''
end
function __pentapro_complete_items
  __pentapro_complete_changes
  __pentapro_complete_specs
end
function __pentapro_complete_schemas
  command pentapro __complete schemas 2>/dev/null | string replace -r '\t.*$' ''
end
function __pentapro_complete_shells
  printf '%s\n' zsh bash fish powershell
end
function __pentapro_complete_files
  __fish_complete_path
end
complete -c pentapro -f -a '(__pentapro_complete)'
"#
    )
}

fn powershell_script(root: &Node) -> String {
    let mut flat = Vec::new();
    flatten(root, "", &mut flat);
    let mut arms = String::new();
    for (path, node) in &flat {
        let mut words = flag_words(&node.flags);
        words.extend(node.children.iter().map(|child| child.name.clone()));
        arms.push_str(&format!(
            "    '{path}' {{\n      $candidates = @({})\n",
            words
                .iter()
                .map(|word| format!("'{}'", word.replace('\'', "''")))
                .collect::<Vec<_>>()
                .join(", ")
        ));
        if let Some(kind) = positional_kind(node)
            && let Some(append) = powershell_dynamic(kind)
        {
            arms.push_str(&format!("      {append}\n"));
        }
        arms.push_str("    }\n");
    }
    format!(
        r#"# PowerShell completion for pentapro (engine-native; do not edit)
$__pentaproCompleteChanges = {{
  param([string]$Command)
  & $Command __complete changes 2>$null | ForEach-Object {{ ($_ -split "`t")[0] }}
}}
$__pentaproCompleteSpecs = {{
  param([string]$Command)
  & $Command __complete specs 2>$null | ForEach-Object {{ ($_ -split "`t")[0] }}
}}
$__pentaproCompleteItems = {{
  param([string]$Command)
  @(__pentaproCompleteChanges $Command) + @(__pentaproCompleteSpecs $Command)
}}
$__pentaproCompleteSchemas = {{
  param([string]$Command)
  & $Command __complete schemas 2>$null | ForEach-Object {{ ($_ -split "`t")[0] }}
}}
Register-ArgumentCompleter -Native -CommandName pentapro -ScriptBlock {{
  param($wordToComplete, $commandAst, $cursorPosition)
  $tokens = @($commandAst.CommandElements | ForEach-Object {{ $_.ToString() }})
  $path = @($tokens | Select-Object -Skip 1 | Where-Object {{ $_ -notlike '-*' }})
  $key = $path -join ' '
  $command = $tokens[0]
  $candidates = @()
  switch ($key) {{
{arms}  }}
  $candidates | Where-Object {{ $_ -like "$wordToComplete*" }} | ForEach-Object {{
    [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
  }}
}}
"#
    )
}

pub fn generate(shell: &str) -> Result<String, String> {
    let root = native_tree();
    match shell.to_ascii_lowercase().as_str() {
        "bash" => Ok(bash_script(&root)),
        "zsh" => Ok(zsh_script(&root)),
        "fish" => Ok(fish_script(&root)),
        "powershell" => Ok(powershell_script(&root)),
        other => Err(other.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_script_covers_the_engine_tree() {
        for shell in ["bash", "zsh", "fish", "powershell"] {
            let script = generate(shell).expect("supported shell");
            for needle in ["compat openspec", "config", "show", "--json"] {
                assert!(script.contains(needle), "{shell}: {needle}");
            }
        }
    }

    #[test]
    fn unsupported_shell_is_reported() {
        assert_eq!(generate("tcsh"), Err("tcsh".to_owned()));
    }
}
