use clang::{Accessibility, Entity, EntityKind, Type, TypeKind};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

use crate::{Config, Result};

#[derive(Clone)]
pub struct WireType {
    pub cpp: String,
    pub rust: String,
    pub abi: String,
}

pub struct NativeType {
    pub cpp: String,
    pub size: Option<usize>,
    pub align: Option<usize>,
}

pub struct Function {
    pub name: String,
    pub parameters: Vec<(String, WireType)>,
    pub result: Option<WireType>,
    pub record_result: bool,
    pub body: String,
    pub declaration: String,
}

#[derive(Serialize)]
pub struct Coverage {
    declaration: String,
    status: &'static str,
    reason: String,
}

pub struct Model {
    pub requirements: BTreeMap<String, Vec<String>>,
    pub adapter_contracts: BTreeMap<String, String>,
    pub subscriptions: BTreeMap<String, String>,
    pub virtual_hooks: BTreeMap<String, String>,
    pub ergonomic: crate::ergonomic::Config,
    pub destruction: BTreeMap<String, (bool, bool)>,
    pub movable: BTreeMap<String, bool>,
    pub native_origins: BTreeMap<String, Vec<String>>,
    pub parameter_names: BTreeMap<String, Vec<String>>,
    pub field_names: BTreeMap<String, String>,
    pub abi_revisions: BTreeMap<String, u32>,
    pub types: BTreeMap<String, NativeType>,
    pub functions: Vec<Function>,
    pub coverage: Vec<Coverage>,
    pub constants: BTreeMap<String, (String, String)>,
    pub enum_values: BTreeMap<String, BTreeMap<String, String>>,
    pub aliases: BTreeMap<String, String>,
    native_names: BTreeMap<String, String>,
    function_overloads: BTreeMap<String, usize>,
}

