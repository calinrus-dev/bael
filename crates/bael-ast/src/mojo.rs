use bael_model::{ImportKind, LineRange, RawImport, Symbol, SymbolKind, Visibility};

use crate::ts_common::collapse_whitespace;

/// Parsed top-level or nested declaration inside a Mojo 1.3 file.
#[derive(Debug, Clone)]
struct MojoItem {
    name: String,
    qualified_name: String,
    kind: SymbolKind,
    signature: String,
    start_line: usize,
    header_end_line: usize,
    end_line: usize,
    indent: usize,
    visibility: Visibility,
    is_callable: bool,
}

pub(crate) fn extract_symbols(source: &str) -> Vec<Symbol> {
    let lines: Vec<&str> = source.lines().collect();
    let items = scan_mojo_items(&lines);
    items
        .into_iter()
        .filter_map(|item| {
            let range = LineRange::new(item.start_line, item.end_line).ok()?;
            Some(Symbol {
                name: item.name,
                qualified_name: item.qualified_name,
                kind: item.kind,
                signature: item.signature,
                range,
                visibility: item.visibility,
            })
        })
        .collect()
}

pub(crate) fn extract_imports(source: &str) -> Vec<RawImport> {
    let lines: Vec<&str> = source.lines().collect();
    let mut imports = Vec::new();
    let mut in_triple: Option<&str> = None;

    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if let Some(delim) = in_triple {
            if contains_unescaped_delim(trimmed, delim) {
                in_triple = None;
            }
            continue;
        }
        if let Some(delim) = starts_multiline_string(trimmed) {
            in_triple = Some(delim);
            continue;
        }

        let code = strip_line_comment(trimmed).trim();
        if let Some(rest) = code.strip_prefix("from ") {
            if let Some((module_part, _)) = rest.split_once(" import ") {
                let spec = module_part.trim();
                if !spec.is_empty() {
                    imports.push(RawImport {
                        specifier: spec.to_owned(),
                        line: idx + 1,
                        kind: if spec.starts_with('.') {
                            ImportKind::RelativeModule
                        } else {
                            ImportKind::Module
                        },
                    });
                }
            }
        } else if let Some(rest) = code.strip_prefix("import ") {
            for part in rest.split(',') {
                let module = part
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .trim_matches(['(', ')']);
                if !module.is_empty() {
                    imports.push(RawImport {
                        specifier: module.to_owned(),
                        line: idx + 1,
                        kind: ImportKind::Module,
                    });
                }
            }
        }
    }

    imports
}

pub(crate) fn skeleton(source: &str) -> String {
    let lines: Vec<&str> = source.lines().collect();
    let items = scan_mojo_items(&lines);

    // Map 1-based callable header_end_line -> (end_line, body_indent_spaces)
    let mut elisions: Vec<(usize, usize, usize)> = items
        .iter()
        .filter(|it| it.is_callable && it.end_line > it.header_end_line)
        .map(|it| (it.header_end_line, it.end_line, it.indent + 4))
        .collect();
    elisions.sort_by_key(|e| e.0);

    let mut out = String::with_capacity(source.len() / 2);
    let mut idx = 0usize;
    let mut elision_cursor = 0usize;

    while idx < lines.len() {
        let line_no = idx + 1;
        out.push_str(lines[idx]);
        out.push('\n');

        while elision_cursor < elisions.len() && elisions[elision_cursor].0 < line_no {
            elision_cursor += 1;
        }

        if elision_cursor < elisions.len() && elisions[elision_cursor].0 == line_no {
            let (_, end_line, default_indent) = elisions[elision_cursor];
            let body_start = idx + 1;
            let body_end = end_line.min(lines.len());
            let indent = detect_body_indent(&lines[body_start..body_end]).unwrap_or(default_indent);

            // Preserve leading docstring inside callable body if present.
            if let Some((doc_start, doc_end)) = find_leading_docstring(&lines, body_start, body_end)
            {
                for doc_line in &lines[doc_start..=doc_end] {
                    out.push_str(doc_line);
                    out.push('\n');
                }
            }

            for _ in 0..indent {
                out.push(' ');
            }
            out.push_str("...\n");
            idx = body_end;
            elision_cursor += 1;
            continue;
        }

        idx += 1;
    }

    out
}

