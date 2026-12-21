use bael_model::{
    AuditRule, ExportMode, LineRange, MemoryId, MemoryKind, PresetName, RepoPath, SymbolId,
    TokenBudget,
};
use proptest::prelude::*;

fn valid_segment() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9_][a-zA-Z0-9._-]{0,14}".prop_filter("not dot traversal", |s| s != "." && s != "..")
}

proptest! {
    #[test]
    fn repo_path_normalizes_windows_and_unix_separators_identically(
        segments in prop::collection::vec(valid_segment(), 1..=6)
    ) {
        let unix = segments.join("/");
        let win = segments.join("\\");
        let mixed_with_dot = format!("./{}", segments.join("//"));

        let p_unix = RepoPath::parse(&unix);
        let p_win = RepoPath::parse(&win);
        let p_mixed = RepoPath::parse(&mixed_with_dot);

        prop_assert!(p_unix.is_ok());
        prop_assert_eq!(p_unix.as_ref().ok(), p_win.as_ref().ok());
        prop_assert_eq!(p_unix.as_ref().ok(), p_mixed.as_ref().ok());

        if let Ok(parsed) = p_unix {
            prop_assert!(!parsed.as_str().contains('\\'));
            prop_assert!(!parsed.as_str().starts_with('/'));
            prop_assert!(!parsed.as_str().ends_with('/'));
            prop_assert_eq!(parsed.depth(), segments.len());
            // Parsing an already normalized RepoPath is idempotent.
            let reparsed = RepoPath::parse(parsed.as_str());
            prop_assert_eq!(reparsed.ok(), Some(parsed));
        }
    }

    #[test]
    fn repo_path_rejects_parent_traversal(
        prefix in prop::collection::vec(valid_segment(), 0..=3),
        suffix in prop::collection::vec(valid_segment(), 0..=3),
        sep in prop_oneof![Just("/"), Just("\\")],
    ) {
        let mut parts = prefix;
        parts.push("..".to_owned());
        parts.extend(suffix);
        let raw = parts.join(sep);
        prop_assert!(RepoPath::parse(&raw).is_err());
    }

    #[test]
    fn repo_path_rejects_absolute_and_drive_paths(
        segments in prop::collection::vec(valid_segment(), 1..=3),
        drive in "[a-zA-Z]",
    ) {
        let rel = segments.join("/");
        let unix_abs = format!("/{rel}");
        let win_abs = format!("\\{rel}");
        let drive_slash = format!("{drive}:/{rel}");
        let drive_backslash = format!("{drive}:\\{rel}");
        prop_assert!(RepoPath::parse(&unix_abs).is_err());
        prop_assert!(RepoPath::parse(&win_abs).is_err());
        prop_assert!(RepoPath::parse(&drive_slash).is_err());
        prop_assert!(RepoPath::parse(&drive_backslash).is_err());
    }

    #[test]
    fn token_budget_parses_positive_values_and_shorthand(n in 1usize..=500_000) {
        let b = TokenBudget::new(n);
        prop_assert!(b.is_ok());
        if let Ok(budget) = b {
            prop_assert_eq!(budget.get(), n);
            let parsed: Result<TokenBudget, _> = budget.to_string().parse();
            prop_assert_eq!(parsed.ok(), Some(budget));
        }
    }

    #[test]
    fn line_range_enforces_order_and_one_based_bounds(a in 1usize..=10_000, b in 1usize..=10_000) {
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        let valid = LineRange::new(lo, hi);
        prop_assert!(valid.is_ok());
        if let Ok(r) = valid {
            prop_assert_eq!(r.line_count(), hi - lo + 1);
        }
        if lo < hi {
            prop_assert!(LineRange::new(hi, lo).is_err());
        }
    }

    #[test]
    fn preset_name_accepts_valid_identifiers(name in "[a-zA-Z0-9_-]{1,64}") {
        let parsed = PresetName::parse(&name);
        prop_assert!(parsed.is_ok());
    }

    #[test]
    fn symbol_id_accepts_qualified_names(
        a in "[A-Za-z_][A-Za-z0-9_]{0,20}",
        b in "[A-Za-z_][A-Za-z0-9_]{0,20}",
        sep in prop_oneof![Just("::"), Just(".")],
    ) {
        let raw = format!("{a}{sep}{b}");
        let parsed = SymbolId::parse(&raw);
        prop_assert!(parsed.is_ok());
        if let Ok(sym) = parsed {
            prop_assert_eq!(sym.as_str(), raw.as_str());
        }
    }

    #[test]
    fn audit_rule_accepts_lowercase_kebab_and_snake(rule in "[a-z0-9_-]{1,64}") {
        let parsed = AuditRule::parse(&rule);
        prop_assert!(parsed.is_ok());
    }

    #[test]
    fn memory_id_accepts_lowercase_slugs(slug in "[a-z0-9_-]{1,64}") {
        let parsed = MemoryId::parse(&slug);
        prop_assert!(parsed.is_ok());
    }
}

#[test]
fn boundary_deserialization_rejects_invalid_domain_values() -> Result<(), Box<dyn std::error::Error>>
{
    assert!(serde_json::from_str::<RepoPath>(r#""../secret.rs""#).is_err());
    assert!(serde_json::from_str::<RepoPath>(r#""/etc/passwd""#).is_err());
    assert!(serde_json::from_str::<TokenBudget>("0").is_err());
    assert!(serde_json::from_str::<LineRange>(r#"{"start":10,"end":5}"#).is_err());
    assert!(serde_json::from_str::<LineRange>(r#"{"start":0,"end":5}"#).is_err());
    assert!(serde_json::from_str::<PresetName>(r#""bad preset/name""#).is_err());
    assert!(serde_json::from_str::<SymbolId>(r#""   ""#).is_err());
    assert!(serde_json::from_str::<AuditRule>(r#""UPPER_BAD""#).is_err());
    assert!(serde_json::from_str::<AuditRule>(r#""has space""#).is_err());
    assert!(serde_json::from_str::<MemoryId>(r#""Bad/Slug""#).is_err());
    assert!(serde_json::from_str::<MemoryId>(r#""""#).is_err());
    assert_eq!("invariant".parse::<MemoryKind>()?, MemoryKind::Invariant);
    assert!("bogus".parse::<MemoryKind>().is_err());
    assert_eq!(
        MemoryId::from_title_slug("Use Vulkan 1.3 Bindless!")?.as_str(),
        "use-vulkan-1-3-bindless"
    );

    let mode: ExportMode = "skeleton".parse()?;
    assert_eq!(mode, ExportMode::Skeleton);
    assert_eq!(mode.as_str(), "skeleton");

    let budget: TokenBudget = "32k".parse()?;
    assert_eq!(budget.get(), 32_000);
    let m_budget: TokenBudget = "2M".parse()?;
    assert_eq!(m_budget.get(), 2_000_000);
    Ok(())
}