pub fn extract(root: Entity<'_>, config: &Config) -> Result<Model> {
    let mut declarations = BTreeMap::new();
    index(root, &mut declarations);

    let mut model = Model {
        requirements: config
            .requirements
            .iter()
            .map(|(name, required)| (operation_id(name), required.clone()))
            .collect(),
        adapter_contracts: config
            .generated_adapters
            .iter()
            .map(|(name, contract)| (operation_id(name), contract.clone()))
            .collect(),
        virtual_hooks: BTreeMap::new(),
        subscriptions: config
            .subscriptions
            .iter()
            .map(|(subscribe, unsubscribe)| (operation_id(subscribe), operation_id(unsubscribe)))
            .chain(config.callbacks.keys().map(|name| {
                let prefix = format!("{ADAPTER_NAMESPACE}{}", identifier(name));
                (format!("{prefix}_Subscribe"), format!("{prefix}_Unsubscribe"))
            }))
            .collect(),
        ergonomic: config.ergonomic.clone(),
        destruction: BTreeMap::new(),
        movable: BTreeMap::new(),
        native_origins: BTreeMap::new(),
        parameter_names: BTreeMap::new(),
        field_names: BTreeMap::new(),
        abi_revisions: config.abi_revisions.clone(),
        types: BTreeMap::new(),
        functions: Vec::new(),
        coverage: Vec::new(),
        constants: BTreeMap::new(),
        enum_values: BTreeMap::new(),
        aliases: BTreeMap::new(),
        native_names: BTreeMap::new(),
        function_overloads: BTreeMap::new(),
    };

    for (original, adapters) in &config.adapters {
        for adapter in adapters {
            model
                .native_origins
                .entry(operation_id(adapter))
                .or_default()
                .push(original.clone());
        }
    }
    model.header_enums(root, config)?;
    for (name, probe) in &config.constant_probes {
        let entity = declarations.get(probe).ok_or_else(|| format!("constant probe {name} not found"))?;
        if let Some(size) = string_size(&declarations, probe)? {
            let mut bytes = Vec::new();
            for i in 0..size {
                let value = declarations.get(&format!("{probe}_byte_{i}")).and_then(|e| e.evaluate());
                let byte = match value {
                    Some(clang::EvaluationResult::SignedInteger(v)) => u8::try_from(v)?,
                    Some(clang::EvaluationResult::UnsignedInteger(v)) => u8::try_from(v)?,
                    _ => return Err(format!("constant {name}: Clang could not evaluate string byte {i}").into()),
                };
                bytes.push(byte);
            }
            std::ffi::CStr::from_bytes_with_nul(&bytes).map_err(|e| format!("constant {name}: {e}"))?;
            let escaped = bytes[..size - 1].iter().map(|b| format!("\\x{b:02x}")).collect::<String>();
            model.add_constant(identifier(name), ("&core::ffi::CStr".into(), format!("c\"{escaped}\"")))?;
        } else {
            model.constant(name, *entity).map_err(|e| format!("constant {name}: {e}"))?;
        }
    }
    let mut probes = BTreeMap::new();
    for alias in config.aliases.keys().chain(config.collections.keys()) {
        if let Some(ty) = declarations.get(alias).and_then(|e| e.get_typedef_underlying_type()) {
            let name = ty.get_canonical_type().get_display_name();
            model.native_names.insert(name.clone(), alias.clone());
            if let Some(probe) = probe(&declarations, alias) {
                probes.insert(name, probe);
            }
        }
    }

    let mut visited = BTreeSet::new();
    for name in config.types.iter().chain(config.aliases.keys()) {
        let entity = declarations
            .get(name)
            .ok_or_else(|| format!("type {name} was not found in the headers"))?;
        let ty = entity
            .get_typedef_underlying_type()
            .or_else(|| entity.get_type())
            .ok_or("type has no definition")?;
        let ty = ty.get_canonical_type();
        let wire = model.wire(ty).map_err(|e| format!("type {name}: {e}"))?;
        if config.aliases.contains_key(name) && wire.rust != format!("types::{name}") {
            model.aliases.insert(name.clone(), wire.rust.trim_start_matches("types::").into());
        }
        let definition = probe(&declarations, name).unwrap_or_else(|| {
            ty.get_declaration()
                .and_then(|e| e.get_definition())
                .or_else(|| ty.get_declaration())
                .unwrap_or(*entity)
        });
        model
            .class(definition, ty, config, &mut visited, &probes)
            .map_err(|e| format!("type {name}: {e}"))?;
    }

    let adapter_names = config.adapters.values().flatten().map(String::as_str).collect::<BTreeSet<_>>();
    let mut functions: BTreeMap<_, _> = config
        .functions
        .iter()
        .map(String::as_str)
        .chain(adapter_names.iter().copied())
        .map(|name| (name, BTreeMap::new()))
        .collect();
    if !functions.is_empty() {
        find_functions(root, &mut functions);
    }

    for (name, overloads) in functions {
        if overloads.is_empty() {
            return Err(format!("function {name} not found").into());
        }
        model.function_overloads.insert(name.to_owned(), overloads.len());
        for entity in overloads.values() {
            model.operation(*entity, None, config);
            if adapter_names.contains(name) && model.coverage.last().is_none_or(|c| c.status != "generated") {
                return Err(format!("adapter {name} could not be generated").into());
            }
        }
    }

    for name in &config.globals {
        let entity = declarations.get(name).ok_or_else(|| format!("global {name} not found"))?;
        model.field(*entity, None, config);
    }
    for name in config.types.iter().chain(config.aliases.keys()) {
        let Some(trait_value) = declarations.get(&destructor_probe(name)) else {
            continue;
        };
        let needs_destructor = match trait_value.evaluate() {
            Some(clang::EvaluationResult::SignedInteger(value)) => value != 0,
            Some(clang::EvaluationResult::UnsignedInteger(value)) => value != 0,
            _ => return Err(format!("could not evaluate destructor traits for {name}").into()),
        };
        if !needs_destructor {
            continue;
        }
        let entity = declarations[name];
        let ty = entity
            .get_typedef_underlying_type()
            .or_else(|| entity.get_type())
            .ok_or("type has no definition")?
            .get_canonical_type();
        let declaration = ty.get_declaration().ok_or("record has no declaration")?;
        let declaration = declaration.get_template().unwrap_or(declaration);
        if declaration.get_children().iter().any(|e| e.get_kind() == EntityKind::Destructor) {
            continue;
        }
        let wire = model.wire(ty)?;
        let id = wire.rust.trim_start_matches("types::");
        let name = format!("{id}_destroy");
        if model.functions.iter().any(|f| f.name == name)
            || !model
                .functions
                .iter()
                .any(|f| f.record_result && f.result.as_ref().is_some_and(|r| r.rust == wire.rust))
        {
            continue;
        }
        let declaration = format!(
            "{}::~{}",
            wire.cpp,
            ty.get_declaration()
                .and_then(|e| e.get_name())
                .ok_or("unnamed record")?
                .split('<')
                .next()
                .unwrap()
        );
        if let Some(reason) = config.exclusion(&declaration, &declaration) {
            model.coverage.push(Coverage {
                declaration,
                status: "excluded",
                reason: reason.clone(),
            });
            continue;
        }
        model.coverage.push(Coverage {
            declaration: declaration.clone(),
            status: "generated",
            reason: name.clone(),
        });
        model.functions.push(Function {
            name,
            parameters: vec![(
                "this_".into(),
                WireType {
                    cpp: format!("{}*", wire.cpp),
                    rust: format!("*mut {}", wire.rust),
                    abi: wire.abi.clone(),
                },
            )],
            result: None,
            record_result: false,
            body: "std::destroy_at(this_);".into(),
            declaration,
        });
    }
    for allowed in &config.unsafe_allow {
        let restricted = config
            .safety_exclusions
            .keys()
            .any(|name| allowed == name || allowed.strip_prefix(name).is_some_and(|signature| signature.starts_with(' ')));
        if !restricted
            || !model
                .coverage
                .iter()
                .any(|entry| entry.declaration == *allowed && entry.status == "generated")
        {
            return Err(format!("invalid unsafe_allow entry: {allowed}; use the exact restricted declaration from coverage and remove conflicting local exclusions").into());
        }
    }
    model.functions.sort_by(|a, b| a.name.cmp(&b.name));
    for (name, services) in &model.requirements {
        if !model.functions.iter().any(|f| &f.name == name)
            || services
                .iter()
                .any(|s| s.is_empty() || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
        {
            return Err(format!("invalid operation requirements for {name}").into());
        }
    }
    for pair in model.functions.windows(2) {
        if pair[0].name == pair[1].name {
            return Err(format!("generated name collision: {}", pair[0].name).into());
        }
    }
    for name in config.abi_revisions.keys() {
        if !model.functions.iter().any(|f| &f.name == name) {
            return Err(format!("ABI revision refers to unknown operation {name}").into());
        }
    }
    for (subscribe, unsubscribe) in &model.subscriptions {
        let find = |name: &str| {
            model
                .functions
                .iter()
                .find(|f| f.name == name)
                .ok_or_else(|| format!("subscription refers to unknown operation {name}"))
        };
        let start = find(subscribe)?;
        let stop = find(unsubscribe)?;
        let token = |ty: &WireType| matches!(ty.rust.as_str(), "u64" | "core::ffi::c_ulong") && ty.abi.contains("size=Some(8)");
        if start.record_result
            || !start.result.as_ref().is_some_and(token)
            || stop.record_result
            || stop.result.as_ref().map(|t| t.rust.as_str()) != Some("bool")
            || stop.parameters.len() != 1
            || !token(&stop.parameters[0].1)
        {
            return Err(format!("subscription {subscribe} requires a u64 token and {unsubscribe}(u64) -> bool").into());
        }
    }

    model
        .coverage
        .extend(config.unsupported_adapters.iter().map(|(declaration, reason)| Coverage {
            declaration: declaration.clone(),
            status: "unsupported",
            reason: reason.clone(),
        }));
    model.coverage.sort_by(|a, b| a.declaration.cmp(&b.declaration));
    Ok(model)
}

pub fn discover_types(root: Entity<'_>, config: &mut Config) -> Result<()> {
    fn visit(entity: Entity<'_>, headers: &[String], found: &mut BTreeSet<String>, matched: &mut BTreeSet<String>) {
        if entity.is_anonymous() || matches!(entity.get_accessibility(), Some(Accessibility::Private | Accessibility::Protected)) {
            return;
        }
        if entity.is_definition()
            && entity.get_template().is_none()
            && matches!(
                entity.get_kind(),
                EntityKind::ClassDecl | EntityKind::StructDecl | EntityKind::UnionDecl
            )
            && let Some(file) = entity.get_location().and_then(|l| l.get_file_location().file)
        {
            let path = file.get_path().to_string_lossy().replace('\\', "/");
            for header in headers {
                if path.ends_with(&format!("/{header}"))
                    && let Some(name) = qualified(entity)
                {
                    matched.insert(header.clone());
                    found.insert(name);
                }
            }
        }
        if matches!(
            entity.get_kind(),
            EntityKind::TranslationUnit | EntityKind::Namespace | EntityKind::ClassDecl | EntityKind::StructDecl | EntityKind::UnionDecl
        ) || is_linkage_spec(entity)
        {
            for child in entity.get_children() {
                visit(child, headers, found, matched);
            }
        }
    }
    let mut found = BTreeSet::new();
    let mut matched = BTreeSet::new();
    for child in root.get_children() {
        visit(child, &config.type_headers, &mut found, &mut matched);
    }
    for header in &config.type_headers {
        if !matched.contains(header) {
            return Err(format!("type header {header} contains no public record definitions").into());
        }
    }
    for name in found {
        if !config.types.contains(&name) {
            config.types.push(name);
        }
    }
    Ok(())
}

pub fn constant_probes(root: Entity<'_>, config: &mut Config) -> Result<String> {
    let mut declarations = BTreeMap::new();
    index(root, &mut declarations);
    let mut candidates = declarations;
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
            let probe = format!("S2RConstant_{}", &hash[..16]);
            source.push_str(&format!(
                "\ninline constexpr auto {probe} = ({name});\nusing {probe}_type = decltype({name});\n"
            ));
            config.constant_probes.insert(name.clone(), probe);
        }
    }
    Ok(source)
}

fn string_size(declarations: &BTreeMap<String, Entity<'_>>, probe: &str) -> Result<Option<usize>> {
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
    use std::fmt::Write;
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
        writeln!(source, "struct S2RInspect_{alias} {{")?;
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
                        "using S2RBase{i} = {};",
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
                        EntityKind::Constructor => format!("S2RInspect_{alias}"),
                        EntityKind::Destructor => format!("~S2RInspect_{alias}"),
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
            writeln!(source, "}}\nusing S2RInspect_{alias} = {namespace}::S2RInspect_{alias};")?;
        }
    }
    Ok(source)
}

