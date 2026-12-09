//! I8 Vibe/SDD assurance policy resolution.
//!
//! One mandatory policy covers both modes. Cost and attempt limits are reported
//! but can never remove, downgrade or bypass a mandatory check. The command is
//! read-only and never selects a model.

use crate::factory::{self, Opts};
use crate::run_state::{Result, error, is_identifier, project_root};
use crate::strict_json::Value;
use serde_json::{Value as Json, json};
use std::collections::BTreeSet;

const BASE: [&str; 3] = ["scope", "checks", "developer-acceptance"];
const SDD: [&str; 3] = ["spec-review", "verification", "independent-review"];

pub(crate) fn cli(args: &[String]) -> i32 {
    if let Some(code) = factory::help(
        args,
        "profile",
        "usage: pentapro profile resolve --input <file> [--project <git-root>] [--json] [--strict]",
        &[("resolve", "resolve the effective Vibe/SDD assurance policy")],
    ) {
        return code;
    }
    let parsed = match Opts::parse(args, &["project", "input"]) {
        Ok(parsed) => parsed,
        Err(message) => return factory::usage_fail(args, "profile", &message),
    };
    let command = parsed.command();
    if parsed.words.get(1).map(String::as_str) != Some("resolve") {
        return factory::fail(
            &command,
            parsed.json,
            error("usage_error", "usage: profile resolve --input <file>"),
        );
    }
    let result = (|| -> Result<(Json, Vec<String>)> {
        let root = project_root(&parsed.project)?;
        let _ = root;
        let input = parsed.required("input")?;
        let policy = factory::read_json(input, "policy_invalid")?;
        resolve(&policy)
    })();
    match result {
        Ok((data, messages)) => {
            factory::emit(&command, parsed.json, data, &messages, parsed.strict)
        }
        Err(e) => factory::fail(&command, parsed.json, e),
    }
}

fn resolve(policy: &Value) -> Result<(Json, Vec<String>)> {
    let items = policy
        .as_object()
        .ok_or_else(|| error("policy_invalid", "Policy must be an object"))?;
    let keys: BTreeSet<&str> = items.iter().map(|(key, _)| key.as_str()).collect();
    let allowed: BTreeSet<&str> = [
        "schema_version",
        "profile_id",
        "mode",
        "required_checks",
        "optional_checks",
        "cost_limit",
        "attempt_limit",
    ]
    .into_iter()
    .collect();
    let required_fields = [
        "schema_version",
        "profile_id",
        "mode",
        "required_checks",
        "optional_checks",
        "attempt_limit",
    ];
    if !keys.is_subset(&allowed) || !required_fields.iter().all(|field| keys.contains(field)) {
        return Err(error("policy_invalid", "Unknown or missing policy fields"));
    }
    if policy.get("schema_version").and_then(Value::as_u64) != Some(1) {
        return Err(error("policy_invalid", "schema_version must be 1"));
    }
    let profile_id = policy
        .get("profile_id")
        .and_then(Value::as_str)
        .ok_or_else(|| error("policy_invalid", "profile_id is required"))?;
    if !is_identifier(profile_id) {
        return Err(error(
            "policy_invalid",
            "profile_id must be lowercase hyphenated",
        ));
    }
    let mode = policy
        .get("mode")
        .and_then(Value::as_str)
        .ok_or_else(|| error("policy_invalid", "mode is required"))?;
    if mode != "vibe" && mode != "sdd" {
        return Err(error("policy_invalid", "mode must be vibe or sdd"));
    }
    let required = names(policy.get("required_checks"), "required_checks")?;
    let optional = names(policy.get("optional_checks"), "optional_checks")?;
    for check in &required {
        if optional.contains(check) {
            return Err(error(
                "policy_invalid",
                format!("check `{check}` cannot be both required and optional"),
            ));
        }
    }
    let mut mandatory: Vec<&str> = BASE.to_vec();
    if mode == "sdd" {
        mandatory.extend(SDD);
    }
    for check in &mandatory {
        if optional.iter().any(|candidate| candidate == check) {
            return Err(error(
                "policy_invalid",
                format!("mandatory check `{check}` cannot be moved to optional"),
            ));
        }
    }
    let mut effective_required: Vec<String> = mandatory.iter().map(|c| (*c).to_owned()).collect();
    for check in &required {
        if !effective_required.contains(check) {
            effective_required.push(check.clone());
        }
    }
    let mut effective_optional: Vec<String> = optional
        .iter()
        .filter(|check| !effective_required.contains(check))
        .cloned()
        .collect();
    effective_optional.sort();
    let attempt_limit = policy.get("attempt_limit").and_then(Value::as_u64);
    if !matches!(attempt_limit, Some(1) | Some(2)) {
        return Err(error("policy_invalid", "attempt_limit must be 1 or 2"));
    }
    let mut limits = json!(null);
    if let Some(cost) = policy.get("cost_limit") {
        let cost_fields: BTreeSet<&str> = cost
            .as_object()
            .ok_or_else(|| error("policy_invalid", "cost_limit must be an object"))?
            .iter()
            .map(|(key, _)| key.as_str())
            .collect();
        if cost_fields.len() != 2 || !cost_fields.contains("unit") || !cost_fields.contains("value")
        {
            return Err(error(
                "policy_invalid",
                "cost_limit must contain exactly unit and value",
            ));
        }
        let unit = cost
            .get("unit")
            .and_then(Value::as_str)
            .ok_or_else(|| error("policy_invalid", "cost_limit.unit is required"))?;
        if unit != "tokens" && unit != "cost_usd" {
            return Err(error("policy_invalid", "invalid cost_limit.unit"));
        }
        let value = cost
            .get("value")
            .and_then(Value::as_f64)
            .filter(|value| value.is_finite() && *value >= 0.0)
            .ok_or_else(|| {
                error(
                    "policy_invalid",
                    "cost_limit.value must be finite and nonnegative",
                )
            })?;
        limits = json!({"unit": unit, "value": value});
    }
    let added: Vec<String> = mandatory
        .iter()
        .filter(|check| !required.iter().any(|candidate| candidate == *check))
        .map(|check| (*check).to_owned())
        .collect();
    let data = json!({
        "profile_id": profile_id,
        "mode": mode,
        "required_checks": effective_required,
        "optional_checks": effective_optional,
        "added_mandatory": added,
        "denied": [],
        "cost_limit": limits,
        "attempt_limit": attempt_limit,
        "findings": [],
    });
    Ok((data, Vec::new()))
}

fn names(value: Option<&Value>, label: &str) -> Result<Vec<String>> {
    let items = value
        .and_then(Value::as_array)
        .ok_or_else(|| error("policy_invalid", format!("{label} must be an array")))?;
    let mut out = Vec::new();
    for item in items {
        let name = item
            .as_str()
            .filter(|name| is_identifier(name))
            .ok_or_else(|| error("policy_invalid", format!("Invalid check in {label}")))?;
        if out.contains(&name.to_owned()) {
            return Err(error(
                "policy_invalid",
                format!("Duplicate check in {label}"),
            ));
        }
        out.push(name.to_owned());
    }
    Ok(out)
}
