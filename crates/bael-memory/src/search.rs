use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use bael_model::{MemoryEntry, MemoryKind, MemoryQueryHit, RepoPath, Result};

use crate::storage::list_entries;

const WEIGHT_TITLE: f64 = 3.0;
const WEIGHT_TAGS: f64 = 2.5;
const WEIGHT_PATHS: f64 = 2.0;
const WEIGHT_BODY: f64 = 1.0;
const PATH_BOOST_BONUS: f64 = 5.0;
const BM25_K1: f64 = 1.2;
const BM25_B: f64 = 0.75;

struct TokenizedEntry {
    entry: MemoryEntry,
    title_tokens: Vec<String>,
    tag_tokens: Vec<String>,
    path_tokens: Vec<String>,
    body_tokens: Vec<String>,
}

/// Ranked BM25 / weighted TF search across shared repository memory entries.
///
/// Field weights: title `3.0×`, tags `2.5×`, paths `2.0×`, body `1.0×`, plus a
/// prefix overlap boost when caller `paths` overlap `entry.paths`.
/// Ties break deterministically by `updated` desc then `id` asc.
pub fn query_memory(
    root: &Path,
    query: &str,
    kind: Option<MemoryKind>,
    paths: &[RepoPath],
    limit: usize,
) -> Result<Vec<MemoryQueryHit>> {
    if limit == 0 {
        return Ok(Vec::new());
    }

    let entries = list_entries(root, kind, None)?;
    if entries.is_empty() {
        return Ok(Vec::new());
    }

    let query_terms = tokenize_unique(query);
    if query_terms.is_empty() && paths.is_empty() {
        return Ok(entries
            .into_iter()
            .take(limit)
            .map(|entry| MemoryQueryHit {
                entry,
                score: 1.0,
                matched_terms: Vec::new(),
                path_boosted: false,
            })
            .collect());
    }

    let tokenized: Vec<TokenizedEntry> = entries
        .into_iter()
        .map(|entry| {
            let title_tokens = tokenize(&entry.title);
            let tag_tokens = entry
                .tags
                .iter()
                .flat_map(|t| tokenize(t))
                .collect::<Vec<_>>();
            let path_tokens = entry
                .paths
                .iter()
                .flat_map(|p| tokenize(p.as_str()))
                .collect::<Vec<_>>();
            let body_tokens = tokenize(&entry.body);
            TokenizedEntry {
                entry,
                title_tokens,
                tag_tokens,
                path_tokens,
                body_tokens,
            }
        })
        .collect();

    let n_docs = tokenized.len() as f64;
    let avg_title = avg_len(&tokenized, |t| t.title_tokens.len());
    let avg_tags = avg_len(&tokenized, |t| t.tag_tokens.len());
    let avg_paths = avg_len(&tokenized, |t| t.path_tokens.len());
    let avg_body = avg_len(&tokenized, |t| t.body_tokens.len());

    // Document frequency per query term across all fields.
    let mut doc_freq: BTreeMap<&str, usize> = BTreeMap::new();
    for term in &query_terms {
        let df = tokenized
            .iter()
            .filter(|doc| {
                field_term_freq(&doc.title_tokens, term) > 0.0
                    || field_term_freq(&doc.tag_tokens, term) > 0.0
                    || field_term_freq(&doc.path_tokens, term) > 0.0
                    || field_term_freq(&doc.body_tokens, term) > 0.0
            })
            .count();
        doc_freq.insert(term.as_str(), df);
    }

    let mut hits = Vec::new();
    for doc in tokenized {
        let mut score = 0.0f64;
        let mut matched_terms = Vec::new();

        for term in &query_terms {
            let df = *doc_freq.get(term.as_str()).unwrap_or(&0) as f64;
            let idf = ((n_docs - df + 0.5) / (df + 0.5) + 1.0).ln();

            let tf_title = field_term_freq(&doc.title_tokens, term);
            let tf_tags = field_term_freq(&doc.tag_tokens, term);
            let tf_paths = field_term_freq(&doc.path_tokens, term);
            let tf_body = field_term_freq(&doc.body_tokens, term);

            let term_score = WEIGHT_TITLE * bm25_tf(tf_title, doc.title_tokens.len(), avg_title)
                + WEIGHT_TAGS * bm25_tf(tf_tags, doc.tag_tokens.len(), avg_tags)
                + WEIGHT_PATHS * bm25_tf(tf_paths, doc.path_tokens.len(), avg_paths)
                + WEIGHT_BODY * bm25_tf(tf_body, doc.body_tokens.len(), avg_body);

            if term_score > 0.0 {
                score += idf * term_score;
                matched_terms.push(term.clone());
            }
        }

        let path_boosted = !paths.is_empty() && has_path_overlap(paths, &doc.entry.paths);
        if path_boosted {
            score += PATH_BOOST_BONUS;
        }

        if score > 0.0 {
            // Round to 6 decimal places for deterministic cross-platform JSON output.
            let rounded = (score * 1_000_000.0).round() / 1_000_000.0;
            hits.push(MemoryQueryHit {
                entry: doc.entry,
                score: rounded,
                matched_terms,
                path_boosted,
            });
        }
    }

    hits.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| b.entry.updated.cmp(&a.entry.updated))
            .then_with(|| a.entry.id.cmp(&b.entry.id))
    });
    hits.truncate(limit);

    Ok(hits)
}

fn has_path_overlap(query_paths: &[RepoPath], entry_paths: &[RepoPath]) -> bool {
    for q in query_paths {
        for e in entry_paths {
            if q.matches_prefix(e) || e.matches_prefix(q) {
                return true;
            }
        }
    }
    false
}

fn avg_len<F>(docs: &[TokenizedEntry], f: F) -> f64
where
    F: Fn(&TokenizedEntry) -> usize,
{
    let total: usize = docs.iter().map(f).sum();
    (total as f64 / docs.len().max(1) as f64).max(1.0)
}

fn bm25_tf(tf: f64, doc_len: usize, avg_doc_len: f64) -> f64 {
    if tf <= 0.0 {
        return 0.0;
    }
    let dl = doc_len.max(1) as f64;
    let denom = tf + BM25_K1 * (1.0 - BM25_B + BM25_B * (dl / avg_doc_len));
    (tf * (BM25_K1 + 1.0)) / denom
}

/// Exact token matches count as `1.0`; prefix matches (e.g. `render` -> `renderer`) count as `0.5`.
fn field_term_freq(tokens: &[String], term: &str) -> f64 {
    let mut tf = 0.0;
    for tok in tokens {
        if tok == term {
            tf += 1.0;
        } else if term.len() >= 3 && tok.starts_with(term) {
            tf += 0.5;
        }
    }
    tf
}

fn tokenize(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                current.push(lower);
            }
        } else if !current.is_empty() {
            tokens.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

fn tokenize_unique(text: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for tok in tokenize(text) {
        if seen.insert(tok.clone()) {
            out.push(tok);
        }
    }
    out
}
