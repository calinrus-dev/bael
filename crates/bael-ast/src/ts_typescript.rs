use bael_model::{ImportKind, LineRange, RawImport, RepoPath, Symbol, SymbolKind, Visibility};
use tree_sitter::Node;

use crate::ts_common::{
    ByteReplacement, apply_replacements, compact_signature, node_line_range, node_text, parse_tree,
};

fn ts_language_for(path: &RepoPath) -> tree_sitter::Language {
    match path.extension().map(str::to_ascii_lowercase).as_deref() {
        Some("ts" | "mts" | "cts") => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        _ => tree_sitter_typescript::LANGUAGE_TSX.into(),
    }
}

pub(crate) fn extract_symbols(path: &RepoPath, source: &str) -> Vec<Symbol> {
    let Some(tree) = parse_tree(ts_language_for(path), source) else {
        return Vec::new();
    };
    let mut symbols = Vec::new();
    walk_ts(
        tree.root_node(),
        source,
        None,
        Visibility::Private,
        None,
        &mut symbols,
    );
    symbols
}

fn walk_ts(
    node: Node<'_>,
    source: &str,
    container: Option<&str>,
    inherited_vis: Visibility,
    export_start: Option<usize>,
    out: &mut Vec<Symbol>,
) {
    match node.kind() {
        "export_statement" => {
            let start = node.start_position().row + 1;
            if let Some(decl) = node.child_by_field_name("declaration") {
                walk_ts(
                    decl,
                    source,
                    container,
                    Visibility::Public,
                    Some(start),
                    out,
                );
            }
            return;
        }
        "function_declaration" | "generator_function_declaration" => {
            if let Some(name_node) = node.child_by_field_name("name")
                && let Some(range) = expanded_range(node, export_start)
            {
                let name = node_text(name_node, source).trim().to_owned();
                let qualified_name = qualify(container, &name);
                let body = node.child_by_field_name("body");
                out.push(Symbol {
                    name,
                    qualified_name,
                    kind: SymbolKind::Function,
                    signature: compact_signature(node, body, source),
                    range,
                    visibility: inherited_vis,
                });
            }
            return;
        }
        "class_declaration" | "abstract_class_declaration" => {
            if let Some(name_node) = node.child_by_field_name("name")
                && let Some(range) = expanded_range(node, export_start)
            {
                let name = node_text(name_node, source).trim().to_owned();
                let qualified_name = qualify(container, &name);
                let body = node.child_by_field_name("body");
                out.push(Symbol {
                    name,
                    qualified_name: qualified_name.clone(),
                    kind: SymbolKind::Class,
                    signature: compact_signature(node, body, source),
                    range,
                    visibility: inherited_vis,
                });
                if let Some(body_node) = body {
                    let mut cursor = body_node.walk();
                    for child in body_node.children(&mut cursor) {
                        walk_ts(
                            child,
                            source,
                            Some(&qualified_name),
                            Visibility::Public,
                            None,
                            out,
                        );
                    }
                }
            }
            return;
        }
        "method_definition" => {
            if let Some(name_node) = node.child_by_field_name("name")
                && let Some(range) = node_line_range(node)
            {
                let name = node_text(name_node, source).trim().to_owned();
                let qualified_name = qualify(container, &name);
                let body = node.child_by_field_name("body");
                out.push(Symbol {
                    name,
                    qualified_name,
                    kind: SymbolKind::Method,
                    signature: compact_signature(node, body, source),
                    range,
                    visibility: ts_member_visibility(node, source),
                });
            }
            return;
        }
        "interface_declaration" | "type_alias_declaration" | "enum_declaration" => {
            if let Some(name_node) = node.child_by_field_name("name")
                && let Some(range) = expanded_range(node, export_start)
            {
                let name = node_text(name_node, source).trim().to_owned();
                let qualified_name = qualify(container, &name);
                let kind = match node.kind() {
                    "interface_declaration" => SymbolKind::Interface,
                    "enum_declaration" => SymbolKind::Enum,
                    _ => SymbolKind::TypeAlias,
                };
                let body = node.child_by_field_name("body");
                out.push(Symbol {
                    name,
                    qualified_name,
                    kind,
                    signature: compact_signature(node, body, source),
                    range,
                    visibility: inherited_vis,
                });
            }
            return;
        }
        "lexical_declaration" | "variable_declaration" if container.is_none() => {
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                if child.kind() == "variable_declarator"
                    && let Some(name_node) = child.child_by_field_name("name")
                    && let Some(value) = child.child_by_field_name("value")
                    && matches!(value.kind(), "arrow_function" | "function_expression")
                    && let Some(range) = expanded_range(node, export_start)
                {
                    let name = node_text(name_node, source).trim().to_owned();
                    let body = value.child_by_field_name("body");
                    out.push(Symbol {
                        name: name.clone(),
                        qualified_name: name,
                        kind: SymbolKind::Function,
                        signature: compact_signature(node, body, source),
                        range,
                        visibility: inherited_vis,
                    });
                }
            }
            return;
        }
        _ => {}
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_ts(child, source, container, inherited_vis, None, out);
    }
}

