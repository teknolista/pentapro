//! Small cross-platform helpers for filesystem and process properties.
//!
//! Unix keeps its precise link/mode checks. Stable `std` does not expose a
//! Windows hard-link count through `MetadataExt`, so Windows obtains it from an
//! open handle with `GetFileInformationByHandle`. The former Windows no-op is
//! removed: a failed query is an error (fail closed), never a pass.

use std::{
    ffi::OsStr,
    fs::{File, Metadata, OpenOptions},
    path::Path,
};

/// A failed platform query. Callers map it to their own error code.
#[derive(Debug, Clone)]
pub struct LinkError(pub String);

pub type LinkResult<T> = std::result::Result<T, LinkError>;

/// Account for the Unix-only helper so the strict inventory stays two-sided.
#[cfg(unix)]
fn single_link(metadata: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    metadata.nlink() == 1
}

/// Check the link count of a path the caller has already inspected.
///
/// Unix uses the caller's metadata (no extra stat). Windows opens the path with
/// `FILE_FLAG_OPEN_REPARSE_POINT` so a reparse point is not followed, then
/// queries the handle: a reparse point, a link count other than one or a failed
/// query is refused. A concurrent swap remains I12 TOCTOU scope.
pub fn single_link_path(path: &Path, metadata: &Metadata) -> LinkResult<bool> {
    #[cfg(unix)]
    {
        let _ = path;
        Ok(single_link(metadata))
    }
    #[cfg(not(unix))]
    {
        let _ = metadata;
        windows_link::path_is_single_link(path).map_err(|e| LinkError(e.to_string()))
    }
}

/// Check the link count of an already-open file handle.
pub fn single_link_file(file: &File) -> LinkResult<bool> {
    #[cfg(unix)]
    {
        let metadata = file
            .metadata()
            .map_err(|e| LinkError(format!("file metadata: {e}")))?;
        Ok(single_link(&metadata))
    }
    #[cfg(not(unix))]
    {
        windows_link::handle_is_single_link(file).map_err(|e| LinkError(e.to_string()))
    }
}

#[cfg(windows)]
mod windows_link {
    use std::ffi::c_void;
    use std::fs::{File, OpenOptions};
    use std::io;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::Path;

    const FILE_READ_ATTRIBUTES: u32 = 0x0000_0080;
    const FILE_SHARE_READ: u32 = 0x0000_0001;
    const FILE_SHARE_WRITE: u32 = 0x0000_0002;
    const FILE_SHARE_DELETE: u32 = 0x0000_0004;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;

    #[repr(C)]
    struct ByHandleFileInformation {
        file_attributes: u32,
        creation_time_low: u32,
        creation_time_high: u32,
        last_access_time_low: u32,
        last_access_time_high: u32,
        last_write_time_low: u32,
        last_write_time_high: u32,
        volume_serial_number: u32,
        file_size_high: u32,
        file_size_low: u32,
        number_of_links: u32,
        file_index_high: u32,
        file_index_low: u32,
    }

    #[allow(non_snake_case)]
    unsafe extern "system" {
        fn GetFileInformationByHandle(
            file: *mut c_void,
            information: *mut ByHandleFileInformation,
        ) -> i32;
    }

    pub fn path_is_single_link(path: &Path) -> io::Result<bool> {
        let file = OpenOptions::new()
            .access_mode(FILE_READ_ATTRIBUTES)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)?;
        handle_is_single_link(&file)
    }

    fn get_information(handle: *mut c_void) -> io::Result<ByHandleFileInformation> {
        let mut information: ByHandleFileInformation = unsafe { std::mem::zeroed() };
        let queried = unsafe { GetFileInformationByHandle(handle, &mut information) };
        if queried == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(information)
    }

    pub fn handle_is_single_link(file: &File) -> io::Result<bool> {
        let information = get_information(file.as_raw_handle())?;
        if information.file_attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Ok(false);
        }
        Ok(information.number_of_links == 1)
    }

    pub fn handle_identity(file: &File) -> io::Result<super::FileIdentity> {
        let information = get_information(file.as_raw_handle())?;
        Ok(super::FileIdentity {
            volume: information.volume_serial_number as u64,
            index: ((information.file_index_high as u64) << 32) | information.file_index_low as u64,
        })
    }

    pub fn handle_link_count(file: &File) -> io::Result<u64> {
        Ok(get_information(file.as_raw_handle())?.number_of_links as u64)
    }

    pub fn handle_is_reparse(file: &File) -> io::Result<bool> {
        let information = get_information(file.as_raw_handle())?;
        Ok(information.file_attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0)
    }

    #[cfg(test)]
    pub fn invalid_handle_is_refused() -> io::Result<bool> {
        get_information(std::ptr::null_mut()).map(|information| information.number_of_links == 1)
    }
}

pub fn is_absolute_path(path: &Path) -> bool {
    if path.is_absolute() {
        return true;
    }
    #[cfg(windows)]
    {
        // Node's path.isAbsolute treats a leading separator as absolute on
        // Windows (drive-relative root); Rust's Path::is_absolute does not.
        let text = path.as_os_str().to_string_lossy();
        text.starts_with('/') || text.starts_with('\\')
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn is_executable(metadata: &Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        let _ = metadata;
        false
    }
}

pub fn mode_bits(metadata: &Metadata) -> Option<u32> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        Some(metadata.permissions().mode() & 0o777)
    }
    #[cfg(not(unix))]
    {
        let _ = metadata;
        None
    }
}

