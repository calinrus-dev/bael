use bael_model::CiFailureBlock;

const CONTEXT_BEFORE: usize = 2;
const CONTEXT_AFTER: usize = 4;

struct CleanLine {
    job: String,
    step: String,
    text: String,
}

/// Surgically extract compiler, test, and lint failure blocks from raw CI logs.
///
/// Strips ANSI escapes and GitHub Actions timestamps, detects high-signal failure
/// anchors across Rust, Mojo, C/C++/MSVC, TypeScript, Python/pytest, and generic
/// test runners, merges overlapping `-2/+4` line context windows, and caps output
/// strictly at `max_lines`.
pub fn extract_failure_blocks(raw_log: &str, max_lines: usize) -> Vec<CiFailureBlock> {
    if max_lines == 0 || raw_log.is_empty() {
        return Vec::new();
    }

    // Group sequential lines by `(job, step)` so context windows stay scoped to one step.
    let mut segments: Vec<(String, String, Vec<String>)> = Vec::new();
    for raw_line in raw_log.lines() {
        let cleaned = clean_log_line(raw_line);
        if let Some(last) = segments.last_mut()
            && last.0 == cleaned.job
            && last.1 == cleaned.step
        {
            last.2.push(cleaned.text);
        } else {
            segments.push((cleaned.job, cleaned.step, vec![cleaned.text]));
        }
    }

    let mut raw_blocks: Vec<CiFailureBlock> = Vec::new();
    for (job, step, lines) in segments {
        let anchors: Vec<usize> = lines
            .iter()
            .enumerate()
            .filter_map(|(idx, line)| is_failure_anchor(line).then_some(idx))
            .collect();

        if anchors.is_empty() {
            continue;
        }

        // Build `-2/+4` windows around each anchor and merge overlapping/adjacent ranges.
        let mut windows: Vec<(usize, usize, usize)> = Vec::new();
        for anchor in anchors {
            let start = anchor.saturating_sub(CONTEXT_BEFORE);
            let end = (anchor + CONTEXT_AFTER).min(lines.len().saturating_sub(1));
            if let Some(last) = windows.last_mut()
                && start <= last.1 + 1
            {
                last.1 = last.1.max(end);
            } else {
                windows.push((start, end, anchor));
            }
        }

        for (start, end, primary_anchor) in windows {
            let block_lines: Vec<String> = lines[start..=end].to_vec();
            let headline = lines[primary_anchor].trim().to_owned();
            let line_count = block_lines.len();
            raw_blocks.push(CiFailureBlock {
                job: job.clone(),
                step: step.clone(),
                headline,
                lines: block_lines,
                line_count,
            });
        }
    }

    // Cap total extracted lines strictly at `max_lines`.
    let mut capped = Vec::new();
    let mut remaining = max_lines;
    for mut block in raw_blocks {
        if remaining == 0 {
            break;
        }
        if block.lines.len() > remaining {
            block.lines.truncate(remaining);
            block.line_count = block.lines.len();
        }
        remaining = remaining.saturating_sub(block.line_count);
        if !block.lines.is_empty() {
            capped.push(block);
        }
    }

    capped
}

fn clean_log_line(raw: &str) -> CleanLine {
    let trimmed_cr = raw.trim_end_matches('\r').trim_start_matches('\u{feff}');
    let (job, step, rest) = split_gha_prefix(trimmed_cr);
    let no_ansi = strip_ansi(rest);
    let no_ts = strip_gha_timestamp(&no_ansi);

    CleanLine {
        job: job.to_owned(),
        step: step.to_owned(),
        text: no_ts.to_owned(),
    }
}

fn split_gha_prefix(line: &str) -> (&str, &str, &str) {
    let mut parts = line.splitn(3, '\t');
    if let (Some(job), Some(step), Some(rest)) = (parts.next(), parts.next(), parts.next()) {
        let j = job.trim();
        let s = step.trim();
        if !j.is_empty() && !s.is_empty() {
            return (j, s, rest);
        }
    }
    ("default", "log", line)
}

