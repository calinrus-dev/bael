use bael_model::{ImportKind, RawImport, Symbol, SymbolKind, Visibility};
use tree_sitter::Node;

use crate::ts_common::{
    ByteReplacement, apply_replacements, compact_signature, node_line_range, node_text, parse_tree,
};

fn c_cpp_language(is_cpp: bool) -> tree_sitter::Language {
    if is_cpp {
        tree_sitter_cpp::LANGUAGE.into()
    } else {
        tree_sitter_c::LANGUAGE.into()
    }
}

pub(crate) fn extract_symbols(source: &str, is_cpp: bool) -> Vec<Symbol> {
    let Some(tree) = parse_tree(c_cpp_language(is_cpp), source) else {
        return Vec::new();
    };
    let mut symbols = Vec::new();
    walk_c_cpp(tree.root_node(), source, None, &mut symbols);
    symbols
}

fn walk_c_cpp(node: Node<'_>, source: &str, container: Option<&str>, out: &mut Vec<Symbol>) {
    match node.kind() {
        "function_definition" => {
            if let Some(decl) = node.child_by_field_name("declarator")
                && let Some(name) = extract_declarator_name(decl, source)
                && let Some(range) = node_line_range(node)
            {
                let qualified_name = qualify(container, &name);
                let kind = if container.is_some() || name.contains("::") {
                    SymbolKind::Method
                } else {
                    SymbolKind::Function
                };
                let body = node.child_by_field_name("body");
                out.push(Symbol {
                    name: short_cpp_name(&name),
                    qualified_name,
                    kind,
                    signature: compact_signature(node, body, source),
                    range,
                    visibility: c_visibility(node, source),
                });
            }
            return;
        }
        "declaration" | "field_declaration" => {
            // Capture C/C++ header function prototypes (e.g. `int foo(void);`).
            if let Some(decl) = node.child_by_field_name("declarator")
                && has_function_declarator(decl)
                && let Some(name) = extract_declarator_name(decl, source)
                && let Some(range) = node_line_range(node)
            {
                let qualified_name = qualify(container, &name);
                let kind = if container.is_some() {
                    SymbolKind::Method
                } else {
                    SymbolKind::Function
                };
                out.push(Symbol {
                    name: short_cpp_name(&name),
                    qualified_name,
                    kind,
                    signature: compact_signature(node, None, source),
                    range,
                    visibility: c_visibility(node, source),
                });
                return;
            }
        }
        "type_definition" => {
            if let Some(decl) = node.child_by_field_name("declarator")
                && let Some(name) = extract_declarator_name(decl, source)
                && let Some(range) = node_line_range(node)
            {
                let kind = typedef_kind(node);
                let body = find_child_kind(node, "field_declaration_list")
                    .or_else(|| find_child_kind(node, "enumerator_list"));
                let sig = match body {
                    Some(_) => format!("typedef {} {name}", kind.as_str()),
                    None => compact_signature(node, None, source),
                };
                out.push(Symbol {
                    name: name.clone(),
                    qualified_name: qualify(container, &name),
                    kind,
                    signature: sig,
                    range,
                    visibility: Visibility::Public,
                });
                return;
            }
        }
        "struct_specifier" | "union_specifier" | "enum_specifier" | "class_specifier" => {
            if let Some(body) = node.child_by_field_name("body")
                && let Some(name_node) = node.child_by_field_name("name")
                && let Some(range) = node_line_range(node)
            {
                let name = node_text(name_node, source).trim().to_owned();
                if !name.is_empty() {
                    let qualified_name = qualify(container, &name);
                    let kind = match node.kind() {
                        "struct_specifier" => SymbolKind::Struct,
                        "union_specifier" => SymbolKind::Union,
                        "enum_specifier" => SymbolKind::Enum,
                        _ => SymbolKind::Class,
                    };
                    out.push(Symbol {
                        name,
                        qualified_name: qualified_name.clone(),
                        kind,
                        signature: compact_signature(node, Some(body), source),
                        range,
                        visibility: Visibility::Public,
                    });
                    if matches!(node.kind(), "class_specifier" | "struct_specifier") {
                        let mut cursor = body.walk();
                        for child in body.children(&mut cursor) {
                            walk_c_cpp(child, source, Some(&qualified_name), out);
                        }
                    }
                    return;
                }
            }
        }
        "namespace_definition" => {
            let name = node
                .child_by_field_name("name")
                .map(|n| node_text(n, source).trim().to_owned())
                .filter(|s| !s.is_empty());
            let next_container = match (container, name.as_deref()) {
                (Some(p), Some(n)) => Some(format!("{p}::{n}")),
                (None, Some(n)) => Some(n.to_owned()),
                (Some(p), None) => Some(p.to_owned()),
                (None, None) => None,
            };
            if let Some(n) = name
                && let Some(range) = node_line_range(node)
            {
                let body = node.child_by_field_name("body");
                out.push(Symbol {
                    name: n.clone(),
                    qualified_name: qualify(container, &n),
                    kind: SymbolKind::Namespace,
                    signature: compact_signature(node, body, source),
                    range,
                    visibility: Visibility::Public,
                });
            }
            if let Some(body) = node.child_by_field_name("body") {
                let mut cursor = body.walk();
                for child in body.children(&mut cursor) {
                    walk_c_cpp(child, source, next_container.as_deref(), out);
                }
            }
            return;
        }
        "preproc_function_def" => {
            if let Some(name_node) = node.child_by_field_name("name")
                && let Some(range) = node_line_range(node)
            {
                let name = node_text(name_node, source).trim().to_owned();
                out.push(Symbol {
                    name: name.clone(),
                    qualified_name: qualify(container, &name),
                    kind: SymbolKind::Macro,
                    signature: format!("#define {name}(...)"),
                    range,
                    visibility: Visibility::Public,
                });
            }
            return;
        }
        _ => {}
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_c_cpp(child, source, container, out);
    }
}

