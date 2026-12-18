//! I18 OpenSpec-compatible `feedback` command: pinned formatting, manual URL,
//! argv-only `which`/`where`/`gh` probes and manual fallback (I18-R6/I18-D-07).

use crate::compat::{network, version::TARGET_VERSION};
use std::process::{Command, Stdio};

const MAX_TITLE_LENGTH: usize = 72;
const TITLE_PREFIX: &str = "Feedback: ";
const REPRO_PROMPT: &str = "_Not provided — filed with `openspec feedback`. If this is a bug, please add the shortest steps that reproduce it from a fresh project._";

fn platform_name(os: &str) -> String {
    match os {
        "macos" => "darwin".to_owned(),
        "windows" => "win32".to_owned(),
        other => other.to_owned(),
    }
}

fn is_regional_indicator(character: char) -> bool {
    matches!(character as u32, 0x1F1E6..=0x1F1FF)
}

fn is_combining_mark(character: char) -> bool {
    matches!(
        character as u32,
        0x0300..=0x036F
            | 0x0483..=0x0489
            | 0x0591..=0x05BD
            | 0x05BF
            | 0x05C1..=0x05C2
            | 0x05C4..=0x05C5
            | 0x05C7
            | 0x0610..=0x061A
            | 0x064B..=0x065F
            | 0x0670
            | 0x06D6..=0x06DC
            | 0x06DF..=0x06E4
            | 0x06E7..=0x06E8
            | 0x06EA..=0x06ED
            | 0x0711
            | 0x0730..=0x074A
            | 0x07A6..=0x07B0
            | 0x07EB..=0x07F3
            | 0x0816..=0x0819
            | 0x081B..=0x0823
            | 0x0825..=0x0827
            | 0x0829..=0x082D
            | 0x0859..=0x085B
            | 0x08CA..=0x08E1
            | 0x08E3..=0x0903
            | 0x093A
            | 0x093C
            | 0x0941..=0x0948
            | 0x094D
            | 0x0951..=0x0957
            | 0x0962..=0x0963
            | 0x0981
            | 0x09BC
            | 0x09C1..=0x09C4
            | 0x09CD
            | 0x09E2..=0x09E3
            | 0x0A01..=0x0A03
            | 0x0A3C
            | 0x0A41..=0x0A42
            | 0x0A47..=0x0A48
            | 0x0A4B..=0x0A4D
            | 0x0A51
            | 0x0A70..=0x0A71
            | 0x0A75
            | 0x0A81..=0x0A83
            | 0x0ABC
            | 0x0AC1..=0x0AC5
            | 0x0AC7..=0x0AC8
            | 0x0ACD
            | 0x0AE2..=0x0AE3
            | 0x0B01
            | 0x0B3C
            | 0x0B3F
            | 0x0B41..=0x0B44
            | 0x0B4D
            | 0x0B56
            | 0x0B62..=0x0B63
            | 0x0B82
            | 0x0BC0
            | 0x0BCD
            | 0x0C00
            | 0x0C04
            | 0x0C3E..=0x0C40
            | 0x0C46..=0x0C48
            | 0x0C4A..=0x0C4D
            | 0x0C55..=0x0C56
            | 0x0C62..=0x0C63
            | 0x0C81
            | 0x0CBC
            | 0x0CBF
            | 0x0CC6
            | 0x0CCC..=0x0CCD
            | 0x0CE2..=0x0CE3
            | 0x0D00..=0x0D01
            | 0x0D3B..=0x0D3C
            | 0x0D41..=0x0D44
            | 0x0D4D
            | 0x0D62..=0x0D63
            | 0x0D81
            | 0x0DCA
            | 0x0DD2..=0x0DD4
            | 0x0DD6
            | 0x0E31
            | 0x0E34..=0x0E3A
            | 0x0E47..=0x0E4E
            | 0x0EB1
            | 0x0EB4..=0x0EB9
            | 0x0EBB..=0x0EBC
            | 0x0EC8..=0x0ECD
            | 0x0F18..=0x0F19
            | 0x0F35
            | 0x0F37
            | 0x0F39
            | 0x0F71..=0x0F7E
            | 0x0F80..=0x0F84
            | 0x0F86..=0x0F87
            | 0x0F8D..=0x0F97
            | 0x0F99..=0x0FBC
            | 0x0FC6
            | 0x102D..=0x1030
            | 0x1032..=0x1037
            | 0x1039..=0x103A
            | 0x103D..=0x103E
            | 0x1058..=0x1059
            | 0x105E..=0x1060
            | 0x1071..=0x1074
            | 0x1082
            | 0x1085..=0x1086
            | 0x108D
            | 0x109D
            | 0x135D..=0x135F
            | 0x1712..=0x1714
            | 0x1732..=0x1734
            | 0x1752..=0x1753
            | 0x1772..=0x1773
            | 0x17B4..=0x17B5
            | 0x17B7..=0x17BD
            | 0x17C6
            | 0x17C9..=0x17D3
            | 0x17DD
            | 0x180B..=0x180D
            | 0x180F
            | 0x1885..=0x1886
            | 0x18A9
            | 0x1920..=0x1922
            | 0x1927..=0x1928
            | 0x1932
            | 0x1939..=0x193B
            | 0x1A17..=0x1A18
            | 0x1A1B
            | 0x1A56
            | 0x1A58..=0x1A5E
            | 0x1A60
            | 0x1A62
            | 0x1A65..=0x1A6C
            | 0x1A73..=0x1A7C
            | 0x1A7F
            | 0x1AB0..=0x1ACE
            | 0x1B00..=0x1B03
            | 0x1B34
            | 0x1B36..=0x1B3A
            | 0x1B3C
            | 0x1B42
            | 0x1B6B..=0x1B73
            | 0x1B80..=0x1B81
            | 0x1BA2..=0x1BA5
            | 0x1BA8..=0x1BA9
            | 0x1BAB..=0x1BAD
            | 0x1BE6
            | 0x1BE8..=0x1BE9
            | 0x1BED
            | 0x1BEF..=0x1BF1
            | 0x1C2C..=0x1C33
            | 0x1C36..=0x1C37
            | 0x1CD0..=0x1CD2
            | 0x1CD4..=0x1CE0
            | 0x1CE2..=0x1CE8
            | 0x1CED
            | 0x1CF4
            | 0x1CF8..=0x1CF9
            | 0x1DC0..=0x1DFF
            | 0x20D0..=0x20F0
            | 0x2CEF..=0x2CF1
            | 0x2D7F
            | 0x2DE0..=0x2DFF
            | 0x302A..=0x302F
            | 0x3099..=0x309A
            | 0xA66F..=0xA672
            | 0xA674..=0xA67D
            | 0xA69E..=0xA69F
            | 0xA6F0..=0xA6F1
            | 0xA802
            | 0xA806
            | 0xA80B
            | 0xA825..=0xA826
            | 0xA82C
            | 0xA8C4..=0xA8C5
            | 0xA8E0..=0xA8F1
            | 0xA8FF
            | 0xA926..=0xA92D
            | 0xA947..=0xA951
            | 0xA980..=0xA982
            | 0xA9B3
            | 0xA9B6..=0xA9B9
            | 0xA9BC..=0xA9BD
            | 0xA9E5
            | 0xAA29..=0xAA2E
            | 0xAA31..=0xAA32
            | 0xAA35..=0xAA36
            | 0xAA43
            | 0xAA4C
            | 0xAA7C
            | 0xAAB0
            | 0xAAB2..=0xAAB4
            | 0xAAB7..=0xAAB8
            | 0xAABE..=0xAABF
            | 0xAAC1
            | 0xAAEC..=0xAAED
            | 0xAAF6
            | 0xABE5
            | 0xABE8
            | 0xABED
            | 0xFB1E
            | 0xFE00..=0xFE0F
            | 0xFE20..=0xFE2F
            | 0x101FD
            | 0x102E0
            | 0x10376..=0x1037A
            | 0x10A01..=0x10A03
            | 0x10A05..=0x10A06
            | 0x10A0C..=0x10A0F
            | 0x10A38..=0x10A3A
            | 0x10A3F
            | 0x10AE5..=0x10AE6
            | 0x10D24..=0x10D27
            | 0x10EAB..=0x10EAC
            | 0x10F46..=0x10F50
            | 0x11001
            | 0x11038..=0x11046
            | 0x1107F..=0x11081
            | 0x110B3..=0x110B6
            | 0x110B9..=0x110BA
            | 0x11100..=0x11102
            | 0x11127..=0x1112B
            | 0x1112D..=0x11134
            | 0x11173
            | 0x11180..=0x11181
            | 0x111B6..=0x111BE
            | 0x111C9..=0x111CC
            | 0x111CF
            | 0x1122F..=0x11231
            | 0x11234
            | 0x11236..=0x11237
            | 0x1123E
            | 0x112DF
            | 0x112E3..=0x112EA
            | 0x11300..=0x11301
            | 0x1133B..=0x1133C
            | 0x11340
            | 0x11366..=0x1136C
            | 0x11370..=0x11374
            | 0x11438..=0x1143F
            | 0x11442..=0x11444
            | 0x11446
            | 0x1145E
            | 0x114B3..=0x114B8
            | 0x114BA
            | 0x114BF..=0x114C0
            | 0x114C2..=0x114C3
            | 0x115B2..=0x115B5
            | 0x115BC..=0x115BD
            | 0x115BF..=0x115C0
            | 0x115DC..=0x115DD
            | 0x11633..=0x1163A
            | 0x1163D
            | 0x1163F..=0x11640
            | 0x116AB
            | 0x116AD
            | 0x116B0..=0x116B5
            | 0x116B7
            | 0x1171D..=0x1171F
            | 0x11722..=0x11725
            | 0x11727..=0x1172B
            | 0x1182F..=0x11837
            | 0x11839..=0x1183A
            | 0x1193B..=0x1193C
            | 0x1193E
            | 0x11943
            | 0x119D4..=0x119D7
            | 0x119DA..=0x119DB
            | 0x119E0
            | 0x11A01..=0x11A0A
            | 0x11A33..=0x11A38
            | 0x11A3B..=0x11A3E
            | 0x11A47
            | 0x11A51..=0x11A56
            | 0x11A59..=0x11A5B
            | 0x11A8A..=0x11A96
            | 0x11A98..=0x11A99
            | 0x11C30..=0x11C36
            | 0x11C38..=0x11C3D
            | 0x11C3F
            | 0x11C92..=0x11CA7
            | 0x11CAA..=0x11CB0
            | 0x11CB2..=0x11CB3
            | 0x11CB5..=0x11CB6
            | 0x11D31..=0x11D36
            | 0x11D3A
            | 0x11D3C..=0x11D3D
            | 0x11D3F..=0x11D45
            | 0x11D47
            | 0x11D90..=0x11D91
            | 0x11D95
            | 0x11D97
            | 0x11EF3..=0x11EF4
            | 0x16AF0..=0x16AF4
            | 0x16B30..=0x16B36
            | 0x16F4F
            | 0x16F8F..=0x16F92
            | 0x16FE4
            | 0x1BC9D..=0x1BC9E
            | 0x1D167..=0x1D169
            | 0x1D17B..=0x1D182
            | 0x1D185..=0x1D18B
            | 0x1D1AA..=0x1D1AD
            | 0x1D242..=0x1D244
            | 0x1DA00..=0x1DA36
            | 0x1DA3B..=0x1DA6C
            | 0x1DA75
            | 0x1DA84
            | 0x1DA9B..=0x1DA9F
            | 0x1DAA1..=0x1DAAF
            | 0x1E000..=0x1E006
            | 0x1E008..=0x1E018
            | 0x1E01B..=0x1E021
            | 0x1E023..=0x1E024
            | 0x1E026..=0x1E02A
            | 0x1E130..=0x1E136
            | 0x1E2EC..=0x1E2EF
            | 0x1E8D0..=0x1E8D6
            | 0x1E944..=0x1E94A
            | 0xE0020..=0xE007F
            | 0xE0100..=0xE01EF
            | 0x1F3FB..=0x1F3FF
    )
}