fn scan_mojo_items(lines: &[&str]) -> Vec<MojoItem> {
    let mut items = Vec::new();
    let mut containers: Vec<(usize, String)> = Vec::new();
    let mut pending_decorator_start: Option<(usize, usize)> = None;
    let mut in_triple: Option<&str> = None;
    let mut idx = 0usize;

    while idx < lines.len() {
        let raw = lines[idx];
        let trimmed = raw.trim();

        if let Some(delim) = in_triple {
            if contains_unescaped_delim(trimmed, delim) {
                in_triple = None;
            }
            idx += 1;
            continue;
        }

        if trimmed.is_empty() || trimmed.starts_with('#') {
            idx += 1;
            continue;
        }

        if let Some(delim) = starts_multiline_string(trimmed) {
            in_triple = Some(delim);
            idx += 1;
            continue;
        }

        let indent = leading_indent(raw);

        while containers
            .last()
            .is_some_and(|(c_indent, _)| indent <= *c_indent)
        {
            containers.pop();
        }

        if trimmed.starts_with('@') {
            if pending_decorator_start.is_none_or(|(d_indent, _)| d_indent != indent) {
                pending_decorator_start = Some((indent, idx + 1));
            }
            idx += 1;
            continue;
        }

        let Some((keyword, rest)) = parse_mojo_keyword(trimmed) else {
            pending_decorator_start = None;
            idx += 1;
            continue;
        };

        let decorator_start = pending_decorator_start
            .take()
            .filter(|(d_indent, _)| *d_indent == indent)
            .map(|(_, line)| line);
        let start_line = decorator_start.unwrap_or(idx + 1);

        let name = extract_ident(rest);
        if name.is_empty() {
            idx += 1;
            continue;
        }

        let is_alias_or_comptime = matches!(keyword, "alias" | "comptime");
        let (header_end_idx, sig) = if is_alias_or_comptime {
            let end_idx = scan_balanced_end(lines, idx);
            let joined = lines[idx..=end_idx].join(" ");
            (end_idx, collapse_whitespace(strip_line_comment(&joined)))
        } else {
            let end_idx = scan_header_colon_end(lines, idx);
            let joined = lines[idx..=end_idx]
                .iter()
                .map(|l| strip_line_comment(l).trim())
                .collect::<Vec<_>>()
                .join(" ");
            let sig = collapse_whitespace(joined.trim_end_matches(':').trim());
            (end_idx, sig)
        };

        let end_line = if is_alias_or_comptime {
            header_end_idx + 1
        } else {
            find_indented_block_end(lines, header_end_idx, indent)
        };

        let parent = containers.last().map(|(_, n)| n.as_str());
        let qualified_name = match parent {
            Some(p) => format!("{p}.{name}"),
            None => name.clone(),
        };

        let (kind, is_container, is_callable) = match keyword {
            "struct" => (SymbolKind::Struct, true, false),
            "trait" => (SymbolKind::Trait, true, false),
            "enum" => (SymbolKind::Enum, true, false),
            "union" => (SymbolKind::Union, true, false),
            "alias" => (SymbolKind::TypeAlias, false, false),
            "comptime" => (SymbolKind::Constant, false, false),
            "fn" | "def" => (
                if parent.is_some() {
                    SymbolKind::Method
                } else {
                    SymbolKind::Function
                },
                false,
                true,
            ),
            _ => {
                idx += 1;
                continue;
            }
        };

        let visibility =
            if name.starts_with('_') && !(name.starts_with("__") && name.ends_with("__")) {
                Visibility::Private
            } else {
                Visibility::Public
            };

        items.push(MojoItem {
            name,
            qualified_name: qualified_name.clone(),
            kind,
            signature: sig,
            start_line,
            header_end_line: header_end_idx + 1,
            end_line,
            indent,
            visibility,
            is_callable,
        });

        if is_container {
            containers.push((indent, qualified_name));
            idx = header_end_idx + 1;
        } else {
            idx = end_line;
        }
    }

    items
}

fn parse_mojo_keyword(trimmed: &str) -> Option<(&'static str, &str)> {
    const KEYWORDS: &[&str] = &[
        "fn", "def", "struct", "trait", "enum", "union", "alias", "comptime",
    ];
    for &kw in KEYWORDS {
        if let Some(rest) = trimmed.strip_prefix(kw)
            && rest.starts_with(|c: char| c.is_whitespace())
        {
            return Some((kw, rest.trim_start()));
        }
    }
    None
}

