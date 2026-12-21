use std::fs;

use bael_audit::audit_repo;
use bael_model::AuditSeverity;
use tempfile::TempDir;

#[test]
fn detects_file_length_oversized_fn_cycles_layer_violations_and_markers()
-> Result<(), Box<dyn std::error::Error>> {
    let temp = TempDir::new()?;
    let root = temp.path();

    fs::create_dir_all(root.join(".bael"))?;
    fs::create_dir_all(root.join("packages/core"))?;
    fs::create_dir_all(root.join("runtime"))?;
    fs::create_dir_all(root.join("src"))?;

    fs::write(
        root.join(".bael/rules.toml"),
        r#"
warn_file_lines = 15
max_file_lines = 30
max_function_lines = 10

[[layer_rules]]
from = "packages/**"
forbid_to = "runtime/**"
reason = "packages must stay freestanding and never depend on runtime"
"#,
    )?;

    fs::write(
        root.join("runtime/host.mojo"),
        "fn host_tick():\n    pass\n",
    )?;

    // Violation: packages importing runtime + oversized function + TODO marker + > 15 lines
    let mut pkg_src = String::from("from runtime.host import host_tick\n\nfn huge_step():\n");
    pkg_src.push_str("    # TODO: split physics step\n");
    for i in 0..14 {
        pkg_src.push_str(&format!("    var x{i} = {i}\n"));
    }
    fs::write(root.join("packages/core/sim.mojo"), pkg_src)?;

    // Cycle in Rust
    fs::write(
        root.join("src/a.rs"),
        "use crate::b::b_fn;\npub fn a_fn() { b_fn(); }\n",
    )?;
    fs::write(
        root.join("src/b.rs"),
        "use crate::a::a_fn;\npub fn b_fn() { a_fn(); }\n",
    )?;

    let report = audit_repo(root, None)?;
    assert_eq!(report.rules_source, ".bael/rules.toml");
    assert_eq!(report.summary.cycles_found, 1);

    let has_rule = |rule: &str, sev: AuditSeverity| {
        report
            .findings
            .iter()
            .any(|f| f.rule.as_str() == rule && f.severity == sev)
    };

    assert!(has_rule("layer-violation", AuditSeverity::Error));
    assert!(has_rule("dependency-cycle", AuditSeverity::Error));
    assert!(has_rule("file-length-warning", AuditSeverity::Warning));
    assert!(has_rule("function-too-long", AuditSeverity::Warning));
    assert!(has_rule("todo-marker", AuditSeverity::Info));

    let todo_finding = report
        .findings
        .iter()
        .find(|f| f.rule.as_str() == "todo-marker")
        .ok_or("missing todo-marker finding")?;
    assert_eq!(todo_finding.message, "TODO: split physics step");

    // Deterministic ordering: errors precede warnings precede info.
    for pair in report.findings.windows(2) {
        assert!(pair[0].severity <= pair[1].severity);
    }
    Ok(())
}