/// Remove ANSI CSI and OSC escape sequences cleanly in a single pass.
fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == 0x1b {
            if i + 1 < bytes.len() {
                match bytes[i + 1] {
                    // CSI: ESC [ params intermediate final
                    b'[' => {
                        i += 2;
                        while i < bytes.len() && !(0x40..=0x7e).contains(&bytes[i]) {
                            i += 1;
                        }
                        if i < bytes.len() {
                            i += 1;
                        }
                        continue;
                    }
                    // OSC: ESC ] ... (BEL or ESC \)
                    b']' => {
                        i += 2;
                        while i < bytes.len() {
                            if bytes[i] == 0x07 {
                                i += 1;
                                break;
                            }
                            if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'\\' {
                                i += 2;
                                break;
                            }
                            i += 1;
                        }
                        continue;
                    }
                    _ => {
                        i += 2;
                        continue;
                    }
                }
            } else {
                i += 1;
                continue;
            }
        }

        // Preserve valid UTF-8 character starting at `i`.
        if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }

    out
}

/// Strip leading GitHub Actions UTC timestamp (`2026-12-21T10:15:30.1234567Z `).
fn strip_gha_timestamp(line: &str) -> &str {
    let b = line.as_bytes();
    // Minimum format: `YYYY-MM-DDTHH:MM:SSZ` (20 bytes)
    if b.len() >= 20
        && b[4] == b'-'
        && b[7] == b'-'
        && b[10] == b'T'
        && b[13] == b':'
        && b[16] == b':'
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[8..10].iter().all(u8::is_ascii_digit)
        && b[11..13].iter().all(u8::is_ascii_digit)
        && b[14..16].iter().all(u8::is_ascii_digit)
        && b[17..19].iter().all(u8::is_ascii_digit)
    {
        let mut idx = 19;
        if idx < b.len() && b[idx] == b'.' {
            idx += 1;
            while idx < b.len() && b[idx].is_ascii_digit() {
                idx += 1;
            }
        }
        if idx < b.len() && b[idx] == b'Z' {
            idx += 1;
            if idx < b.len() && b[idx] == b' ' {
                idx += 1;
            }
            return &line[idx..];
        }
    }
    line
}

fn is_failure_anchor(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return false;
    }

    // Ignore benign summary counters such as `0 failed`, `0 errors`, `test result: ok`.
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("test result: ok")
        || lower.contains("0 failed")
        || lower.contains("0 errors")
        || lower.contains("errors: 0")
        || lower.contains("failed: 0")
    {
        return false;
    }

    if trimmed.contains("##[error]")
        || trimmed.contains("error[E")
        || trimmed.contains("AssertionError")
        || trimmed.contains("panicked at")
        || trimmed.contains("Traceback (most recent call last):")
        || trimmed.contains("--- FAIL:")
        || trimmed.contains("fatal error")
        || trimmed.contains("error LNK")
    {
        return true;
    }

    // Rust / Mojo / Clang / GCC / general compiler `error:` anchor.
    if trimmed.starts_with("error:") || trimmed.contains(": error:") || trimmed.contains(" error: ")
    {
        return true;
    }

    // MSVC `error C2065:` and TypeScript `error TS2322:`.
    if has_error_code_prefix(trimmed, "error C") || has_error_code_prefix(trimmed, "error TS") {
        return true;
    }

    // Test runner failures (`FAILED ...`, `... FAILED`, `FAIL ...`, `panic:`).
    if trimmed.starts_with("FAILED ")
        || trimmed.ends_with("... FAILED")
        || trimmed.starts_with("FAIL ")
        || trimmed.starts_with("FAIL\t")
        || trimmed == "FAIL"
        || trimmed == "FAILED"
        || lower.starts_with("panic:")
        || lower.contains(" panic:")
    {
        return true;
    }

    false
}

fn has_error_code_prefix(line: &str, prefix: &str) -> bool {
    let mut search = line;
    while let Some(pos) = search.find(prefix) {
        let after = &search[pos + prefix.len()..];
        if after.as_bytes().first().is_some_and(u8::is_ascii_digit) {
            return true;
        }
        search = &search[pos + prefix.len()..];
    }
    false
}