fn destructor_probe(name: &str) -> String {
    format!("S2RNeedsDestructor_{:x}", Sha256::digest(name.as_bytes()))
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
            if !child.get_name().is_some_and(|s| s.starts_with("S2RBase")) {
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

fn probe<'tu>(declarations: &BTreeMap<String, Entity<'tu>>, alias: &str) -> Option<Entity<'tu>> {
    let entity = *declarations.get(&format!("S2RInspect_{alias}"))?;
    Some(
        entity
            .get_typedef_underlying_type()
            .and_then(|ty| ty.get_canonical_type().get_declaration())
            .unwrap_or(entity),
    )
}

pub(crate) fn index<'tu>(entity: Entity<'tu>, out: &mut BTreeMap<String, Entity<'tu>>) {
    for child in entity.get_children() {
        if child.is_declaration()
            && let Some(name) = qualified(child)
            && (child.is_definition() || !out.contains_key(&name))
        {
            out.insert(name, child);
        }
        if matches!(
            child.get_kind(),
            EntityKind::Namespace | EntityKind::ClassDecl | EntityKind::StructDecl | EntityKind::EnumDecl
        ) || is_linkage_spec(child)
        {
            index(child, out);
        }
    }
}

fn find_functions<'tu>(entity: Entity<'tu>, selected: &mut BTreeMap<&str, BTreeMap<String, Entity<'tu>>>) {
    for child in entity.get_children() {
        if child.get_kind() == EntityKind::FunctionDecl
            && let Some(name) = qualified(child)
            && let Some(overloads) = selected.get_mut(name.as_str())
        {
            let signature = child
                .get_type()
                .map(|t| t.get_canonical_type().get_display_name())
                .unwrap_or_default();
            if child.is_definition() || !overloads.contains_key(&signature) {
                overloads.insert(signature, child);
            }
        }
        if child.get_kind() == EntityKind::Namespace || is_linkage_spec(child) {
            find_functions(child, selected);
        }
    }
}

fn is_linkage_spec(entity: Entity<'_>) -> bool {
    match entity.get_kind() {
        EntityKind::LinkageSpec => true,
        // Older libclang exposes extern language blocks as UnexposedDecl.
        EntityKind::UnexposedDecl => entity.get_range().is_some_and(|range| {
            let start = range.get_start().get_spelling_location();
            let Some(file) = start.file else { return false };
            let first = clang::source::SourceRange::new(file.get_offset_location(start.offset), file.get_offset_location(start.offset + 1));
            if first.tokenize().first().is_some_and(|token| token.get_spelling() == "extern") {
                return true;
            }
            // A macro can supply the language linkage, as in Steam's S_API.
            let declaration = entity.get_pretty_printer().print();
            declaration.starts_with("extern \"C\"") || declaration.starts_with("extern \"C++\"")
        }),
        _ => false,
    }
}

pub(crate) fn qualified(entity: Entity<'_>) -> Option<String> {
    let name = entity.get_name()?;
    if name.is_empty() {
        return None;
    }
    let mut parent = entity.get_semantic_parent()?;
    while is_linkage_spec(parent)
        || (parent.get_kind() == EntityKind::EnumDecl && (parent.is_anonymous() || parent.get_name().is_none_or(|name| name.is_empty())))
    {
        parent = parent.get_semantic_parent()?;
    }
    if matches!(
        parent.get_kind(),
        EntityKind::Namespace
            | EntityKind::ClassDecl
            | EntityKind::StructDecl
            | EntityKind::EnumDecl
            | EntityKind::ClassTemplate
            | EntityKind::ClassTemplatePartialSpecialization
    ) {
        Some(format!("{}::{name}", qualified(parent)?))
    } else {
        Some(name)
    }
}

fn constant_name(entity: Entity<'_>) -> Option<String> {
    let name = qualified(entity)?;
    let mut parent = entity.get_semantic_parent();
    while let Some(owner) = parent {
        if matches!(owner.get_kind(), EntityKind::ClassDecl | EntityKind::StructDecl) && owner.get_template().is_some() {
            let prefix = qualified(owner)?;
            let concrete = owner
                .get_type()?
                .get_canonical_type()
                .get_display_name()
                .replace('*', " ptr ")
                .replace('&', " ref ");
            return Some(name.replacen(&prefix, &concrete, 1));
        }
        parent = owner.get_semantic_parent();
    }
    Some(name)
}

fn is_deleted(entity: Entity<'_>) -> bool {
    entity.get_range().is_some_and(|range| {
        let tokens = range.tokenize();
        tokens
            .windows(2)
            .any(|pair| pair[0].get_spelling() == "=" && pair[1].get_spelling() == "delete")
    })
}

pub const ADAPTER_NAMESPACE: &str = "source2rust::sdk_adapters::";

fn operation_id(name: &str) -> String {
    match name.strip_prefix(ADAPTER_NAMESPACE) {
        Some(local) => format!("{ADAPTER_NAMESPACE}{}", identifier(local)),
        None => identifier(name),
    }
}

pub fn identifier(value: &str) -> String {
    let mut result = String::new();
    for c in value.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            result.push(c);
        } else if !result.ends_with('_') {
            result.push('_');
        }
    }
    let result = result.trim_matches('_');
    if result.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        format!("T_{result}")
    } else {
        result.to_owned()
    }
}

impl Model {
    pub fn public_api(&self, raw: &crate::ergonomic::RawNames) -> BTreeMap<String, String> {
        let mut api = BTreeMap::new();
        for function in &self.functions {
            let mut parameters = vec!["&crate::Sdk".to_owned()];
            parameters.extend(function.parameters.iter().map(|(_, ty)| ty.rust.clone()));
            let mut result = "()";
            if let Some(ty) = &function.result {
                if function.record_result {
                    parameters.push(format!("*mut {}", ty.rust));
                } else {
                    result = &ty.rust;
                }
            }
            api.insert(
                format!("fn {}", raw[&function.name].path),
                format!("({}) -> {result}", parameters.join(", ")),
            );
        }
        for (name, ty) in &self.types {
            api.insert(
                format!("type {name}"),
                format!("{}; size={:?}; align={:?}", ty.cpp, ty.size, ty.align),
            );
        }
        for (name, (ty, value)) in &self.constants {
            api.insert(format!("const {name}"), format!("{ty} = {value}"));
        }
        for (name, target) in &self.aliases {
            api.insert(format!("alias {name}"), target.clone());
        }
        api
    }

    fn header_enums(&mut self, parent: Entity<'_>, config: &Config) -> Result<()> {
        for entity in parent.get_children() {
            if matches!(entity.get_accessibility(), Some(Accessibility::Private | Accessibility::Protected)) {
                continue;
            }
            let selected = entity.get_location().and_then(|l| l.get_file_location().file).is_some_and(|file| {
                let path = file.get_path().to_string_lossy().replace('\\', "/");
                config.enum_headers.iter().any(|header| path.ends_with(&format!("/{header}")))
            });
            if selected && entity.get_kind() == EntityKind::EnumDecl && entity.is_definition() {
                self.wire(entity.get_type().ok_or("enum has no type")?)?;
            }
            if matches!(
                entity.get_kind(),
                EntityKind::Namespace | EntityKind::ClassDecl | EntityKind::StructDecl
            ) || is_linkage_spec(entity)
            {
                self.header_enums(entity, config)?;
            }
        }
        Ok(())
    }