fn is_extend(character: char) -> bool {
    is_combining_mark(character)
        || matches!(character as u32, 0x200C | 0xFE00..=0xFE0F | 0xE0100..=0xE01EF)
}

fn grapheme_clusters(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut clusters = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        let mut cluster = String::new();
        let first = chars[index];
        if is_regional_indicator(first) {
            cluster.push(first);
            index += 1;
            if index < chars.len() && is_regional_indicator(chars[index]) {
                cluster.push(chars[index]);
                index += 1;
            }
            while index < chars.len() && is_extend(chars[index]) {
                cluster.push(chars[index]);
                index += 1;
            }
            clusters.push(cluster);
            continue;
        }
        cluster.push(first);
        index += 1;
        while index < chars.len() {
            let next = chars[index];
            if next == '\u{200D}' {
                cluster.push(next);
                index += 1;
                if index < chars.len() {
                    cluster.push(chars[index]);
                    index += 1;
                }
                continue;
            }
            if is_extend(next) {
                cluster.push(next);
                index += 1;
                continue;
            }
            break;
        }
        clusters.push(cluster);
    }
    clusters
}

/// Format the pinned feedback title with grapheme-safe truncation.
pub fn format_title(message: &str) -> String {
    let normalized = message.split_whitespace().collect::<Vec<_>>().join(" ");
    let title = format!("{TITLE_PREFIX}{normalized}");
    if title.chars().count() <= MAX_TITLE_LENGTH {
        return title;
    }
    let available = MAX_TITLE_LENGTH - TITLE_PREFIX.chars().count() - 1;
    let mut candidate = String::new();
    let mut length = 0;
    for cluster in grapheme_clusters(&normalized) {
        let cluster_length = cluster.chars().count();
        if length + cluster_length > available {
            break;
        }
        candidate.push_str(&cluster);
        length += cluster_length;
    }
    let candidate = candidate.trim_end();
    let summary = match candidate.rfind(' ') {
        Some(index) if index > 0 => &candidate[..index],
        _ => candidate,
    };
    format!("{TITLE_PREFIX}{summary}…")
}

