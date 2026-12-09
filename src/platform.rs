//! Small cross-platform helpers for filesystem and process properties.
//!
//! Unix keeps its precise link/mode checks. Windows exposes link counts through
//! `MetadataExt` and has no POSIX mode bits or `O_NOFOLLOW`, so those checks
//! become explicit no-ops where the platform cannot express them.

use std::{
    ffi::OsStr,
    fs::{Metadata, OpenOptions},
    path::Path,
};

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

pub fn single_link(metadata: &Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        metadata.nlink() == 1
    }
    #[cfg(not(unix))]
    {
        // Stable Windows std does not expose a link count; the regular-file and
        // canonical-parent checks remain, and this specific hard-link check is
        // reported as a platform limit.
        let _ = metadata;
        true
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
            self
        }
    }
}