    fn constant(&mut self, name: &str, entity: Entity<'_>) -> Result<()> {
        use clang::EvaluationResult;
        let ty = entity.get_type().ok_or("constant has no type")?.get_canonical_type();
        let evaluation = entity.evaluate().ok_or("Clang could not evaluate the constant")?;
        let integer = matches!(
            ty.get_kind(),
            TypeKind::CharS
                | TypeKind::CharU
                | TypeKind::SChar
                | TypeKind::UChar
                | TypeKind::Short
                | TypeKind::UShort
                | TypeKind::Int
                | TypeKind::UInt
                | TypeKind::Long
                | TypeKind::ULong
                | TypeKind::LongLong
                | TypeKind::ULongLong
                | TypeKind::Enum
        );
        let (rust, literal) = match evaluation {
            EvaluationResult::UnsignedInteger(value) if ty.get_kind() == TypeKind::Bool => ("bool".into(), (value != 0).to_string()),
            EvaluationResult::SignedInteger(value) if ty.get_kind() == TypeKind::Bool => ("bool".into(), (value != 0).to_string()),
            EvaluationResult::SignedInteger(value) if integer => (self.wire(ty)?.rust, value.to_string()),
            EvaluationResult::UnsignedInteger(value) if integer => (self.wire(ty)?.rust, value.to_string()),
            EvaluationResult::Float(value) if ty.get_kind() == TypeKind::Float => {
                ("f32".into(), format!("f32::from_bits({})", (value as f32).to_bits()))
            }
            EvaluationResult::Float(value) if ty.get_kind() == TypeKind::Double => {
                ("f64".into(), format!("f64::from_bits({})", value.to_bits()))
            }
            _ => {
                return Err(
                    "only integer, bool, f32/f64 and narrow string constants are supported; use a native getter for other values".into(),
                );
            }
        };
        self.add_constant(identifier(name), (rust, literal))
    }

    fn add_constant(&mut self, name: String, value: (String, String)) -> Result<()> {
        use std::collections::btree_map::Entry;
        match self.constants.entry(name) {
            Entry::Vacant(entry) => {
                entry.insert(value);
            }
            Entry::Occupied(entry) if entry.get() != &value => {
                return Err(format!("constant name collision: {}", entry.key()).into());
            }
            Entry::Occupied(_) => {}
        }
        Ok(())
    }

