use bael_model::Language;

const MARKERS: &[&str] = &["TODO", "FIXME", "HACK", "XXX"];

/// A marker comment match (`TODO`, `FIXME`, `HACK`, `XXX`) with 1-based line number.
#[derive(Debug, Clone)]
pub(crate) struct MarkerHit {
    pub(crate) line: usize,
    pub(crate) tag: &'static str,
    pub(crate) snippet: String,
}

/// Scan comment portions of a source file for whole-word `TODO`/`FIXME`/`HACK`/`XXX` markers.
pub(crate) fn scan_markers(source: &str, language: Language) -> Vec<MarkerHit> {
    let mut hits = Vec::new();
    let uses_hash_comments = matches!(
        language,
        Language::Mojo
            | Language::Python
            | Language::Shell
            | Language::CMake
            | Language::Toml
            | Language::Yaml
    );
    let uses_slash_comments = matches!(
        language,
        Language::Rust
            | Language::C
            | Language::Cpp
            | Language::Slang
            | Language::Glsl
            | Language::Hlsl
            | Language::Wgsl
            | Language::TypeScript
            | Language::JavaScript
    );

    if !uses_hash_comments && !uses_slash_comments {
        return hits;
    }

    let mut in_block_comment = false;

    for (idx, line) in source.lines().enumerate() {
        let comment = extract_comment_text(
            line,
            uses_hash_comments,
            uses_slash_comments,
            &mut in_block_comment,
        );
        if comment.is_empty() {
            continue;
        }
        if let Some((tag, rest)) = find_marker_in_comment(&comment) {
            let trimmed = rest
                .trim_start_matches(|c: char| c.is_whitespace() || c == ':' || c == '-')
                .trim_end_matches("*/")
                .trim();
            let snippet = truncate_snippet(trimmed, 100);
            hits.push(MarkerHit {
                line: idx + 1,
                tag,
                snippet,
            });
        }
    }

    hits
}

fn extract_comment_text(
    line: &str,
    hash_comments: bool,
    slash_comments: bool,
    in_block: &mut bool,
) -> String {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    let mut in_string: Option<u8> = None;
    let mut out = String::new();

    if *in_block {
        if let Some(pos) = line.find("*/") {
            out.push_str(&line[..pos]);
            *in_block = false;
            i = pos + 2;
        } else {
            return line.to_owned();
        }
    }

    while i < bytes.len() {
        if let Some(q) = in_string {
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if bytes[i] == q {
                in_string = None;
            }
            i += 1;
            continue;
        }

        if bytes[i] == b'"' || bytes[i] == b'\'' {
            in_string = Some(bytes[i]);
            i += 1;
            continue;
        }

        if hash_comments && bytes[i] == b'#' {
            out.push_str(&line[i + 1..]);
            break;
        }

        if slash_comments && i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            out.push_str(&line[i + 2..]);
            break;
        }

        if slash_comments && i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            if let Some(rel_end) = line[i + 2..].find("*/") {
                out.push_str(&line[i + 2..i + 2 + rel_end]);
                i = i + 2 + rel_end + 2;
                continue;
            } else {
                out.push_str(&line[i + 2..]);
                *in_block = true;
                break;
            }
        }

        i += 1;
    }

    out
}

fn find_marker_in_comment(comment: &str) -> Option<(&'static str, &str)> {
    let bytes = comment.as_bytes();
    for &marker in MARKERS {
        let mut search_from = 0usize;
        while let Some(rel) = comment[search_from..].find(marker) {
            let start = search_from + rel;
            let end = start + marker.len();
            let left_ok = start == 0 || !is_word_byte(bytes[start - 1]);
            let right_ok = end == bytes.len() || !is_word_byte(bytes[end]);
            if left_ok && right_ok {
                return Some((marker, &comment[end..]));
            }
            search_from = end;
        }
    }
    None
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn truncate_snippet(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{collected}...")
    } else {
        collected
    }
}