fn generate_metadata(platform: &str, timestamp: &str) -> String {
    format!(
        "---\nSubmitted via OpenSpec CLI\n- Version: {TARGET_VERSION}\n- Platform: {platform}\n- Timestamp: {timestamp}"
    )
}

fn format_body(message: &str, body: Option<&str>, platform: &str, timestamp: &str) -> String {
    let mut parts = vec![
        "### What happened".to_owned(),
        String::new(),
        message.to_owned(),
    ];
    if let Some(details) = body.filter(|details| !details.is_empty()) {
        parts.push(String::new());
        parts.push("### Details".to_owned());
        parts.push(String::new());
        parts.push(details.to_owned());
    }
    parts.push(String::new());
    parts.push("### Minimal steps to reproduce".to_owned());
    parts.push(String::new());
    parts.push(REPRO_PROMPT.to_owned());
    parts.push(String::new());
    parts.push(generate_metadata(platform, timestamp));
    parts.join("\n")
}

fn manual_submission_url(title: &str, message: &str, body: Option<&str>, platform: &str) -> String {
    let what_happened = match body.filter(|details| !details.is_empty()) {
        Some(details) => format!("{message}\n\n{details}"),
        None => message.to_owned(),
    };
    let environment = format!("{platform}, PentaPRO Engine 1.0.0");
    let query = [
        ("template", "bug_report.yml".to_owned()),
        ("title", title.to_owned()),
        ("what_happened", what_happened),
        ("version", TARGET_VERSION.to_owned()),
        ("environment", environment),
    ]
    .into_iter()
    .map(|(key, value)| {
        format!(
            "{}={}",
            network::form_urlencoded_encode(key),
            network::form_urlencoded_encode(&value)
        )
    })
    .collect::<Vec<_>>()
    .join("&");
    format!("https://github.com/Fission-AI/OpenSpec/issues/new?{query}")
}