fn expanded_range(node: Node<'_>, export_start: Option<usize>) -> Option<LineRange> {
    let range = node_line_range(node)?;
    match export_start {
        Some(start) => LineRange::new(start.min(range.start()), range.end()).ok(),
        None => Some(range),
    }
}

fn ts_member_visibility(node: Node<'_>, source: &str) -> Visibility {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "accessibility_modifier" {
            return match node_text(child, source).trim() {
                "private" | "protected" => Visibility::Private,
                _ => Visibility::Public,
            };
        }
    }
    Visibility::Public
}

fn qualify(container: Option<&str>, name: &str) -> String {
    match container {
        Some(prefix) => format!("{prefix}.{name}"),
        None => name.to_owned(),
    }
}

pub(crate) fn skeleton(path: &RepoPath, source: &str) -> String {
    let Some(tree) = parse_tree(ts_language_for(path), source) else {
        return source.to_owned();
    };
    let mut replacements = Vec::new();
    collect_ts_bodies(tree.root_node(), &mut replacements);
    apply_replacements(source, replacements)
}

fn collect_ts_bodies(node: Node<'_>, out: &mut Vec<ByteReplacement>) {
    match node.kind() {
        "function_declaration"
        | "generator_function_declaration"
        | "method_definition"
        | "arrow_function"
        | "function_expression" => {
            if let Some(body) = node.child_by_field_name("body")
                && body.kind() == "statement_block"
            {
                out.push(ByteReplacement {
                    start: body.start_byte(),
                    end: body.end_byte(),
                    replacement: "{ /* ... */ }".to_owned(),
                });
                return;
            }
        }
        _ => {}
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_ts_bodies(child, out);
    }
}

pub(crate) fn extract_imports(path: &RepoPath, source: &str) -> Vec<RawImport> {
    let Some(tree) = parse_tree(ts_language_for(path), source) else {
        return Vec::new();
    };
    let mut imports = Vec::new();
    collect_ts_imports(tree.root_node(), source, &mut imports);
    imports
}

fn collect_ts_imports(node: Node<'_>, source: &str, out: &mut Vec<RawImport>) {
    match node.kind() {
        "import_statement" | "export_statement" => {
            if let Some(src) = node.child_by_field_name("source") {
                push_ts_specifier(node_text(src, source), node.start_position().row + 1, out);
            }
            return;
        }
        "call_expression" => {
            if let Some(func) = node.child_by_field_name("function")
                && matches!(node_text(func, source).trim(), "require" | "import")
                && let Some(args) = node.child_by_field_name("arguments")
                && let Some(first) = args.named_child(0)
                && first.kind() == "string"
            {
                push_ts_specifier(node_text(first, source), node.start_position().row + 1, out);
            }
        }
        _ => {}
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_ts_imports(child, source, out);
    }
}

fn push_ts_specifier(raw: &str, line: usize, out: &mut Vec<RawImport>) {
    let trimmed = raw.trim().trim_matches(['"', '\'', '`']);
    if trimmed.is_empty() {
        return;
    }
    let kind = if trimmed.starts_with('.') || trimmed.starts_with('/') {
        ImportKind::RelativeModule
    } else {
        ImportKind::Module
    };
    out.push(RawImport {
        specifier: trimmed.to_owned(),
        line,
        kind,
    });
}
