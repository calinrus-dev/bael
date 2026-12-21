use std::collections::BTreeMap;
use std::fmt::Write;

use bael_model::FileEntry;

#[derive(Default)]
struct TreeNode<'a> {
    dirs: BTreeMap<&'a str, TreeNode<'a>>,
    files: Vec<(&'a str, &'a FileEntry)>,
    total_files: usize,
    total_lines: usize,
    total_tokens: usize,
}

impl<'a> TreeNode<'a> {
    fn insert(&mut self, segments: &[&'a str], entry: &'a FileEntry) {
        self.total_files += 1;
        self.total_lines += entry.lines;
        self.total_tokens += entry.tokens;

        match segments {
            [file_name] => {
                self.files.push((file_name, entry));
            }
            [dir_name, rest @ ..] => {
                self.dirs.entry(dir_name).or_default().insert(rest, entry);
            }
            [] => {}
        }
    }

    fn render(
        &self,
        out: &mut String,
        prefix: &str,
        current_depth: usize,
        max_depth: Option<usize>,
    ) {
        if max_depth.is_some_and(|limit| current_depth >= limit) {
            return;
        }

        let dir_count = self.dirs.len();
        let file_count = self.files.len();
        let total_items = dir_count + file_count;

        for (idx, (dir_name, child)) in self.dirs.iter().enumerate() {
            let is_last = idx + 1 == total_items;
            let connector = if is_last { "└── " } else { "├── " };
            let file_label = if child.total_files == 1 {
                "file"
            } else {
                "files"
            };
            let _ = writeln!(
                out,
                "{prefix}{connector}{dir_name}/ ({} {file_label}, {} L)",
                child.total_files, child.total_lines
            );
            let child_prefix = if is_last {
                format!("{prefix}    ")
            } else {
                format!("{prefix}│   ")
            };
            child.render(out, &child_prefix, current_depth + 1, max_depth);
        }

        for (idx, (file_name, entry)) in self.files.iter().enumerate() {
            let is_last = dir_count + idx + 1 == total_items;
            let connector = if is_last { "└── " } else { "├── " };
            let _ = writeln!(
                out,
                "{prefix}{connector}{file_name} [{} · {} L]",
                entry.role, entry.lines
            );
        }
    }
}

/// Render a deterministic Unicode repository tree with directory rollups,
/// line counts, and role tags.
pub fn render_tree(entries: &[&FileEntry], max_depth: Option<usize>) -> String {
    let mut root = TreeNode::default();
    for &entry in entries {
        let segments: Vec<&str> = entry.path.segments().collect();
        root.insert(&segments, entry);
    }

    let mut out = String::new();
    let root_label = if root.total_files == 1 {
        "file"
    } else {
        "files"
    };
    let _ = writeln!(
        out,
        ". ({} {root_label}, {} L, ~{} tok)",
        root.total_files, root.total_lines, root.total_tokens
    );
    root.render(&mut out, "", 0, max_depth);
    out
}
