use bael_model::Language;

const BINARY_PROBE_LEN: usize = 8192;

/// Detect whether a byte buffer is likely binary content.
pub fn is_likely_binary(bytes: &[u8]) -> bool {
    let sample = &bytes[..bytes.len().min(BINARY_PROBE_LEN)];
    if sample.is_empty() {
        return false;
    }
    if sample.contains(&0) {
        return true;
    }
    std::str::from_utf8(sample).is_err()
}

/// Exact logical line count (handles both LF and CRLF uniformly).
pub fn count_lines(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }
    text.lines().count()
}

/// Deterministic, monotonic BPE-calibrated token estimator.
///
/// Splits input into identifier/word sub-chunks, numeric runs, operator/punctuation
/// runs, and line breaks so counts track cl100k/o200k tokenization closely across
/// source code, shaders, and Markdown while remaining fast and deterministic
/// across Linux and Windows.
pub fn estimate_tokens(text: &str, language: Language) -> usize {
    if text.is_empty() {
        return 0;
    }

    let mut tokens: usize = 0;
    let mut chars = text.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '\r' => {
                // Normalize CRLF to LF so Windows and Linux yield identical counts.
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                tokens += 1;
            }
            '\n' => {
                tokens += 1;
            }
            c if c.is_whitespace() => {
                let mut spaces = 1usize;
                while let Some(&next) = chars.peek() {
                    if next.is_whitespace() && next != '\n' && next != '\r' {
                        chars.next();
                        spaces += 1;
                    } else {
                        break;
                    }
                }
                // Indentation blocks typically merge ~4 spaces per BPE token.
                if spaces >= 2 {
                    tokens += spaces.div_ceil(4);
                }
            }
            c if c.is_ascii_digit() => {
                let mut digits = 1usize;
                while let Some(&next) = chars.peek() {
                    if next.is_ascii_alphanumeric() || next == '_' {
                        chars.next();
                        digits += 1;
                    } else {
                        break;
                    }
                }
                tokens += digits.div_ceil(3);
            }
            c if c.is_alphabetic() || c == '_' => {
                let mut run_len = 1usize;
                let mut prev_lower = c.is_lowercase();
                while let Some(&next) = chars.peek() {
                    if next.is_alphanumeric() {
                        chars.next();
                        // Treat camelCase boundary as a sub-token boundary.
                        if prev_lower && next.is_uppercase() {
                            tokens += run_len.div_ceil(4);
                            run_len = 1;
                        } else {
                            run_len += 1;
                        }
                        prev_lower = next.is_lowercase();
                    } else if next == '_' {
                        chars.next();
                        tokens += run_len.div_ceil(4);
                        run_len = 1;
                        prev_lower = false;
                    } else {
                        break;
                    }
                }
                tokens += run_len.div_ceil(4);
            }
            _ => {
                // Punctuation / operator cluster.
                let mut punct = 1usize;
                while let Some(&next) = chars.peek() {
                    if !next.is_whitespace() && !next.is_alphanumeric() && next != '_' {
                        chars.next();
                        punct += 1;
                    } else {
                        break;
                    }
                }
                let divisor = match language {
                    Language::Json | Language::Yaml => 1,
                    _ => 2,
                };
                tokens += punct.div_ceil(divisor);
            }
        }
    }

    tokens.max(1)
}
