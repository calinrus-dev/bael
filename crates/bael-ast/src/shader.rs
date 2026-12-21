use bael_model::{ImportKind, Language, LineRange, RawImport, Symbol, SymbolKind, Visibility};

use crate::ts_common::{ByteReplacement, apply_replacements, collapse_whitespace};

#[derive(Debug, Clone)]
struct ShaderDecl {
    symbol: Symbol,
    body_range: Option<(usize, usize)>,
}

pub(crate) fn extract_symbols(source: &str, language: Language) -> Vec<Symbol> {
    scan_shader(source, language)
        .into_iter()
        .map(|d| d.symbol)
        .collect()
}

pub(crate) fn skeleton(source: &str, language: Language) -> String {
    let replacements: Vec<ByteReplacement> = scan_shader(source, language)
        .into_iter()
        .filter(|d| d.symbol.kind.is_callable())
        .filter_map(|d| {
            let (start, end) = d.body_range?;
            Some(ByteReplacement {
                start,
                end,
                replacement: "{ /* ... */ }".to_owned(),
            })
        })
        .collect();
    apply_replacements(source, replacements)
}

pub(crate) fn extract_imports(source: &str, _language: Language) -> Vec<RawImport> {
    let mut imports = Vec::new();
    let mut in_block_comment = false;

    for (idx, line) in source.lines().enumerate() {
        let cleaned = strip_c_comments(line, &mut in_block_comment);
        let trimmed = cleaned.trim();
        let line_no = idx + 1;

        if let Some(rest) = trimmed.strip_prefix("#include") {
            let arg = rest.trim();
            if let Some(inner) = arg.strip_prefix('"').and_then(|s| s.split('"').next()) {
                if !inner.is_empty() {
                    imports.push(RawImport {
                        specifier: inner.to_owned(),
                        line: line_no,
                        kind: ImportKind::IncludeLocal,
                    });
                }
            } else if let Some(inner) = arg.strip_prefix('<').and_then(|s| s.split('>').next())
                && !inner.is_empty()
            {
                imports.push(RawImport {
                    specifier: inner.to_owned(),
                    line: line_no,
                    kind: ImportKind::IncludeSystem,
                });
            }
            continue;
        }

        let import_rest = trimmed
            .strip_prefix("__exported import ")
            .or_else(|| trimmed.strip_prefix("import "));
        if let Some(rest) = import_rest {
            let spec = rest.trim().trim_end_matches(';').trim();
            if !spec.is_empty() && !spec.contains('{') {
                imports.push(RawImport {
                    specifier: spec.to_owned(),
                    line: line_no,
                    kind: ImportKind::Module,
                });
            }
        }
    }

    imports
}

/// Mask comments and string contents with spaces (preserving `\n` and byte length)
/// so brace matching and header slicing remain exact over original byte offsets.
fn mask_comments_and_strings(source: &str) -> Vec<u8> {
    let bytes = source.as_bytes();
    let mut out = bytes.to_vec();
    let mut i = 0usize;

    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            out[i] = b' ';
            out[i + 1] = b' ';
            i += 2;
            while i < bytes.len() && bytes[i] != b'\n' {
                out[i] = b' ';
                i += 1;
            }
            continue;
        }
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            out[i] = b' ';
            out[i + 1] = b' ';
            i += 2;
            while i < bytes.len() {
                if i + 1 < bytes.len() && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    out[i] = b' ';
                    out[i + 1] = b' ';
                    i += 2;
                    break;
                }
                if bytes[i] != b'\n' {
                    out[i] = b' ';
                }
                i += 1;
            }
            continue;
        }
        if bytes[i] == b'"' {
            out[i] = b' ';
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    if bytes[i] != b'\n' {
                        out[i] = b' ';
                    }
                    if bytes[i + 1] != b'\n' {
                        out[i + 1] = b' ';
                    }
                    i += 2;
                    continue;
                }
                let ch = bytes[i];
                if ch != b'\n' {
                    out[i] = b' ';
                }
                i += 1;
                if ch == b'"' {
                    break;
                }
            }
            continue;
        }
        i += 1;
    }

    out
}