fn has_function_declarator(node: Node<'_>) -> bool {
    if node.kind() == "function_declarator" {
        return true;
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if has_function_declarator(child) {
            return true;
        }
    }
    false
}

fn extract_declarator_name(node: Node<'_>, source: &str) -> Option<String> {
    match node.kind() {
        "identifier"
        | "type_identifier"
        | "field_identifier"
        | "qualified_identifier"
        | "destructor_name"
        | "operator_name" => {
            let txt = node_text(node, source).trim();
            if txt.is_empty() {
                None
            } else {
                Some(txt.to_owned())
            }
        }
        _ => {
            if let Some(inner) = node.child_by_field_name("declarator")
                && let Some(found) = extract_declarator_name(inner, source)
            {
                return Some(found);
            }
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                if let Some(found) = extract_declarator_name(child, source) {
                    return Some(found);
                }
            }
            None
        }
    }
}

fn typedef_kind(node: Node<'_>) -> SymbolKind {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        match child.kind() {
            "struct_specifier" => return SymbolKind::Struct,
            "union_specifier" => return SymbolKind::Union,
            "enum_specifier" => return SymbolKind::Enum,
            _ => {}
        }
    }
    SymbolKind::TypeAlias
}

fn find_child_kind<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == kind {
            return Some(child);
        }
        if let Some(found) = find_child_kind(child, kind) {
            return Some(found);
        }
    }
    None
}

fn c_visibility(node: Node<'_>, source: &str) -> Visibility {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "storage_class_specifier" && node_text(child, source).trim() == "static"
        {
            return Visibility::Private;
        }
    }
    Visibility::Public
}

fn qualify(container: Option<&str>, name: &str) -> String {
    match container {
        Some(prefix) => format!("{prefix}::{name}"),
        None => name.to_owned(),
    }
}

fn short_cpp_name(name: &str) -> String {
    name.rsplit("::").next().unwrap_or(name).to_owned()
}

pub(crate) fn skeleton(source: &str, is_cpp: bool) -> String {
    let Some(tree) = parse_tree(c_cpp_language(is_cpp), source) else {
        return source.to_owned();
    };
    let mut replacements = Vec::new();
    collect_c_bodies(tree.root_node(), &mut replacements);
    apply_replacements(source, replacements)
}

fn collect_c_bodies(node: Node<'_>, out: &mut Vec<ByteReplacement>) {
    if node.kind() == "function_definition"
        && let Some(body) = node.child_by_field_name("body")
    {
        out.push(ByteReplacement {
            start: body.start_byte(),
            end: body.end_byte(),
            replacement: "{ /* ... */ }".to_owned(),
        });
        return;
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_c_bodies(child, out);
    }
}

pub(crate) fn extract_imports(source: &str, is_cpp: bool) -> Vec<RawImport> {
    let Some(tree) = parse_tree(c_cpp_language(is_cpp), source) else {
        return Vec::new();
    };
    let mut imports = Vec::new();
    collect_includes(tree.root_node(), source, &mut imports);
    imports
}

fn collect_includes(node: Node<'_>, source: &str, out: &mut Vec<RawImport>) {
    if node.kind() == "preproc_include"
        && let Some(path_node) = node.child_by_field_name("path")
    {
        let raw = node_text(path_node, source).trim();
        let line = node.start_position().row + 1;
        if let Some(inner) = raw.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            if !inner.is_empty() {
                out.push(RawImport {
                    specifier: inner.to_owned(),
                    line,
                    kind: ImportKind::IncludeLocal,
                });
            }
        } else if let Some(inner) = raw.strip_prefix('<').and_then(|s| s.strip_suffix('>'))
            && !inner.is_empty()
        {
            out.push(RawImport {
                specifier: inner.to_owned(),
                line,
                kind: ImportKind::IncludeSystem,
            });
        }
        return;
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_includes(child, source, out);
    }
}
