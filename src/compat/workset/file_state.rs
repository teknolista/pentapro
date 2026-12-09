//! Locked, atomic access to `<global data dir>/worksets/worksets.yaml`.
//!
//! Readers may observe the previous complete file; every writer serializes on
//! `<worksets.yaml>.lock`, refuses a symlinked managed path, and replaces the
//! state through a 0600 temporary file and rename.

use super::{
    WORKSETS_FILE_NAME, Workset, WorksetMember, WorksetsState, code_workspace_path,
    parse_worksets_state, workset_exists, workset_not_found, worksets_file_path,
};
use crate::compat::{
    diagnostic::{ModelError, io_error_code},
    store::assert_managed_path_not_symlink,
};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process, thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const LOCK_DEADLINE: Duration = Duration::from_secs(5);
const LOCK_POLL: Duration = Duration::from_millis(25);
#[cfg(unix)]
const PRIVATE_FILE_MODE: u32 = 0o600;

fn lock_path(file_path: &Path) -> PathBuf {
    let mut value = file_path.as_os_str().to_owned();
    value.push(".lock");
    PathBuf::from(value)
}

fn lock_busy(lock_path: &Path, timed_out: bool, cause: Option<&io::Error>) -> ModelError {
    if timed_out {
        return ModelError::new(
            "workset_file_busy",
            "workset.file",
            "The worksets file is busy.",
            format!(
                "Retry shortly; if this persists, delete the stale lock file {}.",
                lock_path.display()
            ),
        );
    }
    let code = cause
        .map(io_error_code)
        .unwrap_or_else(|| "EACCES".to_owned());
    ModelError::new(
        "workset_file_busy",
        "workset.file",
        format!(
            "Cannot create the worksets lock file {} ({code}).",
            lock_path.display()
        ),
        format!(
            "Check permissions on {}.",
            lock_path.parent().unwrap_or(Path::new(".")).display()
        ),
    )
}

fn file_io_error(file_path: &Path, message: impl Into<String>) -> ModelError {
    ModelError::new(
        "workset_error",
        "workset.file",
        message,
        format!(
            "Check permissions on {}.",
            file_path.parent().unwrap_or(Path::new(".")).display()
        ),
    )
}

fn ownership_token() -> String {
    let mut bytes = [0u8; 16];
    let random = File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut bytes))
        .is_ok();
    let suffix = if random {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    } else {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        format!("{nanos:x}")
    };
    format!("{}:{suffix}", process::id())
}

#[derive(Debug)]
struct FileLock {
    path: PathBuf,
    token: String,
}

impl Drop for FileLock {
    fn drop(&mut self) {
        let Ok(current) = fs::read_to_string(&self.path) else {
            return;
        };
        if current == self.token {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn open_lock_file(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(PRIVATE_FILE_MODE);
    }
    options.open(path)
}

fn acquire_lock(lock_path: &Path) -> Result<FileLock, ModelError> {
    acquire_lock_with(lock_path, LOCK_DEADLINE, LOCK_POLL)
}

fn acquire_lock_with(
    lock_path: &Path,
    deadline: Duration,
    poll: Duration,
) -> Result<FileLock, ModelError> {
    if let Some(parent) = lock_path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(lock_busy(lock_path, false, Some(&error)));
    }
    let expires = Instant::now() + deadline;
    loop {
        match open_lock_file(lock_path) {
            Ok(mut file) => {
                let token = ownership_token();
                if let Err(error) = file.write_all(token.as_bytes()) {
                    let _ = file.sync_all();
                    drop(file);
                    let _ = fs::remove_file(lock_path);
                    return Err(lock_busy(lock_path, false, Some(&error)));
                }
                let _ = file.sync_all();
                return Ok(FileLock {
                    path: lock_path.to_path_buf(),
                    token,
                });
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                if Instant::now() >= expires {
                    return Err(lock_busy(lock_path, true, None));
                }
                thread::sleep(poll);
            }
            Err(error) => return Err(lock_busy(lock_path, false, Some(&error))),
        }
    }
}

fn read_state_file(file_path: &Path) -> Result<WorksetsState, ModelError> {
    let bytes = fs::read(file_path).map_err(|error| {
        file_io_error(
            file_path,
            format!("Could not read the worksets file: {error}"),
        )
    })?;
    parse_worksets_state(&String::from_utf8_lossy(&bytes), file_path)
}

fn write_state_atomic(file_path: &Path, state: &WorksetsState) -> Result<(), ModelError> {
    assert_managed_path_not_symlink(file_path, "workset.file")?;
    let parent = file_path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(|error| {
        file_io_error(
            file_path,
            format!("Could not create the worksets directory: {error}"),
        )
    })?;

    let temp_path = parent.join(format!(
        ".{WORKSETS_FILE_NAME}.{}.{}.tmp",
        process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default()
    ));
    let result = (|| -> io::Result<()> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(PRIVATE_FILE_MODE);
        }
        let mut file = options.open(&temp_path)?;
        file.write_all(state.to_canonical_yaml().as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp_path, file_path)
    })();

    if let Err(error) = result {
        let _ = fs::remove_file(&temp_path);
        return Err(file_io_error(
            file_path,
            format!("Could not write the worksets file: {error}"),
        ));
    }
    Ok(())
}