pub fn file_token(metadata: &Metadata) -> (u64, u64, u64) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        (
            metadata.mtime() as u64,
            metadata.mtime_nsec() as u64,
            metadata.ino(),
        )
    }
    #[cfg(not(unix))]
    {
        let modified = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok());
        match modified {
            Some(duration) => (duration.as_secs(), duration.subsec_nanos() as u64, 0),
            None => (0, 0, 0),
        }
    }
}

pub fn same_file(left: &Metadata, right: &Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        (left.dev(), left.ino()) == (right.dev(), right.ino())
    }
    #[cfg(not(unix))]
    {
        left.len() == right.len() && left.modified().ok() == right.modified().ok()
    }
}

/// Stable identity of an opened file, used to recognize a two-link publication.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileIdentity {
    pub volume: u64,
    pub index: u64,
}

/// Read-only open that refuses to follow a leaf symlink and never blocks on a FIFO.
pub fn open_read_nofollow(path: &Path) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(not(unix))]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 0x0000_0001;
        const FILE_SHARE_WRITE: u32 = 0x0000_0002;
        const FILE_SHARE_DELETE: u32 = 0x0000_0004;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        options
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    options.open(path)
}

/// Stable identity from an opened handle.
pub fn file_identity(file: &File) -> std::io::Result<FileIdentity> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let metadata = file.metadata()?;
        Ok(FileIdentity {
            volume: metadata.dev(),
            index: metadata.ino(),
        })
    }
    #[cfg(not(unix))]
    {
        windows_link::handle_identity(file)
    }
}

/// Link count from an opened handle.
pub fn link_count_file(file: &File) -> std::io::Result<u64> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Ok(file.metadata()?.nlink())
    }
    #[cfg(not(unix))]
    {
        windows_link::handle_link_count(file)
    }
}

/// Whether an opened handle points at a reparse point (Windows) or symlink (Unix).
pub fn is_reparse_file(file: &File) -> std::io::Result<bool> {
    #[cfg(unix)]
    {
        Ok(file.metadata()?.file_type().is_symlink())
    }
    #[cfg(not(unix))]
    {
        windows_link::handle_is_reparse(file)
    }
}

/// Flush a directory entry after a rename or removal on Unix.
pub fn sync_dir(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        File::open(path)?.sync_all()
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Ok(())
    }
}

pub fn os_string_from_bytes(bytes: Vec<u8>) -> std::ffi::OsString {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        std::ffi::OsString::from_vec(bytes)
    }
    #[cfg(not(unix))]
    {
        std::ffi::OsString::from(String::from_utf8_lossy(&bytes).into_owned())
    }
}

pub fn os_bytes(value: &OsStr) -> Vec<u8> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        value.as_bytes().to_vec()
    }
    #[cfg(not(unix))]
    {
        value.to_string_lossy().as_bytes().to_vec()
    }
}

pub trait PlatformOpenOptions {
    fn private(&mut self) -> &mut Self;
    fn private_mode(&mut self, mode: u32) -> &mut Self;
    fn nofollow(&mut self) -> &mut Self;
}

impl PlatformOpenOptions for OpenOptions {
    fn private(&mut self) -> &mut Self {
        self.private_mode(0o600)
    }

    fn private_mode(&mut self, mode: u32) -> &mut Self {
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            self.mode(mode)
        }
        #[cfg(not(unix))]
        {
            let _ = mode;
            self
        }
    }

    fn nofollow(&mut self) -> &mut Self {
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            self.custom_flags(libc::O_NOFOLLOW)
        }
        #[cfg(not(unix))]
        {
            use std::os::windows::fs::OpenOptionsExt;
            const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
            self.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn path_and_file_helpers_count_links() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("pentapro-link-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("file.txt");
        std::fs::write(&file, b"x").unwrap();

        let metadata = std::fs::symlink_metadata(&file).unwrap();
        assert!(single_link_path(&file, &metadata).unwrap());

        let hard = dir.join("hard.txt");
        std::fs::hard_link(&file, &hard).unwrap();
        let linked = std::fs::symlink_metadata(&file).unwrap();
        assert!(!single_link_path(&file, &linked).unwrap());
        assert!(!single_link_file(&std::fs::File::open(&file).unwrap()).unwrap());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[test]
    fn invalid_handle_is_refused() {
        assert!(windows_link::invalid_handle_is_refused().is_err());
    }

    #[cfg(windows)]
    #[test]
    fn windows_helpers_refuse_two_links() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("pentapro-winlink-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("file.txt");
        std::fs::write(&file, b"x").unwrap();

        let opened = std::fs::File::open(&file).unwrap();
        assert!(single_link_file(&opened).unwrap());
        let metadata = std::fs::symlink_metadata(&file).unwrap();
        assert!(single_link_path(&file, &metadata).unwrap());

        let hard = dir.join("hard.txt");
        std::fs::hard_link(&file, &hard).unwrap();
        let opened = std::fs::File::open(&file).unwrap();
        assert!(!single_link_file(&opened).unwrap());
        let linked = std::fs::symlink_metadata(&file).unwrap();
        assert!(!single_link_path(&file, &linked).unwrap());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
