// Adapted from OpenSpec v2.2.0 f1cd852, Copyright Fission AI Inc., MIT.
// See OPENSPEC-LICENSE.
use serde_json::Value;

pub fn validate_content(input: &str) -> Vec<Value> {
    use crate::{
        spec_parser::{self, fences, js_space},
        validation_schema,
    };
    use regex::Regex;
    use serde_json::json;
    const GUIDE: &str = "Missing required sections. Expected headers: \"## Purpose\" and \"## Requirements\". Example:\n## Purpose\n[brief purpose]\n\n## Requirements\n### Requirement: Clear requirement statement\nUsers SHALL ...\n\n#### Scenario: Descriptive name\n- **WHEN** ...\n- **THEN** ...";
    const SCENARIO_GUIDE: &str = "Scenarios must use level-4 headers. Convert bullet lists into:\n#### Scenario: Short name\n- **WHEN** ...\n- **THEN** ...\n- **AND** ...";
    const PLACEHOLDER: &str = "Purpose section is still a placeholder rather than a Purpose anyone wrote (the sentence `openspec archive` writes for a new capability, or a `TBD`/`TODO` marker left in its place). Replace it with what this capability is for, editing the main spec directly: a `## Purpose` in a delta is read only when the capability is created, so it cannot replace this one.";
    let mut issues = Vec::new();
    let (overview, requirements) = match spec_parser::parse(input) {
        Ok(v) => v,
        Err(e) => {
            return vec![
                json!({"level":"ERROR", "path":"file", "message":format!("{e}. {GUIDE}")}),
            ];
        }
    };
    for i in validation_schema::schema_issues(&requirements) {
        issues.push(json!({"level":"ERROR","path":i.path,"message":i.message}));
    }
    for i in validation_schema::structural_issues(input) {
        issues.push(json!({"level":"ERROR","path":"file","line":i.line,"message":i.message}));
    }
    if let Some(line) = validation_schema::placeholder_line(&overview, input) {
        let mut issue = json!({"level":"WARNING","path":"overview","message":PLACEHOLDER});
        if let Some(n) = line {
            issue["line"] = json!(n);
        }
        issues.push(issue);
    } else if overview.encode_utf16().count() < 50 {
        issues.push(json!({"level":"WARNING","path":"overview","message":"Purpose section is too brief (less than 50 characters)"}));
    }
    for (i, req) in requirements.iter().enumerate() {
        if req.text.encode_utf16().count() > 500 {
            issues.push(json!({"level":"WARNING","path":format!("requirements[{i}]"),"message":"Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into separate requirements that each state one behavior."}));
        }
        if req.scenarios.is_empty() {
            issues.push(json!({"level":"WARNING","path":format!("requirements[{i}].scenarios"),"message":format!("Requirement must have at least one scenario. {SCENARIO_GUIDE}")}));
        }
    }
    const WS: &str = r"[\x09-\x0d\x20\x{00a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]";
    let reqsec = Regex::new(&format!(r"^##{WS}+(?i-u:Requirements)(?:[ \t]+#+)?{WS}*$")).unwrap();
    let reqhead = Regex::new(&format!(
        r"^###{WS}*(?i-u:Requirement:){WS}*([^\n\r\x{{2028}}\x{{2029}}]+){WS}*$"
    ))
    .unwrap();
    let top = Regex::new(&format!(r"^##{WS}+")).unwrap();
    let anyhead = Regex::new(&format!(r"^#{{1,6}}{WS}")).unwrap();
    let schead = Regex::new(&format!(r"^####{WS}+")).unwrap();
    let closing = Regex::new(r"[ \t]+#+[ \t]*$").unwrap();
    let metadata = Regex::new(r"^\*\*[^*]+\*\*:").unwrap();
    // Pinned `normalizeLineEndings` strips one leading UTF-8 BOM before the
    // canonical requirements-block scan. Structural checks keep their own
    // normalization and must still report the shifted line.
    let norm = input
        .strip_prefix('\u{feff}')
        .unwrap_or(input)
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let lines: Vec<_> = norm.split('\n').collect();
    let mask = fences(&lines);
    let start = lines
        .iter()
        .enumerate()
        .find(|(i, l)| !mask[*i] && reqsec.is_match(l))
        .map(|(i, _)| i);
    let mut blocks: Vec<(String, Vec<&str>)> = Vec::new();
    if let Some(start) = start {
        let mut i = start + 1;
        while i < lines.len() && (mask[i] || !top.is_match(lines[i])) {
            if !mask[i]
                && let Some(c) = reqhead.captures(lines[i])
            {
                let name = closing
                    .replace(c.get(1).unwrap().as_str(), "")
                    .trim_matches(js_space)
                    .to_string();
                let begin = i;
                i += 1;
                while i < lines.len()
                    && (mask[i] || (!reqhead.is_match(lines[i]) && !top.is_match(lines[i])))
                {
                    i += 1;
                }
                blocks.push((name, lines[begin..i].to_vec()));
            } else {
                i += 1;
            }
        }
    }
    let keyword = Regex::new(r"(?-u:\b(?:SHALL|MUST)\b)").unwrap();
    let trigger =
        Regex::new(r"(?:(?i-u:(?:\*\*|__)(?:WHEN|GIVEN):?(?:\*\*|__))|(?-u:\b(?:WHEN|GIVEN)\b))")
            .unwrap();
    let outcome = Regex::new(r"(?:(?i-u:(?:\*\*|__)THEN:?(?:\*\*|__))|(?-u:\bTHEN\b))").unwrap();
    for (i, (name, block)) in blocks.iter().enumerate() {
        let body = &block[1..];
        let fence = fences(body);
        let mut body_lines = Vec::new();
        let mut meta = Vec::new();
        for (j, line) in body.iter().enumerate() {
            if fence[j] {
                continue;
            }
            if anyhead.is_match(line) {
                break;
            }
            let t = line.trim_matches(js_space);
            if t.is_empty() {
                continue;
            }
            if metadata.is_match(t) {
                meta.push(t)
            } else {
                body_lines.push(t)
            }
        }
        let body_text = if body_lines.is_empty() {
            meta.join("\n")
        } else {
            body_lines.join("\n")
        };
        if body_text.is_empty() || !keyword.is_match(&body_text) {
            let guidance = !body_text.is_empty();
            let mut msg = format!(
                "Requirement \"{name}\" {} contain SHALL or MUST",
                if guidance { "should" } else { "must" }
            );
            if keyword.is_match(name) {
                msg.push_str(" in the requirement body, not only in the header. Move the SHALL/MUST statement to the line immediately after the \"### Requirement: ...\" header.");
            }
            if guidance {
                msg.push_str(" (RFC 2119 best practice for English specs)");
            }
            issues.push(json!({"level":if guidance {"WARNING"} else {"ERROR"},"path":format!("requirements[{i}]"),"message":msg}));
        }
        let f = fences(block);
        let mut cursor = 1;
        while cursor < block.len() {
            if f[cursor] || !schead.is_match(block[cursor]) {
                cursor += 1;
                continue;
            }
            let first = cursor;
            cursor += 1;
            while cursor < block.len() && (f[cursor] || !schead.is_match(block[cursor])) {
                cursor += 1;
            }
            let chunk = &block[first..cursor];
            let body_s = chunk[1..].join("\n");
            if body_s.trim_matches(js_space).is_empty() {
                continue;
            }
            let header = schead.replace(block[first], "");
            if !header
                .get(..9)
                .is_some_and(|x| x.eq_ignore_ascii_case("Scenario:"))
            {
                continue;
            }
            let nm = closing
                .replace(&header[9..], "")
                .trim_matches(js_space)
                .to_string();
            let cf = fences(chunk);
            let mut ht = false;
            let mut ho = false;
            for (j, l) in chunk.iter().enumerate().skip(1) {
                if cf[j] {
                    continue;
                }
                ht |= trigger.is_match(l);
                ho |= outcome.is_match(l);
            }
            if !ht || !ho {
                let missing = match (ht, ho) {
                    (false, false) => "a WHEN/GIVEN step and a THEN step",
                    (false, true) => "a WHEN/GIVEN step",
                    (true, false) => "a THEN step",
                    _ => unreachable!(),
                };
                issues.push(json!({"level":"WARNING","path":format!("requirements[{i}].scenarios"),"message":format!("Requirement \"{name}\": scenario \"{nm}\" is missing {missing}. A scenario needs a trigger and an outcome, e.g. \"- **WHEN** an invoice is voided\" and \"- **THEN** a credit note is issued\".")}));
            }
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn oracle_issue_matrix() {
        let corpus: Value =
            serde_json::from_str(include_str!("../test/fixtures/i3-validator-fixtures.json"))
                .unwrap();
        for case in corpus["cases"].as_array().unwrap() {
            let name = case["id"].as_str().unwrap();
            let actual = validate_content(case["fixture_utf8"].as_str().unwrap());
            let expected = case["observations"]["default"]["json"]["items"][0]["issues"]
                .as_array()
                .unwrap();
            assert_eq!(&actual, expected, "fixture {name}");
        }
    }
}
#[cfg(test)]
mod fuzz_tests {
    use super::*;
    #[test]
    fn upstream_generated_matrix() {
        let corpus: Value =
            serde_json::from_str(include_str!("../test/fixtures/i3-validator-fuzz.json")).unwrap();
        let mut failures = Vec::new();
        for case in corpus.as_array().unwrap() {
            let actual = validate_content(case["input"].as_str().unwrap());
            let expected = case["issues"].as_array().unwrap();
            if &actual != expected {
                failures.push(case["id"].as_str().unwrap());
            }
        }
        assert!(
            failures.is_empty(),
            "{} mismatches: {:?}",
            failures.len(),
            failures
        );
    }
}