/// Read the saved worksets. An absent or non-regular file is the empty state;
/// a present but corrupt one is `invalid_workset_file`.
pub fn read_worksets_state(data_dir: &Path) -> Result<WorksetsState, ModelError> {
    read_state_like_upstream(&worksets_file_path(data_dir))
}

/// The lock-scoped facts `workset open` needs before releasing the lock.
#[derive(Debug, Clone)]
pub struct PreparedOpen {
    pub workset: Workset,
    pub surviving: Vec<WorksetMember>,
    pub skipped: Vec<WorksetMember>,
    pub code_workspace_path: PathBuf,
}

/// Load one workset under the lock, partition members by directory existence,
/// regenerate the derived `.code-workspace` for the survivors and release the
/// lock before the caller prompts or spawns.
pub fn prepare_open(data_dir: &Path, name: &str) -> Result<PreparedOpen, ModelError> {
    let file_path = worksets_file_path(data_dir);
    let _lock = acquire_lock(&lock_path(&file_path))?;
    let state = read_state_like_upstream(&file_path)?;
    let workset = state
        .get(name)
        .cloned()
        .ok_or_else(|| workset_not_found(name, &state))?;

    let mut surviving = Vec::new();
    let mut skipped = Vec::new();
    for member in workset.members() {
        if fs::metadata(member.path()).is_ok_and(|metadata| metadata.is_dir()) {
            surviving.push(member.clone());
        } else {
            skipped.push(member.clone());
        }
    }

    if surviving.is_empty() {
        return Err(ModelError::new(
            "workset_no_members_available",
            "workset.member",
            format!("No member folder of workset '{name}' exists on this machine."),
            format!(
                "Recompose it: openspec workset remove {name} --yes && openspec workset create {name} --member <path>"
            ),
        ));
    }

    let code_workspace_path = code_workspace_path(data_dir, name);
    write_code_workspace_atomic(&code_workspace_path, &surviving)?;
    Ok(PreparedOpen {
        workset,
        surviving,
        skipped,
        code_workspace_path,
    })
}

fn code_workspace_error(message: impl Into<String>) -> ModelError {
    ModelError::new(
        "workset_error",
        "workset.file",
        message,
        "Check permissions on the worksets directory and rerun.",
    )
}

fn code_workspace_json(members: &[WorksetMember]) -> Result<String, ModelError> {
    let folders: Vec<serde_json::Value> = members
        .iter()
        .map(|member| serde_json::json!({"name": member.name(), "path": member.path()}))
        .collect();
    let payload = serde_json::json!({"folders": folders});
    let mut text = serde_json::to_string_pretty(&payload).map_err(|error| {
        code_workspace_error(format!("Could not encode the workspace file: {error}"))
    })?;
    text.push('\n');
    Ok(text)
}

fn write_code_workspace_atomic(
    file_path: &Path,
    members: &[WorksetMember],
) -> Result<(), ModelError> {
    assert_managed_path_not_symlink(file_path, "workset.file")?;
    let parent = file_path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(|error| {
        code_workspace_error(format!("Could not create the worksets directory: {error}"))
    })?;

    let text = code_workspace_json(members)?;
    let file_name = file_path
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .unwrap_or(WORKSETS_FILE_NAME);
    let temp_path = parent.join(format!(
        ".{file_name}.{}.{}.tmp",
        process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default()
    ));
    let result = (|| -> io::Result<()> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(PRIVATE_FILE_MODE);
        }
        let mut file = options.open(&temp_path)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp_path, file_path)
    })();

    if let Err(error) = result {
        let _ = fs::remove_file(&temp_path);
        return Err(code_workspace_error(format!(
            "Could not write the derived workspace file: {error}"
        )));
    }
    Ok(())
}

