use bael_model::{ImportKind, RawImport, Symbol, SymbolKind, Visibility};
use tree_sitter::Node;

use crate::ts_common::{
    ByteReplacement, apply_replacements, compact_signature, node_line_range, node_text, parse_tree,
};

fn rust_language() -> tree_sitter::Language {
    tree_sitter_rust::LANGUAGE.into()
}

pub(crate) fn extract_symbols(source: &str) -> Vec<Symbol> {
    let Some(tree) = parse_tree(rust_language(), source) else {
        return Vec::new();
    };
    let mut symbols = Vec::new();
    walk_rust(tree.root_node(), source, None, &mut symbols);
    symbols
}

fn walk_rust(node: Node<'_>, source: &str, container: Option<&str>, out: &mut Vec<Symbol>) {
    match node.kind() {
        "function_item" | "function_signature_item" => {
            if let Some(name_node) = node.child_by_field_name("name")
                && let Some(range) = node_line_range(node)
            {
                let name = node_text(name_node, source).to_owned();
                let qualified_name = match container {
                    Some(prefix) => format!("{prefix}::{name}"),
                    None => name.clone(),
                };
                let kind = if container.is_some() {
                    SymbolKind::Method
                } else {
                    SymbolKind::Function
                };
                let body = node.child_by_field_name("body");
                out.push(Symbol {
                    name,
                    qualified_name,
                    kind,
                    signature: compact_signature(node, body, source),
                    range,
                    visibility: rust_visibility(node, source),
                });
            }
            return;
        }
        "struct_item" | "enum_item" | "union_item" | "type_item" | "const_item" | "static_item"
        | "macro_definition" => {
            if let Some(name_node) = node.child_by_field_name("name")
                && let Some(range) = node_line_range(node)
            {
                let name = node_text(name_node, source).to_owned();
                let qualified_name = match container {
                    Some(prefix) => format!("{prefix}::{name}"),
                    None => name.clone(),
                };
                let kind = match node.kind() {
                    "struct_item" => SymbolKind::Struct,
                    "enum_item" => SymbolKind::Enum,
                    "union_item" => SymbolKind::Union,
                    "type_item" => SymbolKind::TypeAlias,
                    "macro_definition" => SymbolKind::Macro,
                    _ => SymbolKind::Constant,
                };
                let body = node.child_by_field_name("body");
                out.push(Symbol {
                    name,
                    qualified_name,
                    kind,
                    signature: compact_signature(node, body, source),
                    range,
                    visibility: rust_visibility(node, source),
                });
            }
            return;
        }
        "trait_item" => {
            if let Some(name_node) = node.child_by_field_name("name")
                && let Some(range) = node_line_range(node)
            {
                let name = node_text(name_node, source).to_owned();
                let qualified_name = match container {
                    Some(prefix) => format!("{prefix}::{name}"),
                    None => name.clone(),
                };
                let body = node.child_by_field_name("body");
                out.push(Symbol {
                    name: name.clone(),
                    qualified_name: qualified_name.clone(),
                    kind: SymbolKind::Trait,
                    signature: compact_signature(node, body, source),
                    range,
                    visibility: rust_visibility(node, source),
                });
                if let Some(body_node) = body {
                    let mut cursor = body_node.walk();
                    for child in body_node.children(&mut cursor) {
                        walk_rust(child, source, Some(&qualified_name), out);
                    }
                }
            }
            return;
        }
        "impl_item" => {
            let impl_target = impl_container_name(node, source);
            let next_container = match (container, impl_target.as_deref()) {
                (Some(p), Some(t)) => Some(format!("{p}::{t}")),
                (None, Some(t)) => Some(t.to_owned()),
                (Some(p), None) => Some(p.to_owned()),
                (None, None) => None,
            };
            if let Some(body_node) = node.child_by_field_name("body") {
                let mut cursor = body_node.walk();
                for child in body_node.children(&mut cursor) {
                    walk_rust(child, source, next_container.as_deref(), out);
                }
            }
            return;
        }
        "mod_item" => {
            if let Some(name_node) = node.child_by_field_name("name")
                && let Some(range) = node_line_range(node)
            {
                let name = node_text(name_node, source).to_owned();
                let qualified_name = match container {
                    Some(prefix) => format!("{prefix}::{name}"),
                    None => name.clone(),
                };
                let body = node.child_by_field_name("body");
                out.push(Symbol {
                    name,
                    qualified_name: qualified_name.clone(),
                    kind: SymbolKind::Module,
                    signature: compact_signature(node, body, source),
                    range,
                    visibility: rust_visibility(node, source),
                });
                if let Some(body_node) = body {
                    let mut cursor = body_node.walk();
                    for child in body_node.children(&mut cursor) {
                        walk_rust(child, source, Some(&qualified_name), out);
                    }
                }
            }
            return;
        }
        _ => {}
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_rust(child, source, container, out);
    }
}