    fn wire(&mut self, ty: Type<'_>) -> Result<WireType> {
        let ty = ty.get_canonical_type();
        public_type(ty, 0)?;
        if ty.is_volatile_qualified() {
            return Err("volatile type requires a dedicated adapter".into());
        }
        let cpp = ty.get_display_name();
        if cpp.contains("__va_list_tag") {
            return Err("compiler va_list arguments require a native variadic adapter".into());
        }
        let rust = match ty.get_kind() {
            TypeKind::Void => "core::ffi::c_void".into(),
            TypeKind::Bool => "bool".into(),
            TypeKind::CharS | TypeKind::CharU => "core::ffi::c_char".into(),
            TypeKind::SChar => "i8".into(),
            TypeKind::UChar => "u8".into(),
            TypeKind::WChar => match ty.get_sizeof()? {
                2 => "u16".into(),
                4 => "i32".into(),
                _ => return Err("unsupported wchar_t ABI".into()),
            },
            TypeKind::Short => "i16".into(),
            TypeKind::UShort => "u16".into(),
            TypeKind::Int => "i32".into(),
            TypeKind::UInt => "u32".into(),
            TypeKind::Long => "core::ffi::c_long".into(),
            TypeKind::ULong => "core::ffi::c_ulong".into(),
            TypeKind::LongLong => "i64".into(),
            TypeKind::ULongLong => "u64".into(),
            TypeKind::Float => "f32".into(),
            TypeKind::Double => "f64".into(),
            TypeKind::Pointer => {
                let pointee = ty.get_pointee_type().ok_or("pointer without pointee")?;
                if pointee.get_kind() == TypeKind::FunctionPrototype {
                    if pointee.is_variadic() {
                        return Err("variadic callback requires an adapter".into());
                    }
                    let supported = |t: Type<'_>| {
                        !matches!(
                            t.get_canonical_type().get_kind(),
                            TypeKind::Record | TypeKind::LValueReference | TypeKind::RValueReference
                        )
                    };
                    let result = pointee.get_result_type().ok_or("callback has no result")?;
                    let arguments = pointee.get_argument_types().ok_or("callback has no prototype")?;
                    if !supported(result) || !arguments.iter().all(|t| supported(*t)) {
                        return Err("callback with C++ values or references requires an adapter".into());
                    }
                    let args = arguments
                        .into_iter()
                        .map(|t| self.wire(t).map(|w| w.rust))
                        .collect::<Result<Vec<_>>>()?;
                    let result = if result.get_kind() == TypeKind::Void {
                        "()".into()
                    } else {
                        self.wire(result)?.rust
                    };
                    let abi = match pointee.get_calling_convention() {
                        Some(clang::CallingConvention::Cdecl) => "C",
                        Some(clang::CallingConvention::Win64) => "win64",
                        Some(clang::CallingConvention::SysV64) => "sysv64",
                        _ => return Err("unsupported callback calling convention".into()),
                    };
                    return Ok(WireType {
                        cpp,
                        rust: format!("Option<unsafe extern \"{abi}\" fn({}) -> {result}>", args.join(", ")),
                        abi: type_abi(ty)?,
                    });
                }
                let inner = self.wire(pointee)?;
                format!("*{} {}", if pointee.is_const_qualified() { "const" } else { "mut" }, inner.rust)
            }
            TypeKind::LValueReference | TypeKind::RValueReference => {
                let pointee = ty.get_pointee_type().ok_or("reference without pointee")?;
                let inner = self.wire(pointee)?;
                return Ok(WireType {
                    cpp: format!("std::add_pointer_t<{}>", pointee.get_display_name()),
                    rust: format!("*{} {}", if pointee.is_const_qualified() { "const" } else { "mut" }, inner.rust),
                    abi: type_abi(ty)?,
                });
            }
            TypeKind::Enum => {
                let entity = ty.get_declaration().ok_or("enum without declaration")?;
                let underlying = self.wire(entity.get_enum_underlying_type().ok_or("enum without underlying type")?)?;
                for constant in entity.get_children() {
                    if let Some((signed, unsigned)) = constant.get_enum_constant_value() {
                        let native = constant_name(constant).ok_or("anonymous enum constant")?;
                        let name = identifier(&native);
                        let value = if underlying.rust.starts_with('u') || underlying.rust.contains("c_ulong") {
                            unsigned as i128
                        } else {
                            signed as i128
                        };
                        self.add_constant(name.clone(), (underlying.rust.clone(), value.to_string()))?;
                        if !entity.is_anonymous()
                            && entity.get_name().is_some_and(|name| !name.is_empty())
                            && let Some((owner, member)) = native.rsplit_once("::")
                        {
                            self.enum_values.entry(owner.into()).or_default().insert(member.into(), name);
                        }
                    }
                }
                return Ok(WireType {
                    abi: type_abi(ty)?,
                    ..underlying
                });
            }
            TypeKind::Record => {
                let name = cpp.strip_prefix("const ").unwrap_or(&cpp).to_owned();
                if name.contains("(anonymous") || name.contains("(unnamed") {
                    return Err("anonymous record".into());
                }
                let mut id = self.native_names.get(&name).cloned().unwrap_or_else(|| identifier(&name));
                if name.contains('<') && !self.native_names.contains_key(&name) {
                    let hash = format!("{:x}", Sha256::digest(name.as_bytes()));
                    id.truncate(112);
                    id = format!("{id}_{}", &hash[..8]);
                }
                if let Some(existing) = self.types.get(&id) {
                    if existing.cpp != name {
                        return Err(format!("type name collision: {id}").into());
                    }
                } else {
                    self.types.insert(
                        id.clone(),
                        NativeType {
                            cpp: name,
                            size: ty.get_sizeof().ok(),
                            align: ty.get_alignof().ok(),
                        },
                    );
                }
                format!("types::{id}")
            }
            TypeKind::ConstantArray => {
                let element = self.wire(ty.get_element_type().ok_or("array has no element type")?)?;
                format!("[{}; {}]", element.rust, ty.get_size().ok_or("array has no size")?)
            }
            other => return Err(format!("unsupported type {cpp} ({other:?})").into()),
        };
        Ok(WireType {
            cpp,
            rust,
            abi: type_abi(ty)?,
        })
    }

    fn class<'tu>(
        &mut self,
        entity: Entity<'tu>,
        ty: Type<'tu>,
        config: &Config,
        visited: &mut BTreeSet<String>,
        probes: &BTreeMap<String, Entity<'tu>>,
    ) -> Result<()> {
        let name = ty.get_display_name();
        if !visited.insert(name.clone()) {
            return Ok(());
        }
        if let Some(template) = ty.get_declaration().and_then(|e| e.get_template()) {
            for child in template.get_children() {
                if matches!(
                    child.get_kind(),
                    EntityKind::FunctionTemplate | EntityKind::ConversionFunction | EntityKind::VarDecl | EntityKind::EnumDecl
                ) && !matches!(child.get_accessibility(), Some(Accessibility::Private | Accessibility::Protected))
                {
                    self.unsupported(
                        format!("{name}::{}", child.get_display_name().unwrap_or_default()),
                        &format!("{name}::{}", child.get_name().unwrap_or_default()),
                        if child.get_kind() == EntityKind::FunctionTemplate {
                            "function template requires a concrete specialization"
                        } else {
                            "this template member requires a concrete adapter"
                        }
                        .into(),
                        config,
                    );
                }
            }
        }
        let entity = probes.get(&name).copied().unwrap_or(entity);
        for child in entity.get_children() {
            if matches!(child.get_accessibility(), Some(Accessibility::Private | Accessibility::Protected)) {
                continue;
            }
            match child.get_kind() {
                EntityKind::Method | EntityKind::Constructor | EntityKind::Destructor | EntityKind::ConversionFunction => {
                    self.operation(child, Some(ty), config)
                }
                EntityKind::FieldDecl | EntityKind::VarDecl => self.field(child, Some(ty), config),
                EntityKind::BaseSpecifier | EntityKind::TypeAliasDecl
                    if child.get_kind() == EntityKind::BaseSpecifier || child.get_name().is_some_and(|n| n.starts_with("S2RBase")) =>
                {
                    let base = child
                        .get_typedef_underlying_type()
                        .or_else(|| child.get_type())
                        .ok_or("base without type")?
                        .get_canonical_type();
                    let from = self.wire(ty)?;
                    let to = self.wire(base)?;
                    for is_const in [false, true] {
                        let qualifier = if is_const { "const " } else { "" };
                        let rust_ptr = if is_const { "const" } else { "mut" };
                        let name = format!(
                            "{}_as_{}{}",
                            from.rust.trim_start_matches("types::"),
                            to.rust.trim_start_matches("types::"),
                            if is_const { "_const" } else { "" }
                        );
                        self.functions.push(Function {
                            name,
                            parameters: vec![(
                                "this_".into(),
                                WireType {
                                    cpp: format!("{qualifier}{}*", from.cpp),
                                    rust: format!("*{rust_ptr} {}", from.rust),
                                    abi: format!("base-pointer<{}>", from.cpp),
                                },
                            )],
                            result: Some(WireType {
                                cpp: format!("{qualifier}{}*", to.cpp),
                                rust: format!("*{rust_ptr} {}", to.rust),
                                abi: format!("base-pointer<{}>", to.cpp),
                            }),
                            record_result: false,
                            body: format!("*result = static_cast<{qualifier}{}*>(this_);", to.cpp),
                            declaration: format!("{} -> {}", from.cpp, to.cpp),
                        });
                    }
                    if let Some(declaration) = base.get_declaration() {
                        self.class(declaration, base, config, visited, probes)?;
                    }
                }
                EntityKind::FunctionTemplate => self.unsupported(
                    format!("{name}::{}", child.get_display_name().unwrap_or_default()),
                    &format!("{name}::{}", child.get_name().unwrap_or_default()),
                    "function template requires a concrete specialization".into(),
                    config,
                ),
                EntityKind::EnumDecl => {
                    self.wire(child.get_type().ok_or("enum has no type")?)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn operation(&mut self, entity: Entity<'_>, owner: Option<Type<'_>>, config: &Config) {
        let (key, symbol) = operation_symbol(entity, owner);
        let Some(ty) = entity.get_type() else {
            self.unsupported(symbol, &key, "function has no type".into(), config);
            return;
        };
        let declaration = format!("{symbol} {}", ty.get_display_name());
        if let Some(reason) = config.exclusion(&key, &declaration) {
            self.coverage.push(Coverage {
                declaration,
                status: "excluded",
                reason: reason.clone(),
            });
            return;
        }
        match self.make_operation(entity, owner, &declaration, config.linked.contains(&key)) {
            Ok(function) => {
                if config.virtual_hooks && entity.get_kind() == EntityKind::Method && entity.is_virtual_method() {
                    let declaration = function
                        .body
                        .split_once("auto method = ")
                        .and_then(|(_, tail)| tail.split_once(';'))
                        .map(|(cast, _)| cast);
                    let compatible = !function.record_result
                        && function
                            .result
                            .as_ref()
                            .is_none_or(|t| !t.rust.contains("extern ") && !t.rust.starts_with('['))
                        && function.parameters.len() <= 16
                        && entity
                            .get_arguments()
                            .unwrap_or_default()
                            .iter()
                            .all(|a| a.get_type().is_some_and(|t| t.get_canonical_type().get_kind() != TypeKind::Record))
                        && function
                            .parameters
                            .iter()
                            .all(|(_, t)| !t.rust.contains("extern ") && !t.rust.starts_with('['));
                    if let Some(cast) = declaration.filter(|_| compatible) {
                        let slot = format!("{}_virtual_index", function.name);
                        let abi = format!(
                            "virtual-index-u32;parameters={:?};result={:?};revision={}",
                            function.parameters.iter().map(|(_, t)| (&t.cpp, &t.abi)).collect::<Vec<_>>(),
                            function.result.as_ref().map(|t| (&t.cpp, &t.abi)),
                            config.abi_revisions.get(&function.name).copied().unwrap_or(0),
                        );
                        self.virtual_hooks.insert(function.name.clone(), slot.clone());
                        self.functions.push(Function {
                            name: slot,
                            parameters: Vec::new(),
                            result: Some(WireType { cpp: "unsigned int".into(), rust: "u32".into(), abi }),
                            record_result: false,
                            // Erase argument types before KHook's unqualified template calls:
                            // ADL would instantiate incomplete CNetMessagePB<T> argument types.
                            // The pointer retains its declaring class and is never invoked.
                            body: format!("auto method = {cast};\n#ifdef _WIN32\n*result = static_cast<unsigned int>(KHook::GetVtableIndex(reinterpret_cast<void ({}::*)()>(method)));\n#else\n*result = static_cast<unsigned int>(KHook::GetVtableIndex(method));\n#endif", owner.unwrap().get_display_name()),
                            declaration: format!("{} virtual slot", function.declaration),
                        });
                    }
                }
                let origins = self
                    .native_origins
                    .get(&operation_id(&key))
                    .cloned()
                    .unwrap_or_else(|| vec![key.clone()]);
                self.native_origins.entry(function.name.clone()).or_insert(origins);
                let mut names = entity
                    .get_arguments()
                    .unwrap_or_default()
                    .iter()
                    .enumerate()
                    .map(|(i, argument)| {
                        argument
                            .get_name()
                            .filter(|name| !name.is_empty())
                            .unwrap_or_else(|| format!("arg{i}"))
                    })
                    .collect::<Vec<_>>();
                if function.parameters.first().is_some_and(|(name, _)| name == "this_") {
                    names.insert(0, "this_".into());
                }
                self.parameter_names.insert(function.name.clone(), names);
                self.coverage.push(Coverage {
                    declaration,
                    status: "generated",
                    reason: function.name.clone(),
                });
                self.functions.push(function);
            }
            Err(error) => self.unsupported(declaration, &key, error.to_string(), config),
        }
    }

    fn unsupported(&mut self, declaration: String, key: &str, reason: String, config: &Config) {
        let (status, reason) = if let Some(adapters) = config.adapters.get(key).filter(|names| !names.is_empty()) {
            ("adapted", adapters.join(", "))
        } else {
            ("unsupported", config.unavailable.get(key).cloned().unwrap_or(reason))
        };
        self.coverage.push(Coverage {
            declaration,
            status,
            reason,
        });
    }

    fn make_operation(&mut self, entity: Entity<'_>, owner: Option<Type<'_>>, declaration: &str, linked: bool) -> Result<Function> {
        if is_deleted(entity) {
            return Err("deleted C++ function".into());
        }
        if entity.is_variadic() {
            return Err("variadic function requires a typed adapter".into());
        }
        if !linked
            && !entity.is_virtual_method()
            && !entity.is_inline_function()
            && !entity.is_definition()
            && entity.get_definition().is_none()
        {
            return Err("out-of-line implementation must be explicitly linked before exposing this declaration".into());
        }
        let kind = entity.get_kind();
        let cpp_name = entity.get_name().ok_or("unnamed function")?;
        if kind == EntityKind::Constructor && owner.and_then(|t| t.get_declaration()).is_some_and(|e| e.is_abstract_record()) {
            return Err("abstract class cannot be constructed".into());
        }
        let mut parameters = Vec::new();
        let is_method = owner.is_some() && !entity.is_static_method() && kind != EntityKind::Constructor;
        if is_method {
            let wire = self.wire(owner.unwrap())?;
            parameters.push((
                "this_".into(),
                WireType {
                    cpp: format!("{}{}*", if entity.is_const_method() { "const " } else { "" }, wire.cpp),
                    rust: format!("*{} {}", if entity.is_const_method() { "const" } else { "mut" }, wire.rust),
                    abi: if kind == EntityKind::Destructor {
                        wire.abi.clone()
                    } else {
                        format!("receiver<{}>", wire.cpp)
                    },
                },
            ));
        }

        let mut call_args = Vec::new();
        let mut original_args = Vec::new();
        let mut value_guards = String::new();
        for (i, argument) in entity.get_arguments().unwrap_or_default().into_iter().enumerate() {
            let ty = parameter_type(entity, i, argument)?;
            let name = format!("arg{i}");
            let mut wire = self.wire(ty)?;
            original_args.push(ty.get_display_name());
            call_args.push(match ty.get_kind() {
                TypeKind::Record => {
                    value_guards.push_str(&format!(
                        "static_assert(std::is_nothrow_destructible_v<{}>, \"by-value arguments require nonthrowing destructors\");\n",
                        wire.cpp
                    ));
                    wire.cpp = format!("std::add_pointer_t<std::add_const_t<{}>>", wire.cpp);
                    wire.rust = format!("*const {}", wire.rust);
                    format!("*{name}")
                }
                TypeKind::LValueReference => format!("*{name}"),
                TypeKind::RValueReference => format!("std::move(*{name})"),
                TypeKind::Enum => format!("static_cast<{}>({name})", ty.get_display_name()),
                _ => name.clone(),
            });
            parameters.push((name, wire));
        }

        if matches!(kind, EntityKind::Constructor | EntityKind::Destructor) {
            if kind == EntityKind::Constructor {
                require_layout(owner.ok_or("constructor without class")?)?;
            }
            let owner = self.wire(owner.ok_or("special member without class")?)?;
            let base_name = owner.rust.trim_start_matches("types::");
            let hash = format!("{:x}", Sha256::digest(original_args.join(",").as_bytes()));
            let (name, result, record_result, body) = if kind == EntityKind::Constructor {
                (
                    format!("{base_name}_construct_{}", &hash[..8]),
                    Some(owner.clone()),
                    true,
                    format!("::new (static_cast<void*>(result)) {}({});", owner.cpp, call_args.join(", ")),
                )
            } else {
                (format!("{base_name}_destroy"), None, false, "std::destroy_at(this_);".into())
            };
            return Ok(Function {
                name,
                parameters,
                result,
                record_result,
                body: format!("{value_guards}{body}"),
                declaration: declaration.into(),
            });
        }

        let result_ty = entity.get_result_type().ok_or("function has no result type")?.get_canonical_type();
        let record_result = result_ty.get_kind() == TypeKind::Record;
        if record_result {
            require_layout(result_ty)?;
        }
        let result = if result_ty.get_kind() == TypeKind::Void {
            None
        } else {
            Some(self.wire(result_ty)?)
        };
        let function_name = if let Some(owner) = owner {
            format!("{}::{cpp_name}", owner.get_display_name())
        } else {
            qualified(entity).ok_or("unnamed function")?
        };

        let ref_qualifier = match entity.get_type().and_then(|t| t.get_ref_qualifier()) {
            Some(clang::RefQualifier::LValue) => " &",
            Some(clang::RefQualifier::RValue) => return Err("rvalue-qualified method requires a consuming adapter".into()),
            _ => "",
        };
        let function_type = entity.get_type().ok_or("function has no type")?.get_display_name();
        let restrict = if function_type.rsplit_once(')').is_some_and(|(_, tail)| tail.contains("__restrict")) {
            " __restrict"
        } else {
            ""
        };

        let cast = if is_method {
            format!(
                "{} ({}::*)({}){}{restrict}{ref_qualifier}",
                result_ty.get_display_name(),
                owner.unwrap().get_display_name(),
                original_args.join(", "),
                if entity.is_const_method() { " const" } else { "" }
            )
        } else {
            format!("{} (*)({})", result_ty.get_display_name(), original_args.join(", "))
        };

        let call = if is_method {
            format!("(this_->*method)({})", call_args.join(", "))
        } else {
            format!("method({})", call_args.join(", "))
        };
        let body = format!(
            "{value_guards}auto method = static_cast<{cast}>(&{function_name});\n{}",
            match result_ty.get_kind() {
                TypeKind::Void => format!("{call};"),
                TypeKind::Record => format!("::new (static_cast<void*>(result)) {}({call});", result_ty.get_display_name()),
                TypeKind::LValueReference => format!("*result = std::addressof({call});"),
                TypeKind::RValueReference => return Err("rvalue-reference result requires a lifetime adapter".into()),
                TypeKind::Enum => format!("*result = static_cast<{}>({call});", result.as_ref().unwrap().cpp),
                _ => format!("*result = {call};"),
            }
        );

        let overloads = if owner.is_none() {
            self.function_overloads.get(&function_name).copied().unwrap_or(0)
        } else {
            entity
                .get_semantic_parent()
                .map(|parent| {
                    parent
                        .get_children()
                        .into_iter()
                        .filter(|c| c.get_name().as_deref() == Some(&cpp_name))
                        .count()
                })
                .unwrap_or(0)
        };

        let member_name = match cpp_name.as_str() {
            "operator[]" => "index",
            "operator=" => "assign",
            "operator+=" => "add_assign",
            "operator-=" => "sub_assign",
            "operator*=" => "mul_assign",
            "operator/=" => "div_assign",
            "operator==" => "equals",
            "operator!=" => "not_equals",
            "operator<" => "less",
            "operator>" => "greater",
            "operator<=" => "less_equal",
            "operator>=" => "greater_equal",
            "operator+" => "add",
            "operator-" => "sub",
            "operator*" => "mul",
            "operator/" => "div",
            "operator!" => "not",
            _ => &cpp_name,
        };
        let mut name = if let Some(owner) = owner {
            format!(
                "{}_{}",
                self.wire(owner)?.rust.trim_start_matches("types::"),
                identifier(member_name)
            )
        } else {
            operation_id(&function_name)
        };
        if overloads > 1 {
            let signature = format!(
                "{}|{}|{}|{ref_qualifier}",
                original_args.join(","),
                entity.is_const_method(),
                entity.is_static_method()
            );
            name.push_str(&format!("_{:x}", Sha256::digest(signature.as_bytes()))[..9]);
        }
        Ok(Function {
            name,
            parameters,
            result,
            record_result,
            body,
            declaration: declaration.into(),
        })
    }

    fn field(&mut self, entity: Entity<'_>, owner: Option<Type<'_>>, config: &Config) {
        let name = entity.get_name().unwrap_or_default();
        let (key, declaration) = operation_symbol(entity, owner);
        let exclusion = config
            .exclusion(&key, &declaration)
            .or_else(|| if owner.is_none() { config.exclude.get(&name) } else { None });
        if let Some(reason) = exclusion {
            self.coverage.push(Coverage {
                declaration,
                status: "excluded",
                reason: reason.clone(),
            });
            return;
        }
        match self.make_field(entity, owner, &name, &declaration) {
            Ok(functions) => {
                self.coverage.push(Coverage {
                    declaration,
                    status: "generated",
                    reason: functions.iter().map(|f| f.name.as_str()).collect::<Vec<_>>().join(", "),
                });
                self.functions.extend(functions);
            }
            Err(error) => self.coverage.push(Coverage {
                declaration,
                status: "unsupported",
                reason: error.to_string(),
            }),
        }
    }

    fn make_field(&mut self, entity: Entity<'_>, owner: Option<Type<'_>>, field: &str, declaration: &str) -> Result<Vec<Function>> {
        let ty = entity.get_type().ok_or("field has no type")?.get_canonical_type();
        let wire = match self.wire(ty) {
            Ok(wire) => wire,
            Err(error) if matches!(ty.get_kind(), TypeKind::Record | TypeKind::ConstantArray) && owner.is_some() => {
                require_layout(ty).map_err(|_| error)?;
                let owner = self.wire(owner.unwrap())?;
                let name = format!("{}_{}_type", owner.rust.trim_start_matches("types::"), identifier(field));
                let cpp = format!("std::remove_reference_t<decltype(std::declval<{}>().{field})>", owner.cpp);
                self.types.insert(
                    name.clone(),
                    NativeType {
                        cpp: cpp.clone(),
                        size: ty.get_sizeof().ok(),
                        align: ty.get_alignof().ok(),
                    },
                );
                WireType {
                    cpp,
                    rust: format!("types::{name}"),
                    abi: type_abi(ty)?,
                }
            }
            Err(error) => return Err(error),
        };
        let mut parameters = Vec::new();
        let mut access = qualified(entity).unwrap_or_else(|| field.to_owned());
        let mut id = identifier(&access);
        if let Some(owner) = owner {
            let owner = self.wire(owner)?;
            id = format!("{}_{}", owner.rust.trim_start_matches("types::"), identifier(field));
            if entity.get_kind() == EntityKind::FieldDecl {
                parameters.push((
                    "this_".into(),
                    WireType {
                        cpp: format!("{}*", owner.cpp),
                        rust: format!("*mut {}", owner.rust),
                        abi: format!("receiver<{}>", owner.cpp),
                    },
                ));
                access = format!("this_->{field}");
            } else {
                access = format!("{}::{field}", owner.cpp);
            }
        }
        let record = matches!(ty.get_kind(), TypeKind::Record | TypeKind::ConstantArray);
        let result = if record {
            WireType {
                cpp: format!("std::add_pointer_t<{}>", wire.cpp),
                rust: format!("*{} {}", if ty.is_const_qualified() { "const" } else { "mut" }, wire.rust),
                abi: wire.abi.clone(),
            }
        } else {
            wire.clone()
        };
        let body = if record {
            format!("*result = std::addressof({access});")
        } else if ty.get_kind() == TypeKind::Enum {
            format!("*result = static_cast<{}>({access});", wire.cpp)
        } else {
            format!("*result = {access};")
        };
        let mut getter_parameters = parameters.clone();
        if !record && let Some((_, this)) = getter_parameters.first_mut() {
            this.cpp = format!("const {}", this.cpp);
            this.rust = this.rust.replacen("*mut ", "*const ", 1);
        }
        let mut functions = vec![Function {
            name: format!("{id}_get"),
            parameters: getter_parameters,
            result: Some(result),
            record_result: false,
            body: body.clone(),
            declaration: declaration.into(),
        }];
        if record && !parameters.is_empty() {
            let mut const_parameters = parameters.clone();
            const_parameters[0].1.cpp = format!("const {}", const_parameters[0].1.cpp);
            const_parameters[0].1.rust = const_parameters[0].1.rust.replacen("*mut ", "*const ", 1);
            let result = WireType {
                cpp: format!("std::add_pointer_t<std::add_const_t<{}>>", wire.cpp),
                rust: format!("*const {}", wire.rust),
                abi: wire.abi.clone(),
            };
            functions.push(Function {
                name: format!("{id}_get_const"),
                parameters: const_parameters,
                result: Some(result),
                record_result: false,
                body,
                declaration: declaration.into(),
            });
        }
        if !record && !ty.is_const_qualified() {
            let value = if ty.get_kind() == TypeKind::Enum {
                format!("static_cast<{}>(value)", ty.get_display_name())
            } else {
                "value".into()
            };
            parameters.push(("value".into(), wire));
            functions.push(Function {
                name: format!("{id}_set"),
                parameters,
                result: None,
                record_result: false,
                body: format!("{access} = {value};"),
                declaration: declaration.into(),
            });
        }
        if owner.is_some()
            && let Some(name) = ergonomic_field_name(field, entity.get_type().unwrap())
        {
            self.field_names.insert(declaration.into(), name);
        }
        Ok(functions)
    }
}

fn ergonomic_field_name(field: &str, original: Type<'_>) -> Option<String> {
    let member = field.strip_prefix("m_").filter(|name| !name.is_empty())?;
    let mut ty = original.get_canonical_type();
    while let Some(element) = ty.get_element_type() {
        ty = element.get_canonical_type();
    }
    let kind = ty.get_kind();
    let integer = matches!(
        kind,
        TypeKind::CharS
            | TypeKind::CharU
            | TypeKind::SChar
            | TypeKind::UChar
            | TypeKind::Short
            | TypeKind::UShort
            | TypeKind::Int
            | TypeKind::UInt
            | TypeKind::Long
            | TypeKind::ULong
            | TypeKind::LongLong
            | TypeKind::ULongLong
    );
    let named = |name: &str| {
        [original.get_display_name(), ty.get_display_name()].iter().any(|cpp| {
            let cpp = cpp.trim_start_matches("const ");
            cpp == name || cpp.strip_prefix(name).is_some_and(|tail| tail.starts_with('<'))
        })
    };
    let handle = [original.get_display_name(), ty.get_display_name()].iter().any(|cpp| {
        let cpp = cpp
            .trim_start_matches("const ")
            .split('<')
            .next()
            .unwrap()
            .rsplit("::")
            .next()
            .unwrap();
        cpp.ends_with("Handle")
            || cpp.ends_with("Handle_t")
            || cpp
                .strip_prefix('H')
                .is_some_and(|tail| tail.as_bytes().first().is_some_and(u8::is_ascii_uppercase))
    });
    let character = |ty: Type<'_>| matches!(ty.get_canonical_type().get_kind(), TypeKind::CharS | TypeKind::CharU);
    let string = named("CUtlString") || character(ty) || ty.get_pointee_type().is_some_and(character);
    let vector = ["Vector", "Vector2D", "Vector4D", "VectorAligned", "CUtlVector"]
        .iter()
        .any(|name| named(name));
    let pointer = kind == TypeKind::Pointer;
    let float = matches!(kind, TypeKind::Float | TypeKind::Double);
    let prefixes = [
        ("psz", pointer && string),
        (
            "pp",
            pointer && ty.get_pointee_type().is_some_and(|ty| ty.get_kind() == TypeKind::Pointer),
        ),
        ("p", pointer),
        ("h", handle),
        ("b", kind == TypeKind::Bool),
        ("fl", float),
        ("f", float),
        ("e", kind == TypeKind::Enum),
        ("sz", string),
        ("s", string),
        ("ull", integer),
        ("ul", integer),
        ("un", integer),
        ("n", integer),
        ("i", integer),
        ("u", integer),
        ("vec", vector),
        ("v", vector),
    ];
    let name = prefixes
        .iter()
        .filter(|(_, matches_type)| *matches_type)
        .find_map(|(prefix, _)| {
            member
                .strip_prefix(prefix)
                .filter(|tail| tail.as_bytes().first().is_some_and(u8::is_ascii_uppercase))
        })
        .unwrap_or(member);
    Some(crate::ergonomic::snake(name))
}

fn operation_symbol(entity: Entity<'_>, owner: Option<Type<'_>>) -> (String, String) {
    if let Some(owner) = owner {
        let name = format!("{}::{}", owner.get_display_name(), entity.get_name().unwrap_or_default());
        (name.clone(), name)
    } else {
        let name = qualified(entity).expect("selected namespace-scope symbol");
        let absolute = format!("::{name}");
        (name, absolute)
    }
}

pub(crate) fn parameter_type<'tu>(function: Entity<'tu>, index: usize, argument: Entity<'tu>) -> Result<Type<'tu>> {
    let ty = argument.get_type().ok_or("argument has no type")?.get_canonical_type();
    if matches!(
        ty.get_kind(),
        TypeKind::ConstantArray
            | TypeKind::IncompleteArray
            | TypeKind::VariableArray
            | TypeKind::DependentSizedArray
            | TypeKind::FunctionPrototype
            | TypeKind::FunctionNoPrototype
    ) {
        return function
            .get_type()
            .and_then(|t| t.get_canonical_type().get_argument_types())
            .and_then(|args| args.get(index).copied())
            .filter(|t| t.get_kind() == TypeKind::Pointer)
            .ok_or_else(|| format!("missing adjusted pointer type for parameter {index}").into());
    }
    Ok(ty)
}

fn public_type(ty: Type<'_>, depth: usize) -> Result<()> {
    if depth > 64 {
        return Err("type nesting exceeds the binding limit".into());
    }
    if let Some(declaration) = ty.get_declaration() {
        let mut current = Some(declaration);
        while let Some(entity) = current {
            if matches!(entity.get_accessibility(), Some(Accessibility::Private | Accessibility::Protected)) {
                return Err(format!("type {} is not publicly nameable in C++", ty.get_display_name()).into());
            }
            current = entity.get_semantic_parent();
        }
    }
    if let Some(arguments) = ty.get_template_argument_types() {
        for argument in arguments.into_iter().flatten() {
            public_type(argument, depth + 1)?;
        }
    }
    if let Some(inner) = ty.get_pointee_type().or_else(|| ty.get_element_type()) {
        public_type(inner, depth + 1)?;
    }
    Ok(())
}

fn require_layout(ty: Type<'_>) -> Result<()> {
    if ty.get_sizeof().is_err() || ty.get_alignof().is_err() {
        return Err(format!("{} has no complete layout for output storage", ty.get_display_name()).into());
    }
    Ok(())
}

fn type_abi(ty: Type<'_>) -> Result<String> {
    let ty = ty.get_canonical_type();
    let description = match ty.get_kind() {
        TypeKind::Pointer | TypeKind::LValueReference | TypeKind::RValueReference => {
            format!(
                "{:?}<{}>",
                ty.get_kind(),
                type_abi(ty.get_pointee_type().ok_or("missing pointee")?)?
            )
        }
        TypeKind::ConstantArray => format!(
            "array({:?},{})",
            ty.get_size(),
            type_abi(ty.get_element_type().ok_or("missing element")?)?
        ),
        TypeKind::FunctionPrototype => {
            let args = ty
                .get_argument_types()
                .ok_or("missing callback arguments")?
                .into_iter()
                .map(type_abi)
                .collect::<Result<Vec<_>>>()?;
            format!(
                "callback({:?};{})->{}",
                ty.get_calling_convention(),
                args.join(";"),
                type_abi(ty.get_result_type().ok_or("missing callback result")?)?
            )
        }
        TypeKind::Enum => {
            let entity = ty.get_declaration().ok_or("missing enum declaration")?;
            let values = entity
                .get_children()
                .into_iter()
                .filter_map(|e| e.get_enum_constant_value().map(|v| (e.get_name().unwrap_or_default(), v)))
                .collect::<BTreeMap<_, _>>();
            format!(
                "enum({};{};{values:?})",
                qualified(entity).unwrap_or_default(),
                type_abi(entity.get_enum_underlying_type().ok_or("missing enum type")?)?
            )
        }
        _ => format!(
            "{:?};size={:?};align={:?}",
            ty.get_kind(),
            ty.get_sizeof().ok(),
            ty.get_alignof().ok()
        ),
    };
    Ok(format!("const={};{description}", ty.is_const_qualified()))
}
