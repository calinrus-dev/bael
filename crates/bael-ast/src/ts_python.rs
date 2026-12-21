use bael_model::{ImportKind, RawImport, Symbol, SymbolKind, Visibility};
use tree_sitter::Node;

use crate::ts_common::{
    ByteReplacement, apply_replacements, compact_signature, node_line_range, node_text, parse_tree,
};

fn python_language() -> tree_sitter::Language {
    tree_sitter_python::LANGUAGE.into()
}

pub(crate) fn extract_symbols(source: &str) -> Vec<Symbol> {
    let Some(tree) = parse_tree(python_language(), source) else {
        return Vec::new();
    };
    let mut symbols = Vec::new();
    walk_python(tree.root_node(), source, None, None, &mut symbols);
    symbols
}

fn walk_python(
    node: Node<'_>,
    source: &str,
    container: Option<&str>,
    decorator_start_row: Option<usize>,
    out: &mut Vec<Symbol>,
) {
    match node.kind() {
        "decorated_definition" => {
            let start_row = node.start_position().row + 1;
            if let Some(def) = node.child_by_field_name("definition") {
                walk_python(def, source, container, Some(start_row), out);
            }
            return;
        }
        "function_definition" => {
            if let Some(name_node) = node.child_by_field_name("name")
                && let Some(mut range) = node_line_range(node)
            {
                if let Some(dec_start) = decorator_start_row
                    && let Ok(expanded) = bael_model::LineRange::new(dec_start, range.end())
                {
                    range = expanded;
                }
                let name = node_text(name_node, source).trim().to_owned();
                let qualified_name = match container {
                    Some(prefix) => format!("{prefix}.{name}"),
                    None => name.clone(),
                };
                let kind = if container.is_some() {
                    SymbolKind::Method
                } else {
                    SymbolKind::Function
                };
                let body = node.child_by_field_name("body");
                out.push(Symbol {
                    visibility: py_visibility(&name),
                    name,
                    qualified_name,
                    kind,
                    signature: compact_signature(node, body, source),
                    range,
                });
            }
            return;
        }
        "class_definition" => {
            if let Some(name_node) = node.child_by_field_name("name")
                && let Some(mut range) = node_line_range(node)
            {
                if let Some(dec_start) = decorator_start_row
                    && let Ok(expanded) = bael_model::LineRange::new(dec_start, range.end())
                {
                    range = expanded;
                }
                let name = node_text(name_node, source).trim().to_owned();
                let qualified_name = match container {
                    Some(prefix) => format!("{prefix}.{name}"),
                    None => name.clone(),
                };
                let body = node.child_by_field_name("body");
                out.push(Symbol {
                    visibility: py_visibility(&name),
                    name,
                    qualified_name: qualified_name.clone(),
                    kind: SymbolKind::Class,
                    signature: compact_signature(node, body, source),
                    range,
                });
                if let Some(body_node) = body {
                    let mut cursor = body_node.walk();
                    for child in body_node.children(&mut cursor) {
                        walk_python(child, source, Some(&qualified_name), None, out);
                    }
                }
            }
            return;
        }
        "expression_statement" if container.is_none() => {
            if let Some(assign) = node.named_child(0)
                && assign.kind() == "assignment"
                && let Some(left) = assign.child_by_field_name("left")
                && left.kind() == "identifier"
            {
                let name = node_text(left, source).trim();
                if is_const_ident(name)
                    && let Some(range) = node_line_range(assign)
                {
                    out.push(Symbol {
                        visibility: py_visibility(name),
                        name: name.to_owned(),
                        qualified_name: name.to_owned(),
                        kind: SymbolKind::Constant,
                        signature: compact_signature(assign, None, source),
                        range,
                    });
                }
            }
            return;
        }
        _ => {}
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_python(child, source, container, None, out);
    }
}

fn py_visibility(name: &str) -> Visibility {
    if name.starts_with('_') && !(name.starts_with("__") && name.ends_with("__")) {
        Visibility::Private
    } else {
        Visibility::Public
    }
}

fn is_const_ident(name: &str) -> bool {
    name.len() >= 2
        && name.chars().any(|c| c.is_ascii_uppercase())
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

pub(crate) fn skeleton(source: &str) -> String {
    let Some(tree) = parse_tree(python_language(), source) else {
        return source.to_owned();
    };
    let mut replacements = Vec::new();
    collect_python_bodies(tree.root_node(), source, &mut replacements);
    apply_replacements(source, replacements)
}

fn collect_python_bodies(node: Node<'_>, source: &str, out: &mut Vec<ByteReplacement>) {
    if node.kind() == "function_definition"
        && let Some(body) = node.child_by_field_name("body")
    {
        let indent = " ".repeat(body.start_position().column);
        let replacement = match leading_docstring(body, source) {
            Some(doc) => format!("{doc}\n{indent}..."),
            None => "...".to_owned(),
        };
        out.push(ByteReplacement {
            start: body.start_byte(),
            end: body.end_byte(),
            replacement,
        });
        return;
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_python_bodies(child, source, out);
    }
}

fn leading_docstring<'a>(body: Node<'_>, source: &'a str) -> Option<&'a str> {
    let first = body.named_child(0)?;
    if first.kind() == "expression_statement"
        && let Some(expr) = first.named_child(0)
        && expr.kind() == "string"
    {
        return Some(node_text(expr, source).trim());
    }
    None
}

pub(crate) fn extract_imports(source: &str) -> Vec<RawImport> {
    let Some(tree) = parse_tree(python_language(), source) else {
        return Vec::new();
    };
    let mut imports = Vec::new();
    collect_python_imports(tree.root_node(), source, &mut imports);
    imports
}

fn collect_python_imports(node: Node<'_>, source: &str, out: &mut Vec<RawImport>) {
    match node.kind() {
        "import_statement" => {
            let line = node.start_position().row + 1;
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                let spec = match child.kind() {
                    "dotted_name" => node_text(child, source).trim().to_owned(),
                    "aliased_import" => child
                        .child_by_field_name("name")
                        .map(|n| node_text(n, source).trim().to_owned())
                        .unwrap_or_default(),
                    _ => String::new(),
                };
                if !spec.is_empty() {
                    out.push(RawImport {
                        specifier: spec,
                        line,
                        kind: ImportKind::Module,
                    });
                }
            }
            return;
        }
        "import_from_statement" => {
            let line = node.start_position().row + 1;
            if let Some(module_node) = node.child_by_field_name("module_name") {
                let spec = node_text(module_node, source).trim().to_owned();
                if !spec.is_empty() {
                    let kind = if spec.starts_with('.') {
                        ImportKind::RelativeModule
                    } else {
                        ImportKind::Module
                    };
                    out.push(RawImport {
                        specifier: spec,
                        line,
                        kind,
                    });
                }
            }
            return;
        }
        _ => {}
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_python_imports(child, source, out);
    }
}
