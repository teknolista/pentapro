//! PR decision-comprehension quiz rendering and publication (publish_quiz.py parity).

use crate::strict_json::{self, Value};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const START: &str = "<!-- pr-quiz:start -->";
const END: &str = "<!-- pr-quiz:end -->";
const LETTERS: &[u8; 6] = b"ABCDEF";
static COUNTER: AtomicU64 = AtomicU64::new(0);

fn collapse_ws(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn escape_html(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

fn one_line(text: &str) -> String {
    let value = escape_html(&collapse_ws(text));
    let mut out = String::new();
    for ch in value.chars() {
        if "\\`*_[]{}()#!|@~".contains(ch) {
            out.push_str(&format!("&#{};", ch as u32));
        } else {
            out.push(ch);
        }
    }
    out
}

struct Question {
    question: String,
    options: Vec<String>,
    correct: usize,
    explanation: String,
}

fn value_str<'a>(
    value: &'a Value,
    key: &str,
    message: &str,
) -> std::result::Result<&'a str, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| message.to_owned())
}

fn value_object<'a>(
    value: &'a Value,
    message: &str,
) -> std::result::Result<&'a [(String, Value)], String> {
    value.as_object().ok_or_else(|| message.to_owned())
}

fn load_quiz(path: &Path) -> std::result::Result<Vec<Question>, String> {
    let bytes = fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let quiz = strict_json::parse(&bytes).map_err(|e| e.0)?;
    let _ = value_object(&quiz, "Quiz must be an object.")?;
    let questions = quiz
        .get("questions")
        .and_then(Value::as_array)
        .ok_or_else(|| "Quiz needs between 1 and 10 questions.".to_owned())?;
    if questions.is_empty() || questions.len() > 10 {
        return Err("Quiz needs between 1 and 10 questions.".into());
    }
    let mut parsed = Vec::new();
    for (index, item) in questions.iter().enumerate() {
        let n = index + 1;
        if item.as_object().is_none() {
            return Err(format!("Question {n} must be an object."));
        }
        let options = item
            .get("options")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("Question {n} needs 2 to 6 options."))?;
        if options.len() < 2 || options.len() > LETTERS.len() {
            return Err(format!("Question {n} needs 2 to 6 options."));
        }
        let mut texts = Vec::new();
        for option in options {
            let text = option
                .as_str()
                .filter(|v| !v.trim().is_empty())
                .ok_or_else(|| {
                    format!(
                        "Question {n} needs nonempty text for question, options and explanation."
                    )
                })?;
            texts.push(text.to_owned());
        }
        let question = value_str(
            item,
            "question",
            &format!("Question {n} needs nonempty text for question, options and explanation."),
        )?;
        let explanation = value_str(
            item,
            "explanation",
            &format!("Question {n} needs nonempty text for question, options and explanation."),
        )?;
        if question.trim().is_empty() || explanation.trim().is_empty() {
            return Err(format!(
                "Question {n} needs nonempty text for question, options and explanation."
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        for text in &texts {
            if !seen.insert(one_line(text)) {
                return Err(format!("Question {n} has duplicate options."));
            }
        }
        let correct = item
            .get("correct")
            .and_then(Value::as_i64)
            .ok_or_else(|| format!("Question {n} has an invalid correct index."))?;
        if correct < 0 || correct as usize >= texts.len() {
            return Err(format!("Question {n} has an invalid correct index."));
        }
        parsed.push(Question {
            question: question.to_owned(),
            options: texts,
            correct: correct as usize,
            explanation: explanation.to_owned(),
        });
    }
    Ok(parsed)
}

fn random_seed() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    nanos
        ^ ((std::process::id() as u64) << 32)
        ^ COUNTER
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_mul(0x9e3779b97f4a7c15)
}

fn random_bytes(seed: &mut u64, count: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(count);
    while out.len() < count {
        let mut x = *seed;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        *seed = x;
        out.extend_from_slice(&x.to_le_bytes());
    }
    out.truncate(count);
    out
}

fn base64(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 63) as usize] as char);
        out.push(TABLE[((triple >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn render(questions: &[Question]) -> (String, String) {
    let mut seed = random_seed();
    let id_bytes = random_bytes(&mut seed, 6);
    let quiz_id: String = id_bytes.iter().map(|b| format!("{b:02x}")).collect();
    let mut answers: Vec<(String, String)> = Vec::new();
    let mut explanations: Vec<(String, String)> = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    for (index, q) in questions.iter().enumerate() {
        let n = index + 1;
        let mut order: Vec<usize> = (0..q.options.len()).collect();
        for i in (1..order.len()).rev() {
            let bytes = random_bytes(&mut seed, 8);
            let value = u64::from_le_bytes(bytes.try_into().unwrap());
            let j = (value % (i as u64 + 1)) as usize;
            order.swap(i, j);
        }
        lines.push(format!("**{n}. {}**", one_line(&q.question)));
        lines.push(String::new());
        for (pos, original) in order.iter().enumerate() {
            lines.push(format!(
                "- [ ] **{})** {}",
                LETTERS[pos] as char,
                one_line(&q.options[*original])
            ));
            if *original == q.correct {
                answers.push((n.to_string(), (LETTERS[pos] as char).to_string()));
            }
        }
        lines.push(String::new());
        explanations.push((n.to_string(), q.explanation.trim().to_owned()));
    }
    let answers_json = answers
        .iter()
        .map(|(k, v)| {
            format!(
                "{}: {}",
                strict_json::python_ascii_string(k),
                strict_json::python_ascii_string(v)
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let explanations_json = explanations
        .iter()
        .map(|(k, v)| {
            format!(
                "{}: {}",
                strict_json::python_ascii_string(k),
                strict_json::python_ascii_string(v)
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let key = format!(
        "{{\"id\": {}, \"answers\": {{{}}}, \"explanations\": {{{}}}}}",
        strict_json::python_ascii_string(&quiz_id),
        answers_json,
        explanations_json
    );
    let encoded = base64(key.as_bytes());
    let mut block_lines = vec![
        START.to_owned(),
        "## PR Quiz".to_owned(),
        String::new(),
        "Decision-comprehension aid. Follow the repository's separate review and merge requirements.".to_owned(),
        "Tick exactly one answer per question. With automatic grading enabled, the workflow can post the result.".to_owned(),
        "If automatic grading is enabled, copy the example command from the current pr-quiz commit status and replace its option letters.".to_owned(),
        String::new(),
    ];
    block_lines.extend(lines);
    block_lines.push(format!("<!-- pr-quiz-key:{encoded} -->"));
    block_lines.push(END.to_owned());
    (quiz_id, block_lines.join("\n"))
}

fn replace_quiz(body: &str, block: &str) -> std::result::Result<String, String> {
    let starts = body.matches(START).count();
    let ends = body.matches(END).count();
    if starts == 0 && ends == 0 {
        return Ok(if !body.trim().is_empty() {
            format!("{}\n\n{block}\n", body.trim_end())
        } else {
            format!("{block}\n")
        });
    }
    if starts != 1 || ends != 1 || body.find(START).unwrap() > body.find(END).unwrap() {
        return Err("Ambiguous or malformed existing quiz markers; preserve the PR body and reconcile manually.".into());
    }
    let start = body.find(START).unwrap();
    let end = body.find(END).unwrap() + END.len();
    Ok(format!("{}{block}{}", &body[..start], &body[end..]))
}

fn gh(args: &[&str], stdin: Option<&str>) -> std::result::Result<String, String> {
    let mut command = Command::new("gh");
    command.args(args);
    if stdin.is_some() {
        command.stdin(Stdio::piped());
    }
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|e| format!("failed to run gh: {e}"))?;
    if let Some(input) = stdin {
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(input.as_bytes())
            .map_err(|e| e.to_string())?;
    }
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if err.is_empty() {
            "gh command failed".into()
        } else {
            err
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn cli(args: &[String]) -> i32 {
    let json_requested = crate::factory::json_requested(args);
    let usage_line = "pro5 quiz publish <pr> <quiz.json> [--dry-run] [--repo [HOST/]OWNER/REPO] [--head SHA] [--json]";
    if args.iter().any(|value| value == "--help" || value == "-h") {
        println!("usage: {usage_line}");
        return 0;
    }
    if args.is_empty() {
        eprintln!("usage: {usage_line}");
        return 2;
    }
    let fail_msg = |message: &str| -> i32 {
        if json_requested {
            eprintln!(
                "{}",
                serde_json::json!({"schema_version": 1, "command": "quiz publish", "error": {"code": "invalid_content", "message": message}})
            );
        } else {
            eprintln!("error: {message}");
        }
        1
    };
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
    if args[0].starts_with('-') {
        return usage_msg(usage_line, "quiz");
    }
    if args[0] != "publish" {
        return usage_msg(
            "pro5 quiz publish <pr> <quiz.json> [--dry-run] [--repo REPO] [--head SHA]",
            "quiz",
        );
    }
    let mut positional: Vec<String> = Vec::new();
    let mut dry_run = false;
    let mut repo: Option<String> = None;
    let mut head: Option<String> = None;
    let json_out = json_requested;
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--dry-run" => dry_run = true,
            "--json" => {}
            "--repo" => {
                index += 1;
                let Some(v) = args.get(index).filter(|v| !v.starts_with("--")) else {
                    return usage_msg("--repo requires a value", "quiz publish");
                };
                repo = Some(v.clone());
            }
            "--head" => {
                index += 1;
                let Some(v) = args.get(index).filter(|v| !v.starts_with("--")) else {
                    return usage_msg("--head requires a value", "quiz publish");
                };
                head = Some(v.clone());
            }
            other if other.starts_with("--") => {
                return usage_msg(&format!("unexpected argument: {other}"), "quiz publish");
            }
            other => positional.push(other.to_owned()),
        }
        index += 1;
    }
    if positional.len() != 2 {
        return usage_msg(
            "pro5 quiz publish <pr> <quiz.json> [--dry-run] [--repo REPO] [--head SHA]",
            "quiz publish",
        );
    }
    let pr = positional[0].clone();
    let quiz_path = positional[1].clone();
    if pr.is_empty() || !pr.bytes().all(|b| b.is_ascii_digit()) || pr.starts_with('0') {
        return fail_msg("PR number must be a positive integer.");
    }
    if !dry_run && (repo.is_none() || head.is_none()) {
        return usage_msg("publication requires --repo and --head", "quiz publish");
    }
    if let Some(head) = &head
        && (head.len() != 40 || !head.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return fail_msg("Expected head must be a full commit SHA.");
    }
    let questions = match load_quiz(Path::new(&quiz_path)) {
        Ok(value) => value,
        Err(message) => return fail_msg(&message),
    };
    let (quiz_id, block) = render(&questions);
    if dry_run {
        if json_out {
            println!(
                "{}",
                serde_json::json!({"schema_version":1,"command":"quiz publish","data":{"quiz_id":quiz_id,"dry_run":true,"block":block}})
            );
        } else {
            println!("{block}");
        }
        return 0;
    }
    let repo = repo.unwrap();
    let head = head.unwrap();
    let view_args = [
        "pr",
        "view",
        pr.as_str(),
        "--repo",
        repo.as_str(),
        "--json",
        "body,headRefOid,url",
    ];
    let original: serde_json::Value = match gh(&view_args, None)
        .and_then(|text| serde_json::from_str(&text).map_err(|e| e.to_string()))
    {
        Ok(value) => value,
        Err(message) => return fail_msg(&message),
    };
    let original_url = original
        .get("url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_owned();
    let original_head = original
        .get("headRefOid")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_owned();
    if head.to_lowercase() != original_head.to_lowercase() {
        return fail_msg("PR head differs from the revision used to draft the quiz.");
    }
    let original_body = original
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_owned();
    let updated = match replace_quiz(&original_body, &block) {
        Ok(value) => value,
        Err(message) => return fail_msg(&message),
    };
    let check_args = [
        "pr",
        "view",
        original_url.as_str(),
        "--json",
        "body,headRefOid,url",
    ];
    match gh(&check_args, None).and_then(|text| {
        serde_json::from_str::<serde_json::Value>(&text).map_err(|e| e.to_string())
    }) {
        Ok(current) if current == original => {}
        Ok(_) => {
            return fail_msg(
                "PR description or head changed before publication; review the current PR.",
            );
        }
        Err(message) => return fail_msg(&message),
    }
    if let Err(message) = gh(
        &["pr", "edit", original_url.as_str(), "--body-file", "-"],
        Some(&updated),
    ) {
        return fail_msg(&message);
    }
    let result: serde_json::Value = match gh(&check_args, None)
        .and_then(|text| serde_json::from_str(&text).map_err(|e| e.to_string()))
    {
        Ok(value) => value,
        Err(message) => return fail_msg(&message),
    };
    if result.get("url").and_then(|v| v.as_str()) != Some(original_url.as_str())
        || result.get("headRefOid").and_then(|v| v.as_str()) != Some(original_head.as_str())
    {
        return fail_msg(
            "PR update was sent, but its target or head changed; review the current PR.",
        );
    }
    let observed = result.get("body").and_then(|v| v.as_str()).unwrap_or("");
    if observed.matches(START).count() != 1
        || observed.matches(END).count() != 1
        || !observed.contains(&block)
    {
        return fail_msg(
            "PR update was sent, but the quiz block could not be confirmed; inspect the current body.",
        );
    }
    if json_out {
        println!(
            "{}",
            serde_json::json!({"schema_version":1,"command":"quiz publish","data":{"quiz_id":quiz_id,"url":original_url,"head":original_head,"published":true}})
        );
    } else {
        println!("Quiz {quiz_id} published to {original_url} at {original_head}.");
    }
    0
}
