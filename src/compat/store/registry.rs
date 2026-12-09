//! Atomic, locked store-registry writes.
//!
//! The registry is shared machine-local state. Every mutation reads and writes
//! it under `<registry>.lock`; the lock is a 0600 exclusive file with no stale
//! stealing, a 5 s deadline and a 25 ms poll. The registry itself is written to
//! a 0600 temporary file in the same directory and renamed into place.

use super::{
    StoreBackend, StoreRegistry, assert_managed_path_not_symlink, read_store_registry,
    store_registry_path,
};
use crate::compat::{
    diagnostic::{ModelError, io_error_code},
    store::inspect::store_not_found,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryCommit {
    pub path: PathBuf,
    pub store_root: PathBuf,
    pub registered: bool,
    pub already_registered: bool,
}

fn lock_busy(lock_path: &Path, timed_out: bool, cause: Option<&io::Error>) -> ModelError {
    if timed_out {
        return ModelError::new(
            "store_registry_busy",
            "store.registry",
            "Store registry is busy.",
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
        "store_registry_busy",
        "store.registry",
        format!(
            "Cannot create the registry lock file {} ({code}).",
            lock_path.display()
        ),
        format!(
            "Check permissions on {}.",
            lock_path.parent().unwrap_or(Path::new(".")).display()
        ),
    )
}

fn registry_io_error(registry_path: &Path, message: impl Into<String>) -> ModelError {
    ModelError::new(
        "store_error",
        "store.registry",
        message,
        format!("Repair or remove {}.", registry_path.display()),
    )
}

fn normalize_for_comparison(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| crate::compat::root::resolve_lexical(path))
}

fn same_checkout(actual: &StoreBackend, expected: &StoreBackend) -> bool {
    normalize_for_comparison(Path::new(actual.local_path()))
        == normalize_for_comparison(Path::new(expected.local_path()))
        && actual.branch() == expected.branch()
}

fn same_backend(actual: &StoreBackend, expected: &StoreBackend) -> bool {
    same_checkout(actual, expected) && actual.remote() == expected.remote()
}

fn changed_backend(id: &str) -> ModelError {
    ModelError::new(
        "store_registry_changed",
        "store.registry",
        format!("Store '{id}' changed before cleanup completed."),
        "Retry the cleanup command after reviewing the current store registration.",
    )
}

fn assert_expected_backend(
    id: &str,
    actual: &StoreBackend,
    expected: Option<&StoreBackend>,
) -> Result<(), ModelError> {
    if expected.is_some_and(|expected| !same_backend(actual, expected)) {
        return Err(changed_backend(id));
    }
    Ok(())
}

/// One checkout per id and one id per checkout, compared canonically.
pub fn assert_no_conflict(
    registry: Option<&StoreRegistry>,
    id: &str,
    backend: &StoreBackend,
) -> Result<(), ModelError> {
    let Some(registry) = registry else {
        return Ok(());
    };
    let next_path = normalize_for_comparison(Path::new(backend.local_path()));

    for (entry_id, entry) in registry.stores() {
        let entry_path = normalize_for_comparison(Path::new(entry.local_path()));
        if entry_id == id && entry_path == next_path {
            continue;
        }
        if entry_id == id {
            return Err(ModelError::new(
                "store_id_conflict",
                "store.id",
                format!(
                    "Store '{id}' is already registered at {}. One checkout per store id is supported on this machine.",
                    entry.local_path()
                ),
                format!(
                    "Use the existing registration, or run openspec store unregister {id} first to switch this id to a different checkout."
                ),
            ));
        }
        if entry_path == next_path {
            return Err(ModelError::new(
                "store_path_conflict",
                "store.root",
                format!("Store path is already registered as '{entry_id}'."),
                format!("Use the existing '{entry_id}' registration or choose a different path."),
            ));
        }
    }
    Ok(())
}

fn ownership_token() -> String {
    let mut bytes = [0u8; 16];
    let random = File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut bytes))
        .is_ok();
    let suffix = if random {
        bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    } else {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        format!("{nanos:x}")
    };
    format!("{}:{}", process::id(), suffix)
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
                // Some filesystems support exclusive creation but not fsync;
                // the token is still visible to cooperating processes.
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

fn write_registry_atomic(registry_path: &Path, registry: &StoreRegistry) -> Result<(), ModelError> {
    assert_managed_path_not_symlink(registry_path, "store.registry")?;
    let parent = registry_path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(|error| {
        registry_io_error(
            registry_path,
            format!("Could not create the registry directory: {error}"),
        )
    })?;

    let temp_path = parent.join(format!(
        ".registry.yaml.{}.{}.tmp",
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
        file.write_all(registry.to_canonical_yaml().as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp_path, registry_path)
    })();

    if let Err(error) = result {
        let _ = fs::remove_file(&temp_path);
        return Err(registry_io_error(
            registry_path,
            format!("Could not write the store registry: {error}"),
        ));
    }
    Ok(())
}