fn extract_ident(input: &str) -> String {
    input
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect()
}

fn leading_indent(line: &str) -> usize {
    let mut width = 0usize;
    for ch in line.chars() {
        match ch {
            ' ' => width += 1,
            '\t' => width += 4,
            _ => break,
        }
    }
    width
}

fn scan_header_colon_end(lines: &[&str], start: usize) -> usize {
    let mut depth = 0i32;
    let mut i = start;
    while i < lines.len() {
        let code = strip_line_comment(lines[i]);
        let mut in_str: Option<char> = None;
        let mut prev_escape = false;
        for ch in code.chars() {
            if let Some(q) = in_str {
                if !prev_escape && ch == q {
                    in_str = None;
                }
                prev_escape = ch == '\\' && !prev_escape;
                continue;
            }
            match ch {
                '"' | '\'' => in_str = Some(ch),
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                _ => {}
            }
        }
        if depth <= 0 && code.trim_end().ends_with(':') {
            return i;
        }
        if depth <= 0 && code.contains(':') && i == start {
            // Single-line form like `fn foo(): pass`
            return i;
        }
        i += 1;
    }
    start
}

fn scan_balanced_end(lines: &[&str], start: usize) -> usize {
    let mut depth = 0i32;
    let mut i = start;
    while i < lines.len() {
        let code = strip_line_comment(lines[i]);
        for ch in code.chars() {
            match ch {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                _ => {}
            }
        }
        if depth <= 0 {
            return i;
        }
        i += 1;
    }
    start
}

fn find_indented_block_end(lines: &[&str], header_end_idx: usize, header_indent: usize) -> usize {
    let mut last_body_line = header_end_idx + 1;
    let mut in_triple: Option<&str> = None;
    let mut i = header_end_idx + 1;

    while i < lines.len() {
        let raw = lines[i];
        let trimmed = raw.trim();

        if let Some(delim) = in_triple {
            last_body_line = i + 1;
            if contains_unescaped_delim(trimmed, delim) {
                in_triple = None;
            }
            i += 1;
            continue;
        }

        if trimmed.is_empty() {
            i += 1;
            continue;
        }

        let indent = leading_indent(raw);
        if indent <= header_indent {
            break;
        }

        last_body_line = i + 1;
        if let Some(delim) = starts_multiline_string(trimmed) {
            in_triple = Some(delim);
        }
        i += 1;
    }

    last_body_line
}

fn detect_body_indent(body_lines: &[&str]) -> Option<usize> {
    body_lines
        .iter()
        .find(|line| !line.trim().is_empty())
        .map(|line| leading_indent(line))
}

fn find_leading_docstring(
    lines: &[&str],
    body_start: usize,
    body_end: usize,
) -> Option<(usize, usize)> {
    let mut idx = body_start;
    while idx < body_end && lines[idx].trim().is_empty() {
        idx += 1;
    }
    if idx >= body_end {
        return None;
    }
    let first = lines[idx].trim();
    for delim in ["\"\"\"", "'''"] {
        if let Some(after) = first.strip_prefix(delim) {
            if after.contains(delim) {
                return Some((idx, idx));
            }
            let mut end = idx + 1;
            while end < body_end {
                if lines[end].contains(delim) {
                    return Some((idx, end));
                }
                end += 1;
            }
            return Some((idx, body_end.saturating_sub(1)));
        }
    }
    None
}

fn starts_multiline_string(trimmed: &str) -> Option<&'static str> {
    for delim in ["\"\"\"", "'''"] {
        if let Some(pos) = trimmed.find(delim) {
            let after = &trimmed[pos + 3..];
            if !after.contains(delim) {
                return Some(delim);
            }
        }
    }
    None
}

fn contains_unescaped_delim(trimmed: &str, delim: &str) -> bool {
    trimmed.contains(delim)
}

fn strip_line_comment(line: &str) -> &str {
    let mut in_str: Option<char> = None;
    let mut prev_escape = false;
    for (byte_idx, ch) in line.char_indices() {
        if let Some(q) = in_str {
            if !prev_escape && ch == q {
                in_str = None;
            }
            prev_escape = ch == '\\' && !prev_escape;
            continue;
        }
        match ch {
            '"' | '\'' => in_str = Some(ch),
            '#' => return &line[..byte_idx],
            _ => {}
        }
    }
    line
}
