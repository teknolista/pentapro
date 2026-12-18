//! Bounded network, URL, path and timestamp helpers for I18.
//!
//! Outbound HTTPS goes through the system `curl` with argv-only invocation:
//! curlrc is disabled, proxy environment variables are removed from the child,
//! TLS verification stays at curl's default, and responses are capped before
//! parsing (I18-D-02). Failures are reported as errors and mapped to
//! offline/silent behavior by callers.

use crate::compat::env::Platform;
use std::{
    collections::{HashSet, VecDeque},
    ffi::OsString,
    fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub const MAX_RESPONSE_BYTES: usize = 256 * 1024;
const MAX_STDERR_BYTES: usize = 64 * 1024;

const PROXY_ENV_VARS: [&str; 8] = [
    "http_proxy",
    "https_proxy",
    "all_proxy",
    "no_proxy",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
}

#[derive(Debug, Clone)]
pub struct HttpRequest<'a> {
    pub method: HttpMethod,
    pub url: &'a str,
    pub body: Option<&'a [u8]>,
    pub follow_redirects: bool,
    pub timeout: Duration,
}

#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

fn spawn_reader<R: Read + Send + 'static>(
    mut reader: R,
    cap: Option<usize>,
    overflow: Option<Arc<AtomicBool>>,
) -> mpsc::Receiver<Vec<u8>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut output = Vec::new();
        let mut buffer = [0u8; 8192];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(read) => {
                    if let Some(cap) = cap {
                        if output.len() + read > cap {
                            if let Some(flag) = &overflow {
                                flag.store(true, Ordering::SeqCst);
                            }
                            break;
                        }
                        output.extend_from_slice(&buffer[..read]);
                    }
                }
            }
        }
        let _ = sender.send(output);
    });
    receiver
}

pub fn https_request(request: &HttpRequest<'_>) -> Result<HttpResponse, ()> {
    if request.timeout.is_zero() {
        return Err(());
    }
    let mut command = Command::new("curl");
    command.arg("--disable");
    command.arg("--silent");
    command.arg("--show-error");
    command.arg("--proto");
    command.arg("=https");
    if request.follow_redirects {
        command.arg("--location");
        command.arg("--max-redirs");
        command.arg("3");
        command.arg("--proto-redir");
        command.arg("=https");
    }
    let seconds = request.timeout.as_secs_f64().max(0.001);
    command.arg("--max-time");
    command.arg(format!("{seconds:.3}"));
    if request.method == HttpMethod::Post {
        command.arg("--request");
        command.arg("POST");
        command.arg("--header");
        command.arg("content-type: application/json");
        command.arg("--data-binary");
        command.arg("@-");
    }
    command.arg("--write-out");
    command.arg("\n%{http_code}");
    command.arg(request.url);
    for variable in PROXY_ENV_VARS {
        command.env_remove(variable);
    }
    command.stdin(if request.method == HttpMethod::Post {
        Stdio::piped()
    } else {
        Stdio::null()
    });
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());

    let mut child = command.spawn().map_err(|_| ())?;
    if let Some(mut stdin) = child.stdin.take() {
        let body = request.body.unwrap_or(&[]);
        let _ = stdin.write_all(body);
    }
    let stdout = child.stdout.take().ok_or(())?;
    let stderr = child.stderr.take().ok_or(())?;
    let overflow = Arc::new(AtomicBool::new(false));
    let stdout_receiver = spawn_reader(
        stdout,
        Some(MAX_RESPONSE_BYTES + 64),
        Some(overflow.clone()),
    );
    let stderr_receiver = spawn_reader(stderr, Some(MAX_STDERR_BYTES), Some(overflow.clone()));

    let deadline = Instant::now() + request.timeout;
    let mut timed_out = false;
    let mut status = None;
    loop {
        if overflow.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            break;
        }
        match child.try_wait() {
            Ok(Some(exit)) => {
                status = Some(exit);
                break;
            }
            Ok(None) => {}
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
        }
        if Instant::now() >= deadline {
            timed_out = true;
            let _ = child.kill();
            let _ = child.wait();
            break;
        }
        thread::sleep(Duration::from_millis(2));
    }
    if overflow.load(Ordering::SeqCst) || timed_out {
        return Err(());
    }
    let Some(status) = status else {
        return Err(());
    };
    if !status.success() {
        return Err(());
    }
    let output = stdout_receiver
        .recv_timeout(Duration::from_secs(2))
        .map_err(|_| ())?;
    let _ = stderr_receiver.recv_timeout(Duration::from_secs(2));
    if overflow.load(Ordering::SeqCst) {
        return Err(());
    }
    parse_curl_output(&output)
}