fn read_state_like_upstream(file_path: &Path) -> Result<WorksetsState, ModelError> {
    match fs::metadata(file_path) {
        Ok(metadata) if metadata.is_file() => read_state_file(file_path),
        Ok(_) | Err(_) => Ok(WorksetsState::empty()),
    }
}

/// Add one workset under the lock. A duplicate saved name is `workset_exists`.
pub fn create_workset(data_dir: &Path, name: &str, workset: Workset) -> Result<(), ModelError> {
    let file_path = worksets_file_path(data_dir);
    assert_managed_path_not_symlink(&file_path, "workset.file")?;
    let _lock = acquire_lock(&lock_path(&file_path))?;
    let mut state = read_state_like_upstream(&file_path)?;
    if state.get(name).is_some() {
        return Err(workset_exists(name));
    }
    state.insert(name.to_owned(), workset);
    write_state_atomic(&file_path, &state)
}

/// Remove one saved workset and its derived `.code-workspace`, if present.
pub fn remove_workset(data_dir: &Path, name: &str) -> Result<(), ModelError> {
    let file_path = worksets_file_path(data_dir);
    assert_managed_path_not_symlink(&file_path, "workset.file")?;
    let _lock = acquire_lock(&lock_path(&file_path))?;
    let mut state = read_state_like_upstream(&file_path)?;
    if state.get(name).is_none() {
        return Err(workset_not_found(name, &state));
    }
    state.remove(name);
    write_state_atomic(&file_path, &state)?;

    let derived = code_workspace_path(data_dir, name);
    match fs::remove_file(&derived) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(file_io_error(
            &derived,
            format!("Could not remove the derived workspace file: {error}"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Temp(PathBuf);

    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "pentapro-workset-file-state-{}-{}",
                process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).expect("temp");
            Self(path)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn workset(name: &str) -> Workset {
        Workset::new(
            None,
            vec![super::super::WorksetMember::new(
                name,
                format!("/srv/{name}"),
            )],
        )
    }

    #[test]
    fn lock_contention_times_out_without_stealing() {
        let temp = Temp::new();
        let lock = temp.0.join("worksets.yaml.lock");
        fs::write(&lock, "another-owner").expect("lock");
        let error = acquire_lock_with(&lock, Duration::from_millis(40), Duration::from_millis(5))
            .expect_err("busy");
        assert_eq!(error.code, "workset_file_busy");
        assert_eq!(fs::read_to_string(&lock).expect("lock"), "another-owner");
    }

    #[cfg(unix)]
    #[test]
    fn lock_file_is_private_and_removed_by_its_owner() {
        use std::os::unix::fs::PermissionsExt;

        let temp = Temp::new();
        let path = temp.0.join("worksets.yaml.lock");
        let lock = acquire_lock(&path).expect("lock");
        let mode = fs::metadata(&path).expect("metadata").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        drop(lock);
        assert!(!path.exists());
    }

    #[test]
    fn absent_state_reads_empty_and_round_trips_by_name() {
        let temp = Temp::new();
        assert!(read_worksets_state(&temp.0).expect("empty").is_empty());
        create_workset(&temp.0, "beta", workset("b")).expect("beta");
        create_workset(&temp.0, "alpha", workset("a")).expect("alpha");
        assert!(create_workset(&temp.0, "alpha", workset("a")).is_err());

        let state = read_worksets_state(&temp.0).expect("state");
        assert_eq!(
            state.worksets().map(|(name, _)| name).collect::<Vec<_>>(),
            ["alpha", "beta"]
        );
        let path = worksets_file_path(&temp.0);
        assert_eq!(
            fs::read_to_string(&path).expect("bytes"),
            "version: 1\nworksets:\n  alpha:\n    members:\n      - name: a\n        path: /srv/a\n  beta:\n    members:\n      - name: b\n        path: /srv/b\n"
        );
        assert!(!lock_path(&path).exists());
    }
}