fn formatted_feedback(title: &str, body: &str) -> String {
    format!(
        "\n--- FORMATTED FEEDBACK ---\nTitle: {title}\nLabels: feedback\n\nBody:\n{body}\n--- END FEEDBACK ---\n\n"
    )
}

fn print_fallback(reason: &str, title: &str, body: &str, url: &str, unauthenticated: bool) -> i32 {
    println!("⚠️  {reason}");
    print!("{}", formatted_feedback(title, body));
    println!("Please submit your feedback manually:\n{url}");
    if unauthenticated {
        println!("\nTo auto-submit in the future: gh auth login");
    }
    0
}

fn gh_installed() -> bool {
    let program = if cfg!(windows) { "where" } else { "which" };
    Command::new(program)
        .arg("gh")
        .stdin(Stdio::null())
        .output()
        .is_ok_and(|output| output.status.success())
}

fn gh_authenticated() -> bool {
    Command::new("gh")
        .args(["auth", "status"])
        .stdin(Stdio::null())
        .output()
        .is_ok_and(|output| output.status.success())
}

struct GhIssueResult {
    success: bool,
    status: i32,
    stdout: String,
    stderr: String,
    error: Option<String>,
}

fn create_issue(title: &str, body: &str, with_label: bool) -> GhIssueResult {
    let mut command = Command::new("gh");
    command.args([
        "issue",
        "create",
        "--repo",
        "Fission-AI/OpenSpec",
        "--title",
        title,
        "--body",
        body,
    ]);
    if with_label {
        command.args(["--label", "feedback"]);
    }
    command.stdin(Stdio::null());
    match command.output() {
        Ok(output) => GhIssueResult {
            success: output.status.success(),
            status: output.status.code().unwrap_or(1),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            error: None,
        },
        Err(error) => GhIssueResult {
            success: false,
            status: 1,
            stdout: String::new(),
            stderr: String::new(),
            error: Some(error.to_string()),
        },
    }
}

