use bael_model::LineRange;
use tree_sitter::{Language as TsLanguage, Node, Parser, Tree};

/// Parse `source` with the given tree-sitter grammar.
pub(crate) fn parse_tree(language: TsLanguage, source: &str) -> Option<Tree> {
    let mut parser = Parser::new();
    parser.set_language(&language).ok()?;
    parser.parse(source, None)
}

/// Convert a tree-sitter node's 0-based rows into a validated 1-based [`LineRange`].
pub(crate) fn node_line_range(node: Node<'_>) -> Option<LineRange> {
    let start = node.start_position().row + 1;
    let end = (node.end_position().row + 1).max(start);
    LineRange::new(start, end).ok()
}

/// Borrow the UTF-8 source slice covered by `node`.
pub(crate) fn node_text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    source.get(node.byte_range()).unwrap_or("")
}

/// Extract a compact single-line signature from `node` up to `body_node` (if present).
pub(crate) fn compact_signature(
    node: Node<'_>,
    body_node: Option<Node<'_>>,
    source: &str,
) -> String {
    let start = node.start_byte();
    let end = body_node
        .map(|body| body.start_byte())
        .unwrap_or_else(|| node.end_byte());
    let raw = source.get(start..end.max(start)).unwrap_or("");
    collapse_whitespace(raw.trim().trim_end_matches(['{', ':', ';']).trim())
}

/// Collapse internal newlines and redundant whitespace into single spaces.
pub(crate) fn collapse_whitespace(input: &str) -> String {
    let mut out = String::with_capacity(input.len().min(160));
    let mut prev_space = false;
    for ch in input.chars() {
        if ch.is_whitespace() {
            if !prev_space && !out.is_empty() {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

/// A non-overlapping byte span replacement used to construct skeletons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ByteReplacement {
    pub start: usize,
    pub end: usize,
    pub replacement: String,
}

/// Apply sorted, non-overlapping byte replacements to `source`.
pub(crate) fn apply_replacements(source: &str, mut replacements: Vec<ByteReplacement>) -> String {
    if replacements.is_empty() {
        return source.to_owned();
    }

    // Sort by start ascending, then longest span first so outer spans swallow inner spans.
    replacements.sort_by(|a, b| a.start.cmp(&b.start).then_with(|| b.end.cmp(&a.end)));

    let mut filtered: Vec<ByteReplacement> = Vec::with_capacity(replacements.len());
    let mut last_end = 0usize;
    for rep in replacements {
        if rep.start < last_end || rep.start > rep.end || rep.end > source.len() {
            continue;
        }
        last_end = rep.end;
        filtered.push(rep);
    }

    let mut out = String::with_capacity(source.len() / 2);
    let mut cursor = 0usize;
    for rep in filtered {
        if let Some(prefix) = source.get(cursor..rep.start) {
            out.push_str(prefix);
        }
        out.push_str(&rep.replacement);
        cursor = rep.end;
    }
    if let Some(tail) = source.get(cursor..) {
        out.push_str(tail);
    }
    out
}
