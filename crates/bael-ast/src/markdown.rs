use bael_model::{LineRange, Symbol, SymbolKind, Visibility};

struct RawHeading {
    level: usize,
    title: String,
    qualified_name: String,
    signature: String,
    line: usize,
}

pub(crate) fn extract_symbols(source: &str) -> Vec<Symbol> {
    let lines: Vec<&str> = source.lines().collect();
    if lines.is_empty() {
        return Vec::new();
    }

    let headings = scan_headings(&lines);
    let total_lines = lines.len();
    let mut symbols = Vec::with_capacity(headings.len());

    for (idx, h) in headings.iter().enumerate() {
        let end_line = headings[idx + 1..]
            .iter()
            .find(|next| next.level <= h.level)
            .map(|next| next.line.saturating_sub(1))
            .unwrap_or(total_lines)
            .max(h.line);

        if let Ok(range) = LineRange::new(h.line, end_line) {
            symbols.push(Symbol {
                name: h.title.clone(),
                qualified_name: h.qualified_name.clone(),
                kind: SymbolKind::Heading,
                signature: h.signature.clone(),
                range,
                visibility: Visibility::Public,
            });
        }
    }

    symbols
}

pub(crate) fn skeleton(source: &str) -> String {
    let lines: Vec<&str> = source.lines().collect();
    let headings = scan_headings(&lines);
    if headings.is_empty() {
        return source.to_owned();
    }

    let mut out = String::new();
    for h in headings {
        out.push_str(&h.signature);
        out.push('\n');
    }
    out
}

fn scan_headings(lines: &[&str]) -> Vec<RawHeading> {
    let mut headings = Vec::new();
    let mut stack: Vec<(usize, String)> = Vec::new();
    let mut fence: Option<(char, usize)> = None;

    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if let Some((fence_ch, fence_len)) = fence {
            if is_closing_fence(trimmed, fence_ch, fence_len) {
                fence = None;
            }
            continue;
        }
        if let Some(opened) = detect_opening_fence(trimmed) {
            fence = Some(opened);
            continue;
        }

        if let Some((level, title)) = parse_atx_heading(trimmed) {
            while stack.last().is_some_and(|(lvl, _)| *lvl >= level) {
                stack.pop();
            }
            let qualified_name = if stack.is_empty() {
                title.clone()
            } else {
                let mut parts: Vec<&str> = stack.iter().map(|(_, t)| t.as_str()).collect();
                parts.push(title.as_str());
                parts.join(" > ")
            };
            stack.push((level, title.clone()));
            headings.push(RawHeading {
                level,
                title,
                qualified_name,
                signature: trimmed.trim_end().to_owned(),
                line: idx + 1,
            });
        }
    }

    headings
}

fn detect_opening_fence(trimmed: &str) -> Option<(char, usize)> {
    let first = trimmed.chars().next()?;
    if first != '`' && first != '~' {
        return None;
    }
    let count = trimmed.chars().take_while(|&c| c == first).count();
    if count >= 3 {
        Some((first, count))
    } else {
        None
    }
}

fn is_closing_fence(trimmed: &str, ch: char, min_len: usize) -> bool {
    let count = trimmed.chars().take_while(|&c| c == ch).count();
    count >= min_len && trimmed[count..].trim().is_empty()
}

fn parse_atx_heading(trimmed: &str) -> Option<(usize, String)> {
    let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = trimmed.get(hashes..)?;
    if !rest.starts_with(' ') && !rest.starts_with('\t') {
        return None;
    }
    let title = rest.trim().trim_end_matches('#').trim();
    if title.is_empty() {
        return None;
    }
    Some((hashes, title.to_owned()))
}
