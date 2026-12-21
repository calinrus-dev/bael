//! Cross-platform Git, GitHub CLI, and surgical CI failure extraction for Bael.
//!
//! Built with zero C/OpenSSL/libgit2 dependencies for fast, clean builds on
//! Linux and Windows MSVC.

mod ci_extract;
mod git;
mod github;
mod runner;

pub use ci_extract::extract_failure_blocks;
pub use git::{git_status, git_timeline};
pub use github::{gh_ci_failures, gh_status};
