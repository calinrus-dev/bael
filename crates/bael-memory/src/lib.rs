//! Shared repository agent memory (`.bael/memory/`) and Markdown docs index.
//!
//! Stores human-readable TOML-frontmatter Markdown notes (`+++ ... +++`) inside
//! `<repo>/.bael/memory/<id>.md` with deterministic BM25-weighted search and
//! path-prefix boosting, plus zero-config project documentation discovery.

mod docs;
mod search;
mod storage;

pub use docs::{list_project_docs, read_project_doc};
pub use search::query_memory;
pub use storage::{add_entry, delete_entry, list_entries};