fn impl_container_name(node: Node<'_>, source: &str) -> Option<String> {
    let type_node = node.child_by_field_name("type")?;
    let raw = node_text(type_node, source).trim();
    let stripped = raw.split('<').next().unwrap_or(raw).trim();
    if stripped.is_empty() {
        None
    } else {
        Some(stripped.to_owned())
    }
}

fn rust_visibility(node: Node<'_>, source: &str) -> Visibility {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "visibility_modifier" {
            let text = node_text(child, source).trim();
            return if text == "pub" {
                Visibility::Public
            } else if text.contains("crate") {
                Visibility::Crate
            } else {
                Visibility::Private
            };
        }
    }
    Visibility::Private
}

pub(crate) fn skeleton(source: &str) -> String {
    let Some(tree) = parse_tree(rust_language(), source) else {
        return source.to_owned();
    };
    let mut replacements = Vec::new();
    collect_rust_bodies(tree.root_node(), &mut replacements);
    apply_replacements(source, replacements)
}

fn collect_rust_bodies(node: Node<'_>, out: &mut Vec<ByteReplacement>) {
    if node.kind() == "function_item"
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
        collect_rust_bodies(child, out);
    }
}

pub(crate) fn extract_imports(source: &str) -> Vec<RawImport> {
    let Some(tree) = parse_tree(rust_language(), source) else {
        return Vec::new();
    };
    let mut imports = Vec::new();
    collect_rust_imports(tree.root_node(), source, &mut imports);
    imports
}

fn collect_rust_imports(node: Node<'_>, source: &str, out: &mut Vec<RawImport>) {
    match node.kind() {
        "mod_item" => {
            if node.child_by_field_name("body").is_none()
                && let Some(name_node) = node.child_by_field_name("name")
            {
                out.push(RawImport {
                    specifier: node_text(name_node, source).trim().to_owned(),
                    line: node.start_position().row + 1,
                    kind: ImportKind::RustMod,
                });
            }
            if let Some(body) = node.child_by_field_name("body") {
                let mut cursor = body.walk();
                for child in body.children(&mut cursor) {
                    collect_rust_imports(child, source, out);
                }
            }
            return;
        }
        "use_declaration" => {
            let line = node.start_position().row + 1;
            if let Some(arg) = node.child_by_field_name("argument") {
                let mut paths = Vec::new();
                expand_use_tree(arg, source, "", &mut paths);
                for path in paths {
                    let kind = if path.starts_with("crate::")
                        || path.starts_with("super::")
                        || path.starts_with("self::")
                    {
                        ImportKind::RelativeModule
                    } else {
                        ImportKind::Module
                    };
                    out.push(RawImport {
                        specifier: path,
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
        collect_rust_imports(child, source, out);
    }
}

fn expand_use_tree(node: Node<'_>, source: &str, prefix: &str, out: &mut Vec<String>) {
    match node.kind() {
        "scoped_use_list" => {
            let base = node
                .child_by_field_name("path")
                .map(|p| join_rust_path(prefix, node_text(p, source).trim()))
                .unwrap_or_else(|| prefix.to_owned());
            if let Some(list) = node.child_by_field_name("list") {
                let mut cursor = list.walk();
                for child in list.named_children(&mut cursor) {
                    expand_use_tree(child, source, &base, out);
                }
            }
        }
        "use_as_clause" => {
            if let Some(path) = node.child_by_field_name("path") {
                expand_use_tree(path, source, prefix, out);
            }
        }
        "use_wildcard" => {
            let text = node_text(node, source).trim();
            let trimmed = text.trim_end_matches("::*").trim_end_matches('*').trim();
            let full = join_rust_path(prefix, trimmed);
            if !full.is_empty() {
                out.push(full);
            }
        }
        "use_list" => {
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                expand_use_tree(child, source, prefix, out);
            }
        }
        _ => {
            let text = node_text(node, source).trim();
            if text == "self" {
                if !prefix.is_empty() {
                    out.push(prefix.to_owned());
                }
            } else if !text.is_empty() {
                out.push(join_rust_path(prefix, text));
            }
        }
    }
}

fn join_rust_path(prefix: &str, suffix: &str) -> String {
    if prefix.is_empty() {
        suffix.to_owned()
    } else if suffix.is_empty() {
        prefix.to_owned()
    } else {
        format!("{prefix}::{suffix}")
    }
}