/// Read the registry under the lock, enforce conflicts and write the new entry
/// only when the backend or its observed remote changed.
pub fn commit_registration(
    global_data_dir: &Path,
    id: &str,
    backend: &StoreBackend,
) -> Result<RegistryCommit, ModelError> {
    let registry_path = store_registry_path(global_data_dir);
    let lock_path = registry_path.with_extension("yaml.lock");
    assert_managed_path_not_symlink(&registry_path, "store.registry")?;
    let lock = acquire_lock(&lock_path)?;

    let result = (|| -> Result<RegistryCommit, ModelError> {
        let registry = read_store_registry(Some(global_data_dir))?;
        let existing = registry.as_ref().and_then(|registry| registry.get(id));
        let already_registered = existing.is_some_and(|entry| same_checkout(entry, backend));
        let up_to_date = existing.is_some_and(|entry| same_backend(entry, backend));

        let mut registered = false;
        if !up_to_date {
            assert_no_conflict(registry.as_ref(), id, backend)?;
            let mut next = registry.unwrap_or_else(StoreRegistry::empty);
            next.insert(id.to_owned(), backend.clone());
            write_registry_atomic(&registry_path, &next)?;
            registered = true;
        }

        Ok(RegistryCommit {
            path: registry_path.clone(),
            store_root: PathBuf::from(backend.local_path()),
            registered,
            already_registered,
        })
    })();

    drop(lock);
    result
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryRemoval {
    pub path: PathBuf,
    pub backend: StoreBackend,
}

/// Remove one registration under the lock, keeping the files. The expected
/// backend comes from the caller's pre-lock read; a changed entry fails with
/// `store_registry_changed` before any write.
pub fn unregister_registration(
    global_data_dir: &Path,
    id: &str,
    expected: Option<&StoreBackend>,
) -> Result<RegistryRemoval, ModelError> {
    remove_registration_with(global_data_dir, id, expected, |_, _| Ok(()))
}

/// Remove one registration under the lock after the caller's guards pass. The
/// callback runs inside the lock but before the registry write, and `remove`
/// uses it for every deletion guard.
pub fn remove_registration_with<F>(
    global_data_dir: &Path,
    id: &str,
    expected: Option<&StoreBackend>,
    before_commit: F,
) -> Result<RegistryRemoval, ModelError>
where
    F: FnOnce(&StoreBackend, &StoreRegistry) -> Result<(), ModelError>,
{
    let registry_path = store_registry_path(global_data_dir);
    let lock_path = registry_path.with_extension("yaml.lock");
    assert_managed_path_not_symlink(&registry_path, "store.registry")?;
    let lock = acquire_lock(&lock_path)?;

    let result = (|| -> Result<RegistryRemoval, ModelError> {
        let registry = read_store_registry(Some(global_data_dir))?;
        let backend = registry
            .as_ref()
            .and_then(|registry| registry.get(id))
            .cloned()
            .ok_or_else(|| store_not_found(id))?;
        assert_expected_backend(id, &backend, expected)?;
        let mut next = registry.unwrap_or_else(StoreRegistry::empty);
        next.remove(id);
        before_commit(&backend, &next)?;
        write_registry_atomic(&registry_path, &next)?;
        Ok(RegistryRemoval {
            path: registry_path.clone(),
            backend,
        })
    })();

    drop(lock);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Temp(PathBuf);

    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "pentapro-store-registry-{}-{}",
                std::process::id(),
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

    fn backend(root: &Path) -> StoreBackend {
        StoreBackend::git(root.to_string_lossy().into_owned(), None, None)
    }

    #[test]
    fn conflict_rules_compare_canonical_paths() {
        let temp = Temp::new();
        let first = temp.0.join("first");
        let second = temp.0.join("second");
        fs::create_dir_all(&first).expect("first");
        fs::create_dir_all(&second).expect("second");
        let mut registry = StoreRegistry::empty();
        registry.insert("acme".to_owned(), backend(&first));

        assert!(
            assert_no_conflict(Some(&registry), "acme", &backend(&first)).is_ok(),
            "the same checkout is allowed"
        );
        let error = assert_no_conflict(Some(&registry), "acme", &backend(&second)).expect_err("id");
        assert_eq!(error.code, "store_id_conflict");
        assert_eq!(error.target, "store.id");

        let error =
            assert_no_conflict(Some(&registry), "other", &backend(&first)).expect_err("path");
        assert_eq!(error.code, "store_path_conflict");
        assert_eq!(error.target, "store.root");
    }

    #[test]
    fn unregister_rejects_a_backend_changed_after_the_prelock_read() {
        let temp = Temp::new();
        let root = temp.0.join("store");
        fs::create_dir_all(&root).expect("store");
        let data = temp.0.join("data");
        let first = backend(&root);
        commit_registration(&data, "acme", &first).expect("first");
        let expected = read_store_registry(Some(&data))
            .expect("read")
            .expect("registry")
            .get("acme")
            .cloned()
            .expect("entry");

        let changed = StoreBackend::git(
            root.to_string_lossy().into_owned(),
            Some("https://changed.test/acme.git".to_owned()),
            None,
        );
        commit_registration(&data, "acme", &changed).expect("changed");
        let before = fs::read_to_string(store_registry_path(&data)).expect("registry");

        let error =
            unregister_registration(&data, "acme", Some(&expected)).expect_err("changed backend");
        assert_eq!(error.code, "store_registry_changed");
        assert_eq!(error.target, "store.registry");
        assert_eq!(
            error.message,
            "Store 'acme' changed before cleanup completed."
        );
        assert_eq!(
            error.fix,
            "Retry the cleanup command after reviewing the current store registration."
        );
        assert_eq!(
            fs::read_to_string(store_registry_path(&data)).expect("registry"),
            before,
            "a changed registration must not be written"
        );
        assert!(root.is_dir(), "the store folder must not be touched");
    }

    #[test]
    fn remove_checks_the_changed_backend_before_calling_deletion_guards() {
        let temp = Temp::new();
        let root = temp.0.join("store");
        fs::create_dir_all(&root).expect("store");
        let data = temp.0.join("data");
        let first = backend(&root);
        commit_registration(&data, "acme", &first).expect("first");
        let expected = read_store_registry(Some(&data))
            .expect("read")
            .expect("registry")
            .get("acme")
            .cloned()
            .expect("entry");

        let changed = StoreBackend::git(
            root.to_string_lossy().into_owned(),
            None,
            Some("release".to_owned()),
        );
        commit_registration(&data, "acme", &changed).expect("changed");
        let before = fs::read_to_string(store_registry_path(&data)).expect("registry");

        let mut guard_ran = false;
        let error = remove_registration_with(&data, "acme", Some(&expected), |_, _| {
            guard_ran = true;
            Ok(())
        })
        .expect_err("changed backend");
        assert_eq!(error.code, "store_registry_changed");
        assert_eq!(error.target, "store.registry");
        assert!(!guard_ran, "path/deletion guards must not run");
        assert_eq!(
            fs::read_to_string(store_registry_path(&data)).expect("registry"),
            before,
            "a changed registration must not be written"
        );
        assert!(root.is_dir(), "the store folder must not be deleted");
    }

    #[test]
    fn commit_is_idempotent_and_refreshes_an_observed_remote() {
        let temp = Temp::new();
        let root = temp.0.join("store");
        fs::create_dir_all(&root).expect("store");
        let data = temp.0.join("data");
        let id = "acme";
        let first = backend(&root);
        let committed = commit_registration(&data, id, &first).expect("first");
        assert!(committed.registered);
        assert!(!committed.already_registered);

        let second = commit_registration(&data, id, &first).expect("second");
        assert!(!second.registered);
        assert!(second.already_registered);

        let with_remote = StoreBackend::git(
            root.to_string_lossy().into_owned(),
            Some("https://observed.test/acme.git".to_owned()),
            None,
        );
        let refreshed = commit_registration(&data, id, &with_remote).expect("refresh");
        assert!(refreshed.registered);
        assert!(refreshed.already_registered);
        let registry = fs::read_to_string(store_registry_path(&data)).expect("registry");
        assert!(registry.contains("remote: https://observed.test/acme.git"));
    }

    #[test]
    fn lock_contention_times_out_without_stealing() {
        let temp = Temp::new();
        let lock_path = temp.0.join("registry.yaml.lock");
        fs::write(&lock_path, "another-owner").expect("lock");
        let error = acquire_lock_with(
            &lock_path,
            Duration::from_millis(40),
            Duration::from_millis(5),
        )
        .expect_err("busy");
        assert_eq!(error.code, "store_registry_busy");
        assert!(error.message.contains("busy"));
        assert_eq!(
            fs::read_to_string(&lock_path).expect("lock"),
            "another-owner"
        );
    }

    #[cfg(unix)]
    #[test]
    fn registry_write_is_private_and_atomic() {
        use std::os::unix::fs::PermissionsExt;

        let temp = Temp::new();
        let root = temp.0.join("store");
        fs::create_dir_all(&root).expect("store");
        let data = temp.0.join("data");
        commit_registration(&data, "acme", &backend(&root)).expect("commit");
        let path = store_registry_path(&data);
        let mode = fs::metadata(&path).expect("registry").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let entries: Vec<_> = fs::read_dir(path.parent().expect("parent"))
            .expect("entries")
            .map(|entry| entry.expect("entry").file_name())
            .collect();
        assert_eq!(entries, vec![std::ffi::OsString::from("registry.yaml")]);
    }
}