fn report_gh_failure(result: &GhIssueResult, title: &str, body: &str, url: &str) -> i32 {
    if !result.stderr.is_empty() {
        eprintln!("{}", result.stderr);
    } else if let Some(error) = &result.error {
        eprintln!("{error}");
    } else {
        eprintln!(
            "Command failed: gh issue create (exit code {})",
            result.status
        );
    }
    print!("{}", formatted_feedback(title, body));
    println!("Please submit your feedback manually:\n{url}");
    result.status
}

fn submit_via_gh(title: &str, body: &str, url: &str) -> i32 {
    let mut label_applied = true;
    let mut result = create_issue(title, body, true);
    if !result.success {
        if result.stderr.to_lowercase().contains("could not add label") {
            let retry = create_issue(title, body, false);
            if retry.success {
                result = retry;
                label_applied = false;
            } else {
                return report_gh_failure(&retry, title, body, url);
            }
        } else {
            return report_gh_failure(&result, title, body, url);
        }
    }
    let issue_url = result.stdout.trim();
    print!("\n✓ Feedback submitted successfully!\nIssue URL: {issue_url}\n\n");
    if !label_applied {
        print!(
            "Note: created without the 'feedback' label because the repository does not define it.\n\n"
        );
    }
    0
}

pub fn cli(args: &[String]) -> i32 {
    let mut message: Option<&str> = None;
    let mut body: Option<&str> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--body" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--body <text>' argument missing");
                    return 1;
                }
                body = Some(&args[index + 1]);
                index += 1;
            }
            value if value.starts_with("--body=") => {
                body = Some(&value["--body=".len()..]);
            }
            "-h" | "--help" => {
                println!("Usage: pentapro compat openspec feedback [options] <message>");
                println!();
                println!("Submit feedback about OpenSpec");
                println!();
                println!("Options:");
                println!("  --body <text>  Detailed description for the feedback");
                println!("  -h, --help     display help for command");
                return 0;
            }
            other if other.starts_with('-') => {
                eprintln!("error: unknown option '{other}'");
                return 1;
            }
            other => {
                if message.is_some() {
                    eprintln!("error: too many arguments");
                    return 1;
                }
                message = Some(other);
            }
        }
        index += 1;
    }
    let Some(message) = message else {
        eprintln!("error: missing required argument 'message'");
        return 1;
    };
    crate::compat::telemetry::begin_action("feedback", false);
    let platform = platform_name(std::env::consts::OS);
    let timestamp = network::iso_timestamp_millis();
    let title = format_title(message);
    let body_text = format_body(message, body, &platform, &timestamp);
    let url = manual_submission_url(&title, message, body, &platform);

    if !gh_installed() {
        return print_fallback(
            "GitHub CLI not found. Manual submission required.",
            &title,
            &body_text,
            &url,
            false,
        );
    }
    if !gh_authenticated() {
        return print_fallback(
            "GitHub authentication required. Manual submission required.",
            &title,
            &body_text,
            &url,
            true,
        );
    }
    submit_via_gh(&title, &body_text, &url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_truncation_matches_pinned_examples() {
        let long = "Generated workflows declare too few allowed tools,\nso headless runs cannot write files and silently fail.";
        assert_eq!(
            format_title(long),
            "Feedback: Generated workflows declare too few allowed tools, so…"
        );
        let exact = "x".repeat(62);
        assert_eq!(format_title(&exact), format!("Feedback: {exact}"));
        let over = "x".repeat(63);
        assert_eq!(
            format_title(&over),
            format!("Feedback: {}…", "x".repeat(61))
        );
        assert!(format_title(&over).chars().count() <= 72);
    }

    #[test]
    fn title_preserves_grapheme_clusters() {
        let family = "👨‍👩‍👧‍👦";
        let title = format_title(&family.repeat(20));
        assert!(title.ends_with('…'));
        assert!(title.chars().count() <= 72);
        let summary = title
            .strip_prefix("Feedback: ")
            .unwrap()
            .strip_suffix('…')
            .unwrap();
        assert_eq!(summary.chars().collect::<String>(), family.repeat(8));
        let combining = format_title(&"e\u{301}".repeat(40));
        assert!(combining.chars().count() <= 72);
        let flag = format_title(&"🇺🇸".repeat(40));
        assert!(flag.chars().count() <= 72);
    }

    #[test]
    fn platform_mapping_covers_darwin_win32_and_other_os_names() {
        assert_eq!(platform_name("linux"), "linux");
        assert_eq!(platform_name("macos"), "darwin");
        assert_eq!(platform_name("windows"), "win32");
        assert_eq!(platform_name("freebsd"), "freebsd");
    }

    #[test]
    fn title_normalizes_whitespace_and_respects_boundaries() {
        assert_eq!(
            format_title("  hello \t  world\nagain  "),
            "Feedback: hello world again"
        );
        let exact = "x".repeat(62);
        assert_eq!(format_title(&exact), format!("Feedback: {exact}"));
        let over = format!("{} y", "x".repeat(62));
        let title = format_title(&over);
        assert_eq!(title.chars().count(), 72);
        assert_eq!(title, format!("Feedback: {}…", "x".repeat(61)));
        let no_space = "z".repeat(70);
        let title = format_title(&no_space);
        assert_eq!(title, format!("Feedback: {}…", "z".repeat(61)));
    }

    #[test]
    fn body_and_url_are_exact() {
        let body = format_body(
            "  Title  ",
            Some(" details "),
            "linux",
            "2026-01-02T03:04:05.006Z",
        );
        assert!(body.starts_with("### What happened\n\n  Title  \n\n### Details\n\n details \n\n### Minimal steps to reproduce\n\n"));
        assert!(body.ends_with("---\nSubmitted via OpenSpec CLI\n- Version: 2.4.1\n- Platform: linux\n- Timestamp: 2026-01-02T03:04:05.006Z"));
        let url = manual_submission_url("Feedback: Test", "Test", Some("Body"), "linux");
        assert_eq!(
            url,
            "https://github.com/Fission-AI/OpenSpec/issues/new?template=bug_report.yml&title=Feedback%3A+Test&what_happened=Test%0A%0ABody&version=2.4.1&environment=linux%2C+PentaPRO+Engine+1.0.0"
        );
        let empty_body = format_body("Test", Some(""), "linux", "2026-01-02T03:04:05.006Z");
        assert!(!empty_body.contains("### Details"));
        let whitespace_body = format_body("Test", Some("  "), "linux", "2026-01-02T03:04:05.006Z");
        assert!(whitespace_body.contains("### Details\n\n  \n"));
        let encoded = manual_submission_url("Feedback: A~B", "a b\nc", None, "freebsd");
        assert!(encoded.contains("title=Feedback%3A+A%7EB"));
        assert!(encoded.contains("what_happened=a+b%0Ac"));
        assert!(encoded.contains("environment=freebsd%2C+PentaPRO+Engine+1.0.0"));
    }
}
