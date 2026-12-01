use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use clang::{Accessibility, Entity, EntityKind, Type, TypeKind};
use sha2::{Digest, Sha256};

use super::{index, is_deleted, qualified};
use crate::{Config, Result};

pub fn constant_probes(root: Entity<'_>, config: &mut Config) -> Result<String> {
    let mut candidates = BTreeMap::new();
    index(root, &mut candidates);

    for child in root.get_children() {
        if child.get_kind() == EntityKind::MacroDefinition
            && let Some(name) = child.get_name()
        {
            candidates.insert(name, child);
        }
    }

    let mut source = String::new();
    for selector in &config.constants {
        let matches = candidates
            .iter()
            .filter(|(name, _)| match selector.strip_suffix('*') {
                Some(prefix) => name.starts_with(prefix),
                None => *name == selector,
            })
            .collect::<Vec<_>>();
        if matches.is_empty() {
            return Err(format!("constant selector {selector} matched nothing").into());
        }

        for (name, entity) in matches {
            if entity.get_kind() == EntityKind::MacroDefinition && entity.is_function_like_macro() {
                return Err(format!("{name} is a function-like macro; use a typed adapter").into());
            }
            if !matches!(
                entity.get_kind(),
                EntityKind::MacroDefinition | EntityKind::VarDecl | EntityKind::EnumConstantDecl
            ) {
                return Err(format!("{name} is not a constant declaration").into());
            }
            if config.constant_probes.contains_key(name) {
                continue;
            }

            let hash = format!("{:x}", Sha256::digest(name.as_bytes()));
            let probe = format!("RSConstant_{}", &hash[..16]);
            source.push_str(&format!(
                "\ninline constexpr auto {probe} = ({name});\nusing {probe}_type = decltype({name});\n"
            ));
            config.constant_probes.insert(name.clone(), probe);
        }
    }

    Ok(source)
}

pub(super) fn string_size(declarations: &BTreeMap<String, Entity<'_>>, probe: &str) -> Result<Option<usize>> {
    let original = declarations
        .get(&format!("{probe}_type"))
        .and_then(|e| e.get_typedef_underlying_type())
        .ok_or("constant has no original type")?
        .get_canonical_type();
    let original = original
        .get_pointee_type()
        .filter(|_| original.get_kind() == TypeKind::LValueReference)
        .unwrap_or(original);
    if original.get_kind() != TypeKind::ConstantArray {
        return Ok(None);
    }
    if !original.is_const_qualified()
        || !original
            .get_element_type()
            .is_some_and(|t| matches!(t.get_kind(), TypeKind::CharS | TypeKind::CharU))
    {
        return Err("only const narrow character arrays are supported as string constants".into());
    }

    let size = original.get_sizeof()?;
    if !(1..=4096).contains(&size) {
        return Err("string constant must contain 1..=4096 bytes".into());
    }

    Ok(Some(size))
}

pub fn constant_bytes(root: Entity<'_>, config: &Config) -> Result<String> {
    let mut declarations = BTreeMap::new();
    index(root, &mut declarations);

    let mut source = String::new();
    for probe in config.constant_probes.values() {
        if let Some(size) = string_size(&declarations, probe)? {
            for i in 0..size {
                source.push_str(&format!(
                    "inline constexpr unsigned char {probe}_byte_{i} = static_cast<unsigned char>({probe}[{i}]);\n"
                ));
            }
        }
    }

    Ok(source)
}

