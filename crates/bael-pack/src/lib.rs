//! Deterministic Markdown, AST skeleton, tree, and Git diff context exporter
//! for Bael.
//!
//! Depends strictly on `bael-model` and `bael-scan` (plus optional `arboard`
//! behind `clipboard` and optional `bael-ast` behind `ast-skeleton`).

#[cfg(feature = "clipboard")]
mod clipboard;
mod config;
mod diff;
mod filter;
mod markdown;
mod tree;

#[cfg(feature = "clipboard")]
pub use clipboard::copy_to_clipboard;
pub use config::load_config;
pub use markdown::pack;
pub use tree::render_tree;
