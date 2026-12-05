//! I5 shell-completion surface.

pub mod assets;
pub mod cli;
pub mod install;
pub mod registry;
pub mod resolver;
pub mod scripts;

pub use cli::{cli_complete, cli_completion};