pub fn template_probes(root: Entity<'_>, config: &Config) -> Result<String> {
    let mut declarations = BTreeMap::new();
    index(root, &mut declarations);

    let mut source = String::from("#include <type_traits>\n");
    for name in config.types.iter().chain(config.aliases.keys()) {
        let entity = declarations.get(name).ok_or_else(|| format!("type {name} not found"))?;
        let ty = entity
            .get_typedef_underlying_type()
            .or_else(|| entity.get_type())
            .ok_or("type has no definition")?;
        if ty.get_sizeof().is_ok() {
            writeln!(
                source,
                "inline constexpr bool {} = std::is_destructible_v<{name}> && !std::is_trivially_destructible_v<{name}>;",
                destructor_probe(name)
            )?;
        }
    }

    for (alias, cpp) in &config.aliases {
        let entity = declarations.get(alias).ok_or_else(|| format!("alias {alias} not found"))?;
        let ty = entity
            .get_typedef_underlying_type()
            .ok_or("alias has no type")?
            .get_canonical_type();
        let Some(template) = ty.get_declaration().and_then(|e| e.get_template()) else {
            continue;
        };

        let template_name = template.get_name().ok_or("template has no name")?;
        let spelling = |ty: Type<'_>| qualify_injected_name(&ty.get_display_name(), &template_name, cpp);
        let namespace = template
            .get_semantic_parent()
            .filter(|p| p.get_kind() == EntityKind::Namespace)
            .and_then(qualified);
        if let Some(namespace) = &namespace {
            writeln!(source, "namespace {namespace} {{")?;
        }
        writeln!(source, "struct RSInspect_{alias} {{")?;

        let parameters = template
            .get_children()
            .into_iter()
            .filter(|e| e.get_kind() == EntityKind::TemplateTypeParameter)
            .collect::<Vec<_>>();
        let arguments = ty.get_template_argument_types().ok_or("template arguments are unavailable")?;
        if parameters.len() != arguments.len() {
            return Err(format!("{alias}: non-type template parameters need an explicit adapter").into());
        }

        for (parameter, argument) in parameters.iter().zip(arguments) {
            writeln!(
                source,
                "using {} = {};",
                parameter.get_name().ok_or("unnamed template parameter")?,
                argument.ok_or("non-type template argument")?.get_display_name()
            )?;
        }

        for member in template.get_children() {
            if matches!(member.get_accessibility(), Some(Accessibility::Private | Accessibility::Protected)) {
                continue;
            }

            if matches!(member.get_kind(), EntityKind::TypedefDecl | EntityKind::TypeAliasDecl) {
                let name = member.get_name().ok_or("unnamed typedef")?;
                writeln!(source, "using {name} = typename {cpp}::{name};")?;
            }
        }

        for (i, member) in template.get_children().into_iter().enumerate() {
            if matches!(member.get_accessibility(), Some(Accessibility::Private | Accessibility::Protected)) {
                continue;
            }

            match member.get_kind() {
                EntityKind::BaseSpecifier => {
                    writeln!(
                        source,
                        "using RSBase{i} = {};",
                        member.get_type().ok_or("template base has no type")?.get_display_name()
                    )?;
                }
                EntityKind::Method | EntityKind::Constructor | EntityKind::Destructor => {
                    if member.get_kind() == EntityKind::Method {
                        let result = member.get_result_type().ok_or("template method has no result")?;
                        writeln!(source, "using Result{i} = {};", spelling(result))?;
                    }

                    let mut args = Vec::new();
                    for (j, argument) in member.get_arguments().unwrap_or_default().iter().enumerate() {
                        writeln!(
                            source,
                            "using Arg{i}_{j} = {};",
                            spelling(argument.get_type().ok_or("template argument has no type")?)
                        )?;
                        args.push(format!("Arg{i}_{j}"));
                    }

                    let head = match member.get_kind() {
                        EntityKind::Constructor => format!("RSInspect_{alias}"),
                        EntityKind::Destructor => format!("~RSInspect_{alias}"),
                        _ => format!("Result{i} {}", member.get_name().ok_or("unnamed method")?),
                    };
                    let ref_qualifier = match member.get_type().and_then(|t| t.get_ref_qualifier()) {
                        Some(clang::RefQualifier::LValue) => " &",
                        Some(clang::RefQualifier::RValue) => " &&",
                        _ => "",
                    };
                    if member.is_variadic() {
                        args.push("...".into());
                    }
                    writeln!(
                        source,
                        "{}{}{}{head}({}){}{ref_qualifier}{};",
                        if member.is_inline_function() || member.is_definition() || member.get_definition().is_some() {
                            "inline "
                        } else {
                            ""
                        },
                        if member.is_static_method() { "static " } else { "" },
                        if member.is_virtual_method() { "virtual " } else { "" },
                        args.join(", "),
                        if member.is_const_method() { " const" } else { "" },
                        if is_deleted(member) { " = delete" } else { "" }
                    )?;
                }
                EntityKind::FieldDecl => {
                    writeln!(
                        source,
                        "using Field{i} = {};\nField{i} {};",
                        member.get_type().ok_or("template field has no type")?.get_display_name(),
                        member.get_name().ok_or("unnamed field")?
                    )?;
                }
                _ => {}
            }
        }

        source.push_str("};\n");
        if let Some(namespace) = &namespace {
            writeln!(source, "}}\nusing RSInspect_{alias} = {namespace}::RSInspect_{alias};")?;
        }
    }

    Ok(source)
}

pub(super) fn destructor_probe(name: &str) -> String {
    format!("RSNeedsDestructor_{:x}", Sha256::digest(name.as_bytes()))
}

fn qualify_injected_name(value: &str, name: &str, specialization: &str) -> String {
    let mut result = String::new();
    let mut rest = value;

    while let Some(index) = rest.find(name) {
        result.push_str(&rest[..index]);
        let after = &rest[index + name.len()..];
        let boundary = |c: char| !c.is_ascii_alphanumeric() && c != '_';
        let before_ok = index == 0 || rest[..index].chars().next_back().is_some_and(boundary);
        let after_ok = after.chars().next().is_none_or(boundary) && !after.trim_start().starts_with('<');
        result.push_str(if before_ok && after_ok { specialization } else { name });
        rest = after;
    }

    result.push_str(rest);
    result
}

pub fn template_bases(root: Entity<'_>, config: &Config) -> BTreeMap<String, String> {
    let mut declarations = BTreeMap::new();
    index(root, &mut declarations);
    let known = config
        .aliases
        .keys()
        .filter_map(|name| declarations.get(name)?.get_typedef_underlying_type())
        .map(|t| t.get_canonical_type().get_display_name())
        .collect::<BTreeSet<_>>();

    let mut additions = BTreeMap::new();
    for alias in config.aliases.keys() {
        let Some(entity) = probe(&declarations, alias) else {
            continue;
        };

        for child in entity.get_children() {
            if !child.get_name().is_some_and(|s| s.starts_with("RSBase")) {
                continue;
            }

            if let Some(ty) = child.get_typedef_underlying_type() {
                let ty = ty.get_canonical_type();
                let cpp = ty.get_display_name();
                if !known.contains(&cpp) && ty.get_declaration().and_then(|e| e.get_template()).is_some() {
                    let hash = format!("{:x}", Sha256::digest(cpp.as_bytes()));
                    additions.insert(format!("Base_{}", &hash[..12]), cpp);
                }
            }
        }
    }

    additions
}

pub(super) fn probe<'tu>(declarations: &BTreeMap<String, Entity<'tu>>, alias: &str) -> Option<Entity<'tu>> {
    let entity = *declarations.get(&format!("RSInspect_{alias}"))?;
    Some(
        entity
            .get_typedef_underlying_type()
            .and_then(|ty| ty.get_canonical_type().get_declaration())
            .unwrap_or(entity),
    )
}
