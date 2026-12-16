//! `openspec` compatibility shim forwarding to the sibling Engine binary.
//!
//! The shim performs no tool work itself: it resolves the sibling `pentapro`
//! executable, prepends `compat openspec`, inherits standard streams and exits
//! with the forwarded status. Missing siblings fail before any side effect.

use std::{env, path::PathBuf, process::Command};

fn sibling_engine() -> std::io::Result<PathBuf> {
    let current = env::current_exe()?;
    let parent = current.parent().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "could not determine the openspec binary directory",
        )
    })?;
    let name = format!("pentapro{}", env::consts::EXE_SUFFIX);
    Ok(parent.join(name))
}

fn main() {
    let sibling = match sibling_engine() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("openspec: could not locate the sibling pentapro binary: {error}");
            std::process::exit(1);
        }
    };

    let mut command = Command::new(&sibling);
    command
        .arg("compat")
        .arg("openspec")
        .args(env::args_os().skip(1));

    match command.status() {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(error) => {
            eprintln!(
                "openspec: could not run sibling Engine binary at {}: {error}",
                sibling.display()
            );
            std::process::exit(1);
        }
    }
}