fn scan_shader(source: &str, language: Language) -> Vec<ShaderDecl> {
    let masked = mask_comments_and_strings(source);
    let line_starts = compute_line_starts(source);
    let mut decls = Vec::new();
    let mut i = 0usize;
    let mut stmt_start = 0usize;
    let mut paren_depth = 0i32;
    let mut bracket_depth = 0i32;

    while i < masked.len() {
        let b = masked[i];
        match b {
            b'(' => paren_depth += 1,
            b')' => paren_depth = (paren_depth - 1).max(0),
            b'[' => bracket_depth += 1,
            b']' => bracket_depth = (bracket_depth - 1).max(0),
            b';' if paren_depth == 0 && bracket_depth == 0 => {
                let raw_stmt = source.get(stmt_start..i).unwrap_or("");
                if let Some(decl) = parse_semicolon_decl(raw_stmt, stmt_start, i + 1, &line_starts)
                {
                    decls.push(decl);
                }
                stmt_start = i + 1;
            }
            b'{' if paren_depth == 0 && bracket_depth == 0 => {
                if let Some(close_idx) = find_matching_brace(&masked, i) {
                    let header_raw = source.get(stmt_start..i).unwrap_or("");
                    let header_masked =
                        std::str::from_utf8(masked.get(stmt_start..i).unwrap_or(&[])).unwrap_or("");
                    if let Some(decl) = parse_block_decl(
                        header_raw,
                        header_masked,
                        stmt_start,
                        i,
                        close_idx + 1,
                        &line_starts,
                        language,
                    ) {
                        decls.push(decl);
                    }
                    i = close_idx + 1;
                    // Consume optional trailing `;` after struct/cbuffer blocks.
                    while i < masked.len() && masked[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    if i < masked.len() && masked[i] == b';' {
                        i += 1;
                    }
                    stmt_start = i;
                    continue;
                }
            }
            _ => {}
        }
        i += 1;
    }

    decls
}

fn parse_semicolon_decl(
    raw_stmt: &str,
    stmt_start: usize,
    stmt_end: usize,
    line_starts: &[usize],
) -> Option<ShaderDecl> {
    let trimmed = strip_leading_directives(raw_stmt);
    let offset = raw_stmt.len().saturating_sub(trimmed.len());
    let decl_start = stmt_start + offset;

    if trimmed.starts_with("ParameterBlock<") {
        let name = trimmed
            .rsplit(|c: char| c.is_whitespace() || c == '>')
            .find(|tok| !tok.is_empty())
            .map(|tok| tok.split(':').next().unwrap_or(tok).trim())
            .filter(|n| is_ident(n))?;
        let range = byte_span_to_lines(decl_start, stmt_end, line_starts)?;
        return Some(ShaderDecl {
            symbol: Symbol {
                name: name.to_owned(),
                qualified_name: name.to_owned(),
                kind: SymbolKind::ParameterBlock,
                signature: collapse_whitespace(trimmed),
                range,
                visibility: Visibility::Public,
            },
            body_range: None,
        });
    }

    None
}

fn parse_block_decl(
    header_raw: &str,
    header_masked: &str,
    stmt_start: usize,
    brace_open: usize,
    brace_close_excl: usize,
    line_starts: &[usize],
    language: Language,
) -> Option<ShaderDecl> {
    let trimmed_raw = strip_leading_directives(header_raw);
    let trimmed_masked = strip_leading_directives(header_masked);
    if trimmed_masked.is_empty() {
        return None;
    }
    let leading_trim = header_raw.len().saturating_sub(trimmed_raw.len());
    let decl_start = stmt_start + leading_trim;
    let range = byte_span_to_lines(decl_start, brace_close_excl, line_starts)?;

    // Check aggregate types first: struct / interface / cbuffer / enum / namespace
    for (kw, kind) in [
        ("struct", SymbolKind::Struct),
        ("interface", SymbolKind::Interface),
        ("cbuffer", SymbolKind::CBuffer),
        ("enum", SymbolKind::Enum),
        ("namespace", SymbolKind::Namespace),
    ] {
        if let Some(name) = keyword_followed_by_name(trimmed_masked, kw) {
            return Some(ShaderDecl {
                symbol: Symbol {
                    name: name.clone(),
                    qualified_name: name,
                    kind,
                    signature: collapse_whitespace(trimmed_raw),
                    range,
                    visibility: Visibility::Public,
                },
                body_range: None,
            });
        }
    }

    // WGSL `fn name(...)`
    if language == Language::Wgsl
        && let Some(name) = keyword_followed_by_name(trimmed_masked, "fn")
    {
        let is_entry = trimmed_raw.contains("@vertex")
            || trimmed_raw.contains("@fragment")
            || trimmed_raw.contains("@compute");
        return Some(ShaderDecl {
            symbol: Symbol {
                name: name.clone(),
                qualified_name: name,
                kind: if is_entry {
                    SymbolKind::ShaderEntry
                } else {
                    SymbolKind::Function
                },
                signature: collapse_whitespace(trimmed_raw),
                range,
                visibility: Visibility::Public,
            },
            body_range: Some((brace_open, brace_close_excl)),
        });
    }

    // C-style shader function or entrypoint: `<ret> <name>(...) [: SV_Target]`
    let open_paren = trimmed_masked.find('(')?;
    let before_paren = trimmed_masked[..open_paren].trim_end();
    // Skip attribute brackets like `[shader("fragment")]` or `[numthreads(8,8,1)]`
    let after_attrs = skip_leading_attributes(trimmed_masked);
    let attr_open = after_attrs.find('(')?;
    let fn_prefix = after_attrs[..attr_open].trim_end();
    let candidate = fn_prefix
        .rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .next()
        .unwrap_or("");
    if candidate.is_empty()
        || !is_ident(candidate)
        || matches!(
            candidate,
            "if" | "for" | "while" | "switch" | "layout" | "shader" | "numthreads"
        )
        || before_paren.is_empty()
    {
        return None;
    }

    let is_entry = trimmed_raw.contains("[shader(")
        || trimmed_raw.contains("[numthreads(")
        || candidate == "main";

    Some(ShaderDecl {
        symbol: Symbol {
            name: candidate.to_owned(),
            qualified_name: candidate.to_owned(),
            kind: if is_entry {
                SymbolKind::ShaderEntry
            } else {
                SymbolKind::Function
            },
            signature: collapse_whitespace(trimmed_raw),
            range,
            visibility: Visibility::Public,
        },
        body_range: Some((brace_open, brace_close_excl)),
    })
}

fn skip_leading_attributes(mut input: &str) -> &str {
    loop {
        input = input.trim_start();
        if input.starts_with('[') {
            let mut depth = 0usize;
            let mut end = None;
            for (idx, ch) in input.char_indices() {
                match ch {
                    '[' => depth += 1,
                    ']' => {
                        depth = depth.saturating_sub(1);
                        if depth == 0 {
                            end = Some(idx + 1);
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if let Some(pos) = end {
                input = &input[pos..];
                continue;
            }
        }
        break;
    }
    input
}

fn strip_leading_directives(raw: &str) -> &str {
    let mut offset = 0usize;
    for line in raw.split_inclusive('\n') {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') || t.starts_with("//") {
            offset += line.len();
        } else {
            break;
        }
    }
    raw.get(offset..).unwrap_or("").trim()
}

fn keyword_followed_by_name(text: &str, kw: &str) -> Option<String> {
    let clean = skip_leading_attributes(text);
    let mut tokens = clean.split(|c: char| !c.is_ascii_alphanumeric() && c != '_');
    while let Some(tok) = tokens.next() {
        if tok == kw {
            for next in tokens.by_ref() {
                if !next.is_empty() && is_ident(next) {
                    return Some(next.to_owned());
                }
            }
        }
    }
    None
}

fn is_ident(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn find_matching_brace(masked: &[u8], open_idx: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (idx, &b) in masked.iter().enumerate().skip(open_idx) {
        match b {
            b'{' => depth += 1,
            b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(idx);
                }
            }
            _ => {}
        }
    }
    None
}

fn compute_line_starts(source: &str) -> Vec<usize> {
    let mut starts = vec![0usize];
    for (idx, b) in source.bytes().enumerate() {
        if b == b'\n' {
            starts.push(idx + 1);
        }
    }
    starts
}

fn byte_span_to_lines(start: usize, end_excl: usize, line_starts: &[usize]) -> Option<LineRange> {
    let start_line = line_starts.partition_point(|&s| s <= start).max(1);
    let end_byte = end_excl.saturating_sub(1).max(start);
    let end_line = line_starts
        .partition_point(|&s| s <= end_byte)
        .max(start_line);
    LineRange::new(start_line, end_line).ok()
}

fn strip_c_comments(line: &str, in_block: &mut bool) -> String {
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if *in_block {
            if i + 1 < bytes.len() && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                *in_block = false;
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            break;
        }
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            *in_block = true;
            i += 2;
            continue;
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}
