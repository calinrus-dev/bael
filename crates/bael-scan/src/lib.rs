//! Parallel `.gitignore`-respecting repository scanner, polyglot classifier,
//! exact line counter, BPE-calibrated token estimator, and statistical rollup
//! engine for Bael.

mod classify;
mod metrics;
mod stats;
mod walker;

pub use classify::{classify_role, detect_language};
pub use metrics::{count_lines, estimate_tokens, is_likely_binary};
pub use stats::{build_dir_tree, build_overview, build_stats};
pub use walker::{ScanOptions, ScanResult, scan_repo, scan_repo_with_options};