fn parse_curl_output(output: &[u8]) -> Result<HttpResponse, ()> {
    let Some(index) = output.iter().rposition(|byte| *byte == b'\n') else {
        return Err(());
    };
    let status_text = String::from_utf8_lossy(&output[index + 1..]);
    let status: u16 = status_text.trim().parse().map_err(|_| ())?;
    if status == 0 {
        return Err(());
    }
    let body = &output[..index];
    if body.len() > MAX_RESPONSE_BYTES {
        return Err(());
    }
    Ok(HttpResponse {
        status,
        body: body.to_vec(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedUrl {
    scheme: String,
    host: String,
    port: Option<String>,
    rest: String,
    has_userinfo: bool,
}

fn parse_url(value: &str) -> Option<ParsedUrl> {
    let value = value.trim_matches(|character: char| character <= ' ');
    let separator = value.find("://")?;
    let scheme = &value[..separator];
    if scheme.is_empty()
        || !scheme.bytes().enumerate().all(|(index, byte)| {
            if index == 0 {
                byte.is_ascii_alphabetic()
            } else {
                byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.')
            }
        })
    {
        return None;
    }
    let after_scheme = &value[separator + 3..];
    let authority_end = after_scheme
        .find(['/', '?', '#'])
        .unwrap_or(after_scheme.len());
    let authority = &after_scheme[..authority_end];
    let rest = &after_scheme[authority_end..];
    if authority.is_empty() {
        return None;
    }
    let (has_userinfo, host_port) = match authority.rsplit_once('@') {
        Some((_, host_port)) => (true, host_port),
        None => (false, authority),
    };
    if host_port.is_empty() {
        return None;
    }
    let (raw_host, port) = if let Some(rest) = host_port.strip_prefix('[') {
        let end = rest.find(']')?;
        let host = &rest[..end];
        if host.is_empty() || host.contains('[') {
            return None;
        }
        let after = &rest[end + 1..];
        let port = if after.is_empty() {
            None
        } else {
            let port = after.strip_prefix(':')?;
            if port.is_empty() || !port.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            Some(port.to_owned())
        };
        (format!("[{host}]"), port)
    } else {
        let (host, port) = match host_port.rsplit_once(':') {
            Some((host, port)) => {
                if host.contains(':')
                    || port.is_empty()
                    || !port.bytes().all(|byte| byte.is_ascii_digit())
                {
                    return None;
                }
                (host, Some(port.to_owned()))
            }
            None => (host_port, None),
        };
        if host.is_empty()
            || host.starts_with('.')
            || host.ends_with('.')
            || host
                .bytes()
                .any(|byte| !(byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_')))
        {
            return None;
        }
        (host.to_owned(), port)
    };
    if raw_host.bytes().any(|byte| byte <= b' ' || byte == 0x7f) {
        return None;
    }
    Some(ParsedUrl {
        scheme: scheme.to_ascii_lowercase(),
        host: raw_host.to_ascii_lowercase(),
        port,
        rest: rest.to_owned(),
        has_userinfo,
    })
}

/// Validate an installer source URL and return its normalized form (I18-R5).
pub fn check_source(label: &str, value: &str) -> Result<String, String> {
    let Some(parsed) = parse_url(value) else {
        return Err(format!("{label} is not a URL: {value}"));
    };
    let local = matches!(parsed.host.as_str(), "localhost" | "127.0.0.1" | "[::1]");
    let http_allowed = parsed.scheme == "https" || (parsed.scheme == "http" && local);
    if parsed.has_userinfo || !http_allowed {
        return Err(format!(
            "{label} must use https (or http to localhost): {value}"
        ));
    }
    let mut normalized = format!("{}://{}", parsed.scheme, parsed.host);
    if let Some(port) = parsed.port {
        normalized.push(':');
        normalized.push_str(&port);
    }
    normalized.push_str(&parsed.rest);
    let normalized = normalized.trim_end_matches('/').to_owned();
    Ok(normalized)
}

/// WHATWG `URLSearchParams` `application/x-www-form-urlencoded` component.
pub fn form_urlencoded_encode(value: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut output = String::with_capacity(value.len());
    for byte in value.as_bytes() {
        let byte = *byte;
        if byte.is_ascii_alphanumeric() || matches!(byte, b'*' | b'-' | b'.' | b'_') {
            output.push(byte as char);
        } else if byte == b' ' {
            output.push('+');
        } else {
            output.push('%');
            output.push(HEX[(byte >> 4) as usize] as char);
            output.push(HEX[(byte & 0x0f) as usize] as char);
        }
    }
    output
}

/// Make a path absolute without collapsing `.`/`..` or resolving symlinks.
///
/// On Windows, non-absolute forms (relative paths, drive-relative `C:...` and
/// root-relative `\dir`) are resolved through `std::path::absolute` so the OS
/// current-drive/current-directory semantics are used. Fails closed when the
/// result is not a rooted absolute path.
pub fn make_absolute_preserving_checked(path: &Path) -> Result<PathBuf, ()> {
    if path.is_absolute() {
        return if path.has_root() {
            Ok(path.to_path_buf())
        } else {
            Err(())
        };
    }
    if cfg!(windows) {
        let absolute = std::path::absolute(path).map_err(|_| ())?;
        if !absolute.is_absolute() || !absolute.has_root() {
            return Err(());
        }
        Ok(absolute)
    } else {
        let cwd = std::env::current_dir().map_err(|_| ())?;
        let absolute = cwd.join(path);
        if !absolute.is_absolute() {
            return Err(());
        }
        Ok(absolute)
    }
}

/// Infallible wrapper retained for lexical fallbacks/tests. Safety-critical
/// callers use `make_absolute_preserving_checked`.
pub fn make_absolute_preserving(path: &Path) -> PathBuf {
    make_absolute_preserving_checked(path).unwrap_or_else(|_| {
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir()
                .map(|cwd| cwd.join(path))
                .unwrap_or_else(|_| path.to_path_buf())
        }
    })
}

/// Lexically normalize a path to an absolute path (no filesystem access).
pub fn normalize_absolute(path: &Path) -> PathBuf {
    let absolute = make_absolute_preserving(path);
    let rooted = absolute.has_root();
    let mut normalized = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !normalized.pop() && !rooted {
                    normalized.push(component.as_os_str());
                }
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    normalized
}

#[derive(Debug)]
enum PathStep {
    Parent,
    Normal(OsString),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WindowsTargetShape {
    Absolute,
    RootRelative,
    Relative,
    /// Drive-relative prefixes (`C:foo`) and malformed UNC shapes cannot be
    /// resolved without Windows per-drive current-directory state; fail closed.
    Unsupported,
}

fn classify_windows_target(target: &str) -> WindowsTargetShape {
    let normalized = target.replace('/', "\\");
    if let Some(rest) = normalized.strip_prefix("\\\\") {
        if rest.starts_with("?\\") || rest.starts_with(".\\") {
            return if rest.len() > 2 {
                WindowsTargetShape::Absolute
            } else {
                WindowsTargetShape::Unsupported
            };
        }
        let mut parts = rest.splitn(3, '\\');
        let server = parts.next().unwrap_or("");
        let share = parts.next().unwrap_or("");
        return if server.is_empty() || share.is_empty() {
            WindowsTargetShape::Unsupported
        } else {
            WindowsTargetShape::Absolute
        };
    }
    let bytes = normalized.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        if bytes.get(2) == Some(&b'\\') {
            return WindowsTargetShape::Absolute;
        }
        return WindowsTargetShape::Unsupported;
    }
    if normalized.starts_with('\\') {
        return WindowsTargetShape::RootRelative;
    }
    WindowsTargetShape::Relative
}

fn decompose_absolute(path: &Path) -> (PathBuf, VecDeque<PathStep>) {
    let mut base = PathBuf::new();
    let mut steps = VecDeque::new();
    for component in path.components() {
        match component {
            Component::Prefix(_) | Component::RootDir => base.push(component.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => steps.push_back(PathStep::Parent),
            Component::Normal(name) => steps.push_back(PathStep::Normal(name.to_os_string())),
        }
    }
    (base, steps)
}

fn decompose_relative(path: &Path) -> VecDeque<PathStep> {
    let mut steps = VecDeque::new();
    for component in path.components() {
        match component {
            Component::CurDir | Component::Prefix(_) | Component::RootDir => {}
            Component::ParentDir => steps.push_back(PathStep::Parent),
            Component::Normal(name) => steps.push_back(PathStep::Normal(name.to_os_string())),
        }
    }
    steps
}

fn prepend_steps(pending: &mut VecDeque<PathStep>, steps: VecDeque<PathStep>) {
    for step in steps.into_iter().rev() {
        pending.push_front(step);
    }
}

fn finish_lexically(mut resolved: PathBuf, pending: &mut VecDeque<PathStep>) -> PathBuf {
    for step in pending.drain(..) {
        match step {
            PathStep::Parent => {
                let _ = resolved.pop();
            }
            PathStep::Normal(name) => resolved.push(name),
        }
    }
    resolved
}

/// Fallible symlink-aware resolver. Returns `Err(())` for ambiguous/unsupported
/// path shapes (notably Windows drive-relative symlink targets and reparse
/// resolution failures) so safety checks can fail closed.
pub fn try_resolve_potential_path(path: &Path) -> Result<PathBuf, ()> {
    let absolute = make_absolute_preserving_checked(path)?;
    if !absolute.is_absolute() || !absolute.has_root() {
        return Err(());
    }
    if let Ok(real) = fs::canonicalize(&absolute) {
        return Ok(real);
    }
    let (mut resolved, mut pending) = decompose_absolute(&absolute);
    if resolved.as_os_str().is_empty() {
        return Err(());
    }
    let mut expansions = 0usize;
    while let Some(step) = pending.pop_front() {
        match step {
            PathStep::Parent => {
                let _ = resolved.pop();
            }
            PathStep::Normal(name) => {
                let candidate = resolved.join(&name);
                match fs::symlink_metadata(&candidate) {
                    Ok(metadata) if metadata.file_type().is_symlink() => {
                        if expansions >= 40 {
                            if cfg!(windows) {
                                return Err(());
                            }
                            resolved.push(name);
                            return Ok(finish_lexically(resolved, &mut pending));
                        }
                        expansions += 1;
                        let target = match fs::read_link(&candidate) {
                            Ok(target) => target,
                            Err(_) if cfg!(windows) => return Err(()),
                            Err(_) => {
                                resolved.push(name);
                                return Ok(finish_lexically(resolved, &mut pending));
                            }
                        };
                        if cfg!(windows) {
                            match classify_windows_target(&target.to_string_lossy()) {
                                WindowsTargetShape::Absolute => {
                                    let (new_base, new_steps) = decompose_absolute(&target);
                                    resolved = new_base;
                                    prepend_steps(&mut pending, new_steps);
                                }
                                WindowsTargetShape::RootRelative => {
                                    let (current_base, _) = decompose_absolute(&resolved);
                                    if current_base.as_os_str().is_empty() {
                                        return Err(());
                                    }
                                    resolved = current_base;
                                    prepend_steps(&mut pending, decompose_relative(&target));
                                }
                                WindowsTargetShape::Relative => {
                                    prepend_steps(&mut pending, decompose_relative(&target));
                                }
                                WindowsTargetShape::Unsupported => return Err(()),
                            }
                        } else if target.is_absolute() {
                            let (new_base, new_steps) = decompose_absolute(&target);
                            resolved = new_base;
                            prepend_steps(&mut pending, new_steps);
                        } else {
                            prepend_steps(&mut pending, decompose_relative(&target));
                        }
                    }
                    Ok(_) => {
                        // On Windows, canonicalizing existing non-symlink
                        // components follows junctions/reparse points so a
                        // following `..` resolves through the real target.
                        if cfg!(windows) {
                            match fs::canonicalize(&candidate) {
                                Ok(real) => resolved = real,
                                Err(_) => return Err(()),
                            }
                        } else {
                            resolved.push(name);
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                        resolved.push(name);
                        return Ok(finish_lexically(resolved, &mut pending));
                    }
                    Err(_) if cfg!(windows) => return Err(()),
                    Err(_) => {
                        resolved.push(name);
                        return Ok(finish_lexically(resolved, &mut pending));
                    }
                }
            }
        }
    }
    Ok(resolved)
}

/// Resolve a path like the filesystem would, following symlinks and applying
/// `..` after symlink resolution. Missing tails are appended lexically, with
/// surplus `..` clamped at the filesystem root. Safety-critical callers should
/// use `try_resolve_potential_path` to observe fail-closed ambiguity errors.
pub fn resolve_potential_path(path: &Path) -> PathBuf {
    try_resolve_potential_path(path).unwrap_or_else(|_| normalize_absolute(path))
}

fn canonicalize_potential(path: &Path) -> PathBuf {
    resolve_potential_path(path)
}

fn compare_paths(left: &Path, right: &Path, platform: Platform) -> bool {
    let left = left.to_string_lossy();
    let right = right.to_string_lossy();
    if platform == Platform::Windows {
        left.to_lowercase() == right.to_lowercase()
    } else {
        left == right
    }
}

/// Whether two paths name the same file once symlinks are resolved; falls back
/// to an absolute lexical path for missing files.
pub fn same_path_with_platform(left: &Path, right: &Path, platform: Platform) -> bool {
    let resolve =
        |path: &Path| fs::canonicalize(path).unwrap_or_else(|_| resolve_potential_path(path));
    compare_paths(&resolve(left), &resolve(right), platform)
}

/// Compare paths after resolving existing ancestors, so a symlinked parent or
/// a not-yet-created target still resolves to the protected file.
pub fn same_path_potential_with_platform(left: &Path, right: &Path, platform: Platform) -> bool {
    compare_paths(
        &canonicalize_potential(left),
        &canonicalize_potential(right),
        platform,
    )
}

fn candidate_names(base: &str, platform: Platform) -> Vec<String> {
    if platform == Platform::Windows {
        let stem = base
            .strip_suffix(".exe")
            .or_else(|| base.strip_suffix(".cmd"))
            .unwrap_or(base);
        vec![format!("{stem}.exe"), format!("{stem}.cmd")]
    } else {
        vec![base.to_owned()]
    }
}

/// Every runnable copy of `base` on PATH, in shell lookup order, deduplicated.
pub fn find_copies_on_path_with(
    path_value: Option<&str>,
    platform: Platform,
    base: &str,
) -> Vec<PathBuf> {
    let separator = if platform == Platform::Windows {
        ';'
    } else {
        ':'
    };
    let names = candidate_names(base, platform);
    let mut seen = HashSet::new();
    let mut copies = Vec::new();
    let path_value = path_value.unwrap_or("");
    for directory in path_value.split(separator) {
        if directory.is_empty() {
            continue;
        }
        for name in &names {
            let candidate = Path::new(directory).join(name);
            let Ok(metadata) = fs::metadata(&candidate) else {
                continue;
            };
            if !metadata.is_file() {
                continue;
            }
            #[cfg(unix)]
            if platform != Platform::Windows {
                use std::os::unix::fs::PermissionsExt;
                if metadata.permissions().mode() & 0o111 == 0 {
                    continue;
                }
            }
            let key = normalize_absolute(&candidate);
            let key = if platform == Platform::Windows {
                PathBuf::from(key.to_string_lossy().to_lowercase())
            } else {
                key
            };
            if seen.insert(key) {
                copies.push(candidate);
            }
        }
    }
    copies
}

pub fn find_copies_on_path(base: &str) -> Vec<PathBuf> {
    let path_value = std::env::var_os("PATH")
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_default();
    find_copies_on_path_with(Some(&path_value), Platform::host(), base)
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

/// UTC ISO-8601 timestamp with millisecond precision (`YYYY-MM-DDTHH:mm:ss.sssZ`).
pub fn iso_timestamp_millis() -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;
    let seconds = millis.div_euclid(1000);
    let remainder_ms = millis.rem_euclid(1000);
    let days = seconds.div_euclid(86_400);
    let seconds_of_day = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{remainder_ms:03}Z",
        seconds_of_day / 3600,
        (seconds_of_day % 3600) / 60,
        seconds_of_day % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_source_matches_pinned_examples() {
        assert_eq!(
            check_source("X", "https://mirror.example.com/openspec/").unwrap(),
            "https://mirror.example.com/openspec"
        );
        assert_eq!(
            check_source("X", "http://127.0.0.1:8765").unwrap(),
            "http://127.0.0.1:8765"
        );
        assert_eq!(
            check_source("X", "http://localhost:9/x").unwrap(),
            "http://localhost:9/x"
        );
        assert_eq!(
            check_source("X", "http://[::1]:8/x").unwrap(),
            "http://[::1]:8/x"
        );
        for unsafe_value in [
            "http://localhost:80@evil.example/x",
            "http://localhost@evil.example",
            "https://user@mirror.example.com",
            "http://127.0.0.1.evil.example/",
            "http://localhost.evil.example",
            "http://mirror.example.com",
            "ftp://localhost/",
            "not a url",
        ] {
            let error = check_source("OPENSPEC_DOWNLOAD_URL", unsafe_value).unwrap_err();
            assert!(error.contains("OPENSPEC_DOWNLOAD_URL"), "{unsafe_value}");
        }
        assert_eq!(
            check_source("X", "not a url").unwrap_err(),
            "X is not a URL: not a url"
        );
        assert_eq!(
            check_source("X", "http://mirror.example.com").unwrap_err(),
            "X must use https (or http to localhost): http://mirror.example.com"
        );
    }

    #[test]
    fn form_encoding_matches_urlsearchparams() {
        assert_eq!(form_urlencoded_encode("a b"), "a+b");
        assert_eq!(form_urlencoded_encode("a\nb"), "a%0Ab");
        assert_eq!(form_urlencoded_encode("safe*-._"), "safe*-._");
        assert_eq!(form_urlencoded_encode("é!"), "%C3%A9%21");
    }

    #[test]
    fn timestamp_shape() {
        let value = iso_timestamp_millis();
        assert_eq!(value.len(), 24, "{value}");
        assert!(value.ends_with('Z'));
        assert!(value.as_bytes()[10] == b'T');
    }

    #[test]
    fn spawn_reader_bounds_output_and_reports_overflow() {
        use std::io::Cursor;

        let overflow = Arc::new(AtomicBool::new(false));
        let receiver = spawn_reader(
            Cursor::new(vec![b'x'; 64]),
            Some(16),
            Some(overflow.clone()),
        );
        let output = receiver
            .recv_timeout(Duration::from_secs(2))
            .expect("reader completes");
        assert!(output.len() <= 16);
        assert!(overflow.load(Ordering::SeqCst));

        let overflow = Arc::new(AtomicBool::new(false));
        let receiver = spawn_reader(Cursor::new(vec![b'y'; 8]), Some(16), Some(overflow.clone()));
        let output = receiver
            .recv_timeout(Duration::from_secs(2))
            .expect("reader completes");
        assert_eq!(output.len(), 8);
        assert!(!overflow.load(Ordering::SeqCst));
    }

    #[test]
    fn windows_candidate_names_include_exe_and_cmd() {
        assert_eq!(
            candidate_names("openspec", Platform::Windows),
            vec!["openspec.exe", "openspec.cmd"]
        );
        assert_eq!(
            candidate_names("openspec", Platform::Linux),
            vec!["openspec"]
        );
    }

    #[test]
    fn form_encoding_escapes_tilde_and_unicode() {
        assert_eq!(form_urlencoded_encode("~"), "%7E");
        assert_eq!(
            form_urlencoded_encode("A-Z_a.z* 0\n\u{e9}"),
            "A-Z_a.z*+0%0A%C3%A9"
        );
    }

    #[test]
    fn path_comparison_and_windows_case_insensitivity() {
        assert!(compare_paths(
            Path::new("C:\\Users\\Test\\OpenSpec"),
            Path::new("c:\\users\\test\\openspec"),
            Platform::Windows
        ));
        assert!(!compare_paths(
            Path::new("/tmp/OpenSpec"),
            Path::new("/tmp/openspec"),
            Platform::Linux
        ));
    }

    #[test]
    fn path_scan_orders_deduplicates_and_requires_executable() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "pentapro-i18-network-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        let first = root.join("first");
        let second = root.join("second");
        fs::create_dir_all(&first).unwrap();
        fs::create_dir_all(&second).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let executable = first.join("openspec");
            fs::write(&executable, "#!/bin/sh\n").unwrap();
            fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
            let non_executable = second.join("openspec");
            fs::write(&non_executable, "#!/bin/sh\n").unwrap();
            fs::set_permissions(&non_executable, fs::Permissions::from_mode(0o644)).unwrap();
            let path_value = format!(
                "{}:{}:{}",
                first.display(),
                first.display(),
                second.display()
            );
            let copies = find_copies_on_path_with(Some(&path_value), Platform::Linux, "openspec");
            assert_eq!(copies, vec![executable]);
        }
        #[cfg(windows)]
        {
            let exe = first.join("openspec.exe");
            let cmd = second.join("openspec.cmd");
            fs::write(&exe, "").unwrap();
            fs::write(&cmd, "").unwrap();
            let path_value = format!(
                "{};{};{}",
                first.display(),
                first.display(),
                second.display()
            );
            let copies = find_copies_on_path_with(Some(&path_value), Platform::Windows, "openspec");
            assert_eq!(copies, vec![exe, cmd]);
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn windows_symlink_target_shapes_are_classified_fail_closed() {
        assert_eq!(
            classify_windows_target("C:\\dir\\target"),
            WindowsTargetShape::Absolute
        );
        assert_eq!(
            classify_windows_target("C:/dir/target"),
            WindowsTargetShape::Absolute
        );
        assert_eq!(
            classify_windows_target("\\\\server\\share\\target"),
            WindowsTargetShape::Absolute
        );
        assert_eq!(
            classify_windows_target("\\\\?\\C:\\target"),
            WindowsTargetShape::Absolute
        );
        assert_eq!(
            classify_windows_target("\\dir\\target"),
            WindowsTargetShape::RootRelative
        );
        assert_eq!(
            classify_windows_target("dir\\target"),
            WindowsTargetShape::Relative
        );
        assert_eq!(
            classify_windows_target("C:"),
            WindowsTargetShape::Unsupported
        );
        assert_eq!(
            classify_windows_target("C:."),
            WindowsTargetShape::Unsupported
        );
        assert_eq!(
            classify_windows_target("C:relative"),
            WindowsTargetShape::Unsupported
        );
        assert_eq!(
            classify_windows_target("\\\\server"),
            WindowsTargetShape::Unsupported
        );
    }

    #[test]
    fn make_absolute_preserving_checked_rejects_unrooted_paths_and_joins_relative() {
        let cwd = std::env::current_dir().unwrap();
        let absolute = make_absolute_preserving_checked(&cwd).unwrap();
        assert_eq!(absolute, cwd);
        let relative = make_absolute_preserving_checked(Path::new("relative/./child")).unwrap();
        assert!(relative.is_absolute());
        assert!(relative.has_root());
        assert!(relative.ends_with("child"));
    }

    #[cfg(windows)]
    #[test]
    fn windows_initial_drive_and_root_relative_paths_resolve_absolute() {
        use std::path::Component;
        let cwd = std::env::current_dir().unwrap();
        let prefix = cwd
            .components()
            .find_map(|component| match component {
                Component::Prefix(prefix) => {
                    Some(prefix.as_os_str().to_string_lossy().into_owned())
                }
                _ => None,
            })
            .expect("windows cwd has a prefix");
        if prefix.len() == 2 && prefix.as_bytes()[1] == b':' {
            let forms = [
                prefix.clone(),
                format!("{prefix}."),
                format!("{prefix}relative"),
                format!("{}root-relative", std::path::MAIN_SEPARATOR),
            ];
            for form in forms {
                let resolved = make_absolute_preserving_checked(Path::new(&form))
                    .unwrap_or_else(|()| panic!("{form} must resolve absolute"));
                assert!(resolved.is_absolute(), "{form} -> {resolved:?}");
                assert!(resolved.has_root(), "{form} -> {resolved:?}");
            }
        }
    }

    #[test]
    fn normalize_absolute_clamps_surplus_parent_dirs_at_root() {
        let mut root = std::env::temp_dir();
        while let Some(parent) = root.parent() {
            root = parent.to_path_buf();
        }
        let odd = root
            .join("a")
            .join("b")
            .join("..")
            .join("..")
            .join("..")
            .join("..")
            .join("c");
        let normalized = normalize_absolute(&odd);
        assert_eq!(normalized, root.join("c"));
        assert!(
            !normalized
                .components()
                .any(|component| matches!(component, Component::ParentDir))
        );
        assert!(!normalized.to_string_lossy().contains("/../"));
    }

    #[cfg(unix)]
    #[test]
    fn resolve_potential_path_follows_symlinks_before_parent_dirs() {
        use std::fs;
        let root =
            std::env::temp_dir().join(format!("pentapro-i18-resolve-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("base")).unwrap();
        fs::create_dir_all(root.join("other/dir")).unwrap();
        let root = fs::canonicalize(&root).unwrap();
        let link = root.join("base/link");
        std::os::unix::fs::symlink(root.join("other/dir"), &link).unwrap();
        let target = root.join("base/link/../target");
        assert_eq!(resolve_potential_path(&target), root.join("other/target"));
        fs::write(root.join("other/target"), "x").unwrap();
        assert_eq!(
            resolve_potential_path(&target),
            fs::canonicalize(root.join("other/target")).unwrap()
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn same_path_potential_resolves_existing_ancestors() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "pentapro-i18-same-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        let real = root.join("real");
        fs::create_dir_all(&real).unwrap();
        let target = real.join("missing.bin");
        assert!(same_path_potential_with_platform(
            &target,
            &target,
            Platform::Linux
        ));
        assert!(!same_path_potential_with_platform(
            &target,
            &real.join("other.bin"),
            Platform::Linux
        ));
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let link = root.join("link");
            symlink(&real, &link).unwrap();
            let existing = real.join("existing.bin");
            fs::write(&existing, "x").unwrap();
            assert!(same_path_with_platform(
                &link.join("existing.bin"),
                &existing,
                Platform::Linux
            ));
            assert!(same_path_potential_with_platform(
                &link.join("missing.bin"),
                &target,
                Platform::Linux
            ));
        }
        let _ = fs::remove_dir_all(&root);
    }
}
