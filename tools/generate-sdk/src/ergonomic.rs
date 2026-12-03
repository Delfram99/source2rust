use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::Result;
use crate::model::{ADAPTER_NAMESPACE, Function, Model, WireType};

#[derive(Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub type_names: BTreeMap<String, String>,
    #[serde(default)]
    pub method_names: BTreeMap<String, String>,
    #[serde(default)]
    pub enum_modules: BTreeMap<String, String>,
    #[serde(default)]
    pub destructors: BTreeMap<String, String>,
    #[serde(default)]
    pub inline_values: BTreeSet<String>,
}

struct Method<'a> {
    function: &'a Function,
    owner: Option<String>,
    name: String,
    receiver: bool,
    is_const: bool,
    constructor: bool,
    global: bool,
    explicit_name: bool,
}

pub fn ownership_probes(model: &Model) -> String {
    let mut source = String::from("#include <type_traits>\n");
    for (name, ty) in &model.types {
        if ty.size.is_some() {
            let id = probe_id(name);
            writeln!(
                source,
                "inline constexpr bool {id}_trivial = std::is_trivially_destructible_v<{}>;",
                ty.cpp
            )
            .unwrap();
            writeln!(source, "inline constexpr bool {id}_movable = std::is_trivially_copyable_v<{}> && std::is_trivially_destructible_v<{}> && std::is_standard_layout_v<{}>;", ty.cpp, ty.cpp, ty.cpp).unwrap();
            writeln!(
                source,
                "inline constexpr bool {id}_nothrow = std::is_nothrow_destructible_v<{}>;",
                ty.cpp
            )
            .unwrap();
        }
    }

    source
}

pub fn read_ownership(model: &mut Model, root: clang::Entity<'_>) -> Result<()> {
    let mut invalid_inline = Vec::new();
    let values: BTreeMap<_, _> = root
        .get_children()
        .into_iter()
        .filter_map(|entity| {
            let name = entity.get_name()?;
            if !name.starts_with("RSOwnership_") {
                return None;
            }

            let value = match entity.evaluate()? {
                clang::EvaluationResult::SignedInteger(value) => value != 0,
                clang::EvaluationResult::UnsignedInteger(value) => value != 0,
                _ => return None,
            };

            Some((name, value))
        })
        .collect();

    for (name, ty) in &model.types {
        if ty.size.is_some() {
            let id = probe_id(name);
            let trivial = *values.get(&format!("{id}_trivial")).ok_or("missing trivial destructor probe")?;
            let nothrow = *values.get(&format!("{id}_nothrow")).ok_or("missing noexcept destructor probe")?;
            let movable = *values.get(&format!("{id}_movable")).ok_or("missing movable storage probe")?;
            model.destruction.insert(name.clone(), (trivial, nothrow));
            model.movable.insert(name.clone(), movable);
            if model.ergonomic.inline_values.contains(&ty.cpp) && !movable {
                invalid_inline.push(ty.cpp.clone());
            }
        }
    }

    if !invalid_inline.is_empty() {
        return Err(format!(
            "{} cannot be stored as an inline value: requires trivial copy/destruction and standard layout",
            invalid_inline.join(", ")
        )
        .into());
    }

    Ok(())
}

fn probe_id(name: &str) -> String {
    format!("RSOwnership_{}", hex::encode(Sha256::digest(name.as_bytes())))
}

#[derive(Debug)]
pub struct RawName {
    pub path: String,
    pub index: usize,
}

pub type RawNames = BTreeMap<String, RawName>;

#[derive(Debug)]
pub struct Api {
    pub code: String,
    pub snapshot: BTreeMap<String, String>,
    pub raw: RawNames,
}

pub fn generate(model: &Model) -> Result<Api> {
    let names = type_names(model)?;
    let mut methods = methods(model, &names)?;
    let raw = raw_names(model, &methods, &names)?;
    normalize_field_methods(model, &mut methods);
    let mut module = String::from("//! Generated native views. Every native call remains unsafe.\n\nuse super::types;\n");

    let mut blocks = BTreeMap::new();
    let mut snapshot = BTreeMap::new();

    for (raw, name) in &names {
        writeln!(
            module,
            r#"
    /// C++: `{}`. Non-owning view; native lifetime rules apply.
    pub type {name}<'sdk> = crate::Object<'sdk, types::{raw}>;"#,
            model.types[raw].cpp
        )?;
        snapshot.insert(format!("type {name}"), raw.clone());
    }

    for method in &methods {
        let function = method.function;
        let owner = method.owner.as_deref();
        let mut targets = if method.receiver && method.is_const {
            vec!["Object", "ConstObject"]
        } else {
            vec!["Object"]
        };
        if method.receiver && owner.is_some_and(|owner| model.ergonomic.inline_values.contains(&model.types[owner].cpp)) {
            targets.push("Value");
        }

        for view in targets {
            let path = &raw[&function.name].path;
            let (scope_module, local_name) = path.rsplit_once("::").unwrap();
            let free_module = owner.is_none().then_some(scope_module).filter(|scope| *scope != "functions");
            let source = blocks.entry((owner, view, free_module)).or_insert_with(String::new);
            if !source.is_empty() {
                source.push('\n');
            }

            let sdk = if method.receiver { "self.sdk" } else { "sdk" };
            let lifetime = if method.receiver { "'_" } else { "'sdk" };
            let mut parameters = if method.receiver {
                vec!["&self".to_owned()]
            } else {
                vec!["sdk: &'sdk crate::Sdk".to_owned()]
            };
            let mut arguments = Vec::new();
            let mut argument_names = BTreeSet::from(["sdk".to_owned(), "self".to_owned(), "output".to_owned()]);

            for (index, (name, ty)) in function.parameters.iter().enumerate() {
                if index == 0 && method.receiver {
                    arguments.push("self.as_ptr()".into());
                } else {
                    let original = model.parameter_names.get(&function.name).and_then(|names| names.get(index));
                    let preferred = original
                        .map(|name| snake(name))
                        .filter(|name| !name.is_empty())
                        .unwrap_or_else(|| name.clone());
                    let mut name = preferred;

                    while !argument_names.insert(name.clone()) {
                        name.push('_');
                    }

                    let name = identifier(&name);
                    let (declaration, argument) = argument(&name, ty);
                    parameters.push(declaration);
                    arguments.push(argument);
                }
            }

            let mut name = free_module.map_or_else(|| method.name.clone(), |_| local_name.trim_start_matches("r#").to_owned());
            let mut prelude = String::new();
            let mut result = function.result.as_ref().map(|ty| ty.rust.clone()).unwrap_or("()".into());
            let raw_path = &raw[&function.name].path;
            let raw_call = |arguments: &[String]| {
                let mut args = vec![sdk.to_owned()];
                args.extend_from_slice(arguments);
                format!("crate::raw::{raw_path}({})", args.join(", "))
            };
            let call = raw_call(&arguments);
            let body;
            if let Some(unsubscribe) = model.subscriptions.get(&function.name) {
                if !method.receiver {
                    parameters[0] = "sdk: &crate::Sdk".into();
                }

                let index = raw.get(unsubscribe).ok_or("missing callback unsubscribe operation")?.index;
                writeln!(
                    prelude,
                    r#"let cancel: unsafe extern "C" fn(u64, *mut bool) -> bool = unsafe {{ core::mem::transmute({sdk}.resolve_operation({index})?) }};
"#
                )?;

                result = "Option<crate::Subscription>".into();
                body = format!("let token = unsafe {{ {call}? }};\nOk(crate::Subscription::new({sdk}, token, cancel))");
            } else if function.record_result {
                let record = function.result.as_ref().unwrap().rust.trim_start_matches("types::");
                if model.ergonomic.inline_values.contains(&model.types[record].cpp) {
                    result = format!("crate::Value<{lifetime}, types::{record}>");
                    arguments.push("output".into());
                    body = format!("unsafe {{ crate::Value::construct({sdk}, |output| {}) }}", raw_call(&arguments));
                } else if let Some(destructor) = destructor(model, record)? {
                    let drop = if let Some(destructor) = destructor {
                        let index = raw[&destructor.name].index;
                        writeln!(
                            prelude,
                            r#"let destroy: unsafe extern "C" fn(*mut types::{record}) -> bool = unsafe {{ core::mem::transmute({sdk}.resolve_operation({index})?) }};
"#
                        )?;
                        "Some(destroy)"
                    } else {
                        "None"
                    };
                    result = format!("crate::Owned<{lifetime}, types::{record}>");
                    arguments.push("output".into());
                    body = format!(
                        "unsafe {{ crate::Owned::construct({sdk}, {drop}, |output| {}) }}",
                        raw_call(&arguments)
                    );
                } else {
                    name.push_str("_into");
                    parameters.push(format!("output: *mut types::{record}"));
                    arguments.push("output".into());
                    result = "()".into();
                    body = format!("unsafe {{ {} }}", raw_call(&arguments));
                }
            } else if let Some((raw, is_const)) = function.result.as_ref().and_then(|ty| record_pointer(&ty.rust, model)) {
                let wrapper = if is_const { "ConstObject" } else { "Object" };
                let handle = if is_const {
                    format!("crate::ConstObject<{lifetime}, types::{raw}>")
                } else if free_module.is_some() {
                    format!("crate::api::{}<{lifetime}>", names[raw])
                } else {
                    format!("{}<{lifetime}>", names[raw])
                };
                let reference = function.result.as_ref().unwrap().cpp.starts_with("std::add_pointer_t<");
                // Global accessors and native references require a usable object; pointers remain optional.
                let required = method.global || reference || function.declaration.contains(" -> ");
                result = if required { handle } else { format!("Option<{handle}>") };
                body = if required {
                    format!(
                        r#"let pointer = unsafe {{ {call}? }};
unsafe {{ crate::{wrapper}::from_raw({sdk}, pointer) }}.ok_or(crate::CallError::NullPointer {{ operation: {:?} }})"#,
                        raw_path
                    )
                } else {
                    format!("let pointer = unsafe {{ {call}? }};\nOk(unsafe {{ crate::{wrapper}::from_raw({sdk}, pointer) }})")
                };
            } else {
                body = format!("unsafe {{ {call} }}");
            }

            let name = identifier(&name);
            let named_lifetime = owner.is_none() && result.contains("'sdk") && parameters.iter().skip(1).any(|p| p.contains(": &"));
            if owner.is_none() && !named_lifetime {
                parameters[0] = "sdk: &crate::Sdk".into();
                result = result.replace("'sdk", "'_");
            }

            let generics = if named_lifetime { "<'sdk>" } else { "" };
            let declaration = format!(
                "pub unsafe fn {name}{generics}({}) -> Result<{result}, crate::CallError>",
                parameters.join(", ")
            );

            if let Some(originals) = model.native_origins.get(&function.name) {
                writeln!(
                    source,
                    "        /// SDK: {}.",
                    originals.iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ")
                )?;
            }
            if let Some(native) = function
                .declaration
                .split_whitespace()
                .next()
                .and_then(|native| native.rsplit("::").next())
                && native != name.trim_start_matches("r#")
                && native.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
            {
                writeln!(source, "        #[doc(alias = {native:?})]")?;
            }
            if name == "new" {
                source.push_str("        #[allow(clippy::new_ret_no_self, reason = \"Native constructors return pinned ownership, not a borrowed view.\")]\n");
            }

            if model
                .adapter_contracts
                .get(&function.name)
                .is_some_and(|contract| contract.starts_with("typed-virtual-hook-v1:"))
            {
                source.push_str("        /// Hooks this instance, or its entire vtable when `whole_vtable` is true.\n        /// Installation may finish asynchronously when the vtable is already hooked.\n        /// `post` selects after/before the original call. Return `HookAction` as `i32`;\n        /// arguments and the result pointer are borrowed only for this callback.\n        /// With `any_thread`, synchronize userdata and never call game-thread APIs or wait for the game thread.\n");
            } else if model
                .adapter_contracts
                .get(&function.name)
                .is_some_and(|contract| contract.ends_with("any-thread-v1"))
            {
                source.push_str("        /// Callbacks may run on worker threads. Synchronize userdata and never call\n        /// game-thread APIs or wait for the game thread; cancellation waits for workers.\n");
            }

            let ownership = if model.subscriptions.contains_key(&function.name) {
                r#"Registration owns userdata only on success. Keep retained native owners alive until
        /// explicit unsubscribe or plugin cleanup; cancel before its destruction or a map change.
        /// Callbacks and release must not unwind. Use unsubscribe() to observe cancellation errors."#
            } else if result.starts_with("crate::Value") {
                "Returns movable inline storage. Do not retain its address across moves or pass it to native delete or Release."
            } else if result.starts_with("crate::Owned") {
                r#"Returns a pinned owned value. Its destructor and retained resources must remain
        /// valid until Drop; never pass this storage to native delete or Release."#
            } else if function.record_result {
                r#"Constructs a native value in caller-provided, aligned, uninitialized storage.
        /// Keep it pinned and perform native destruction before freeing the storage."#
            } else if function.result.as_ref().and_then(|ty| record_pointer(&ty.rust, model)).is_some() {
                r#"Returns a non-owning Rust view. Follow the native allocation/release contract;
        /// this wrapper does not free the object. The engine or mutation may invalidate it."#
            } else {
                "Follow the original operation's aliasing, ownership and retained-pointer contracts."
            };

            writeln!(
                source,
                r#"        /// C++: `{}`.
        ///
        /// # Safety
        /// Keep the host and all native objects alive on the game thread. Follow the
        /// original operation's threading and callback contracts.
        /// {ownership}
        #[inline]
        {declaration} {{
            {}{}
        }}"#,
                function.declaration.replace('`', "'"),
                prelude,
                body
            )?;

            let scope = owner.map(|raw| names[raw].as_str()).or(free_module).unwrap_or("functions");
            let qualifier = match view {
                "ConstObject" => " (const)",
                "Value" => " (value)",
                _ => "",
            };
            let key = format!("{scope}{qualifier}::{name}");
            let signature = format!(
                "({}) -> {result}",
                parameters
                    .iter()
                    .map(|p| p.split_once(": ").map_or(p.as_str(), |(_, ty)| ty))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            if snapshot.insert(key.clone(), signature).is_some() {
                return Err(format!("ergonomic API collision: {key}").into());
            }

            if method.receiver
                && let Some(slot) = model.virtual_hooks.get(&function.name)
            {
                let args = format!(
                    "({},)",
                    function
                        .parameters
                        .iter()
                        .map(|(_, t)| t.rust.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                let ret = function.result.as_ref().map_or("()", |t| t.rust.as_str());
                let native_name = identifier(&format!("{}_function", method.name));
                writeln!(
                    source,
                    r#"
        /// Binds C++ `{}` using its compiler-derived virtual slot.
        ///
        /// # Safety
        /// Keep the native object alive until all instance hooks are removed. Calls and
        /// hooks retain the NativeFunction game-thread, signature and ownership contracts.
        pub unsafe fn {native_name}(&self, scope: source2rust_host::native_functions::VirtualScope) -> Result<source2rust_host::native_functions::NativeFunction<{args}, {ret}>, crate::NativeAccessError> {{
            let index = unsafe {{ crate::raw::{slot_path}(self.sdk)? }};

            Ok(unsafe {{ source2rust_host::native_functions::NativeFunction::from_virtual(self.as_ptr() as *mut core::ffi::c_void, index as usize, scope)? }})
        }}"#,
                    function.declaration,
                    slot_path = raw[slot].path
                )?;
                let key = format!("{scope}{}::{native_name}", if view == "ConstObject" { " (const)" } else { "" });
                if snapshot
                    .insert(key.clone(), format!("(VirtualScope) -> NativeFunction<{args}, {ret}>"))
                    .is_some()
                {
                    return Err(format!("ergonomic API collision: {key}").into());
                }
            }
        }
    }

    let mut reserved_modules = BTreeSet::from(["types".to_owned()]);
    reserved_modules.extend(names.values().cloned());

    for ((owner, view, free_module), methods) in blocks {
        if let Some(owner) = owner {
            writeln!(module, "\nimpl<'sdk> crate::{view}<'sdk, types::{owner}> {{\n{methods}}}")?;
        } else if let Some(group) = free_module {
            reserved_modules.insert(group.trim_start_matches("r#").into());
            let imports = if methods.contains("types::") { "use crate::types;\n" } else { "" };
            writeln!(module, "\npub mod {group} {{\n{imports}{methods}}}")?;
        } else {
            writeln!(module, "\n{methods}")?;
        }
    }

    write_enum_modules(model, &reserved_modules, &mut module, &mut snapshot)?;
    Ok(Api {
        code: module,
        snapshot,
        raw,
    })
}

fn write_enum_modules(
    model: &Model,
    reserved: &BTreeSet<String>,
    output: &mut String,
    snapshot: &mut BTreeMap<String, String>,
) -> Result<()> {
    for native in model.ergonomic.enum_modules.keys() {
        if !model.enum_values.contains_key(native) {
            return Err(format!("unknown ergonomic enum {native}").into());
        }
    }

    let mut modules: BTreeMap<_, _> = model
        .enum_values
        .keys()
        .map(|native| {
            let name = model
                .ergonomic
                .enum_modules
                .get(native)
                .cloned()
                .unwrap_or_else(|| snake(native.trim_end_matches("_t")));
            (native, name)
        })
        .collect();

    let mut counts = BTreeMap::<_, usize>::new();
    for name in modules.values() {
        *counts.entry(name.clone()).or_default() += 1;
    }

    for (&native, name) in &mut modules {
        if !model.ergonomic.enum_modules.contains_key(native) {
            if counts[name] > 1 {
                *name = snake(native);
            }
            if reserved.contains(name) || validate_identifier(name).is_err() {
                name.push_str("_enum");
            }
        }
    }

    let mut seen = reserved.clone();
    for (native, module) in modules {
        validate_identifier(&module)?;
        if !seen.insert(module.clone()) {
            return Err(format!("ergonomic enum module collision: {module} ({native}); set ergonomic.enum_modules").into());
        }

        let values = &model.enum_values[native];
        let names = enum_constant_names(native, values);
        let module = identifier(&module);
        writeln!(
            output,
            "\n/// C++: `{native}`. Enum constants with the native integer type.\npub mod {module} {{"
        )?;

        let mut constants = BTreeMap::<_, Vec<_>>::new();
        for (member, name) in names {
            constants.entry(name).or_default().push(member);
        }

        for (name, members) in constants {
            let (ty, value) = &model.constants[&values[members[0]]];

            for member in members {
                writeln!(output, "    /// C++: `{native}::{member}`.")?;
                if member != name {
                    writeln!(output, "    #[doc(alias = {member:?})]")?;
                }
            }
            writeln!(output, "    pub const {name}: {ty} = {value};\n")?;
            snapshot.insert(format!("const {module}::{name}"), format!("{ty} = {value}"));
        }

        writeln!(output, "}}")?;
    }

    Ok(())
}

fn enum_constant_names<'a>(native: &str, values: &'a BTreeMap<String, String>) -> BTreeMap<&'a str, String> {
    let mut names: BTreeMap<_, _> = values
        .iter()
        .map(|(member, raw)| (member.as_str(), enum_value_name(native, member, raw)))
        .collect();

    loop {
        let mut counts = BTreeMap::<_, usize>::new();

        for name in names.values() {
            *counts.entry(name.clone()).or_default() += 1;
        }

        let mut changed = false;
        for (&member, name) in &mut names {
            if counts[name] > 1 && *name != values[member] {
                name.clone_from(&values[member]);
                changed = true;
            }
        }

        if !changed {
            break;
        }
    }

    names
}

fn enum_value_name(owner: &str, member: &str, raw: &str) -> String {
    let owner = snake(owner.rsplit("::").next().unwrap().trim_end_matches("_t")).to_ascii_uppercase();
    let name = snake(member).to_ascii_uppercase();
    let bases = [owner.replace('_', ""), owner.trim_end_matches("_TYPE").replace('_', "")];
    let short = name
        .match_indices('_')
        .find_map(|(index, _)| bases.contains(&name[..index].replace('_', "")).then_some(&name[index + 1..]))
        .unwrap_or(&name);
    if validate_identifier(short).is_ok() {
        short.into()
    } else {
        raw.into()
    }
}

fn raw_names(model: &Model, methods: &[Method<'_>], types: &BTreeMap<String, String>) -> Result<RawNames> {
    let mut paths = BTreeMap::new();
    let mut register = |id: &str, module: &str, name: &str| -> Result<()> {
        validate_identifier(module)?;
        validate_identifier(name)?;
        let path = format!("{}::{}", identifier(module), identifier(name));
        if let Some(previous) = paths.insert(path.clone(), id.to_owned()) {
            return Err(format!("raw API collision at {path}: {previous} and {id}").into());
        }

        Ok(())
    };

    for method in methods {
        let id = &method.function.name;
        let mut module = method
            .owner
            .as_ref()
            .map(|owner| snake(&types[owner]))
            .unwrap_or_else(|| "functions".into());
        let mut name = method.name.clone();
        if method.owner.is_none() {
            let symbol = method
                .function
                .declaration
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_start_matches("::");
            let group = if let Some(local) = id.strip_prefix(ADAPTER_NAMESPACE) {
                local.split_once('_').map(|(group, _)| group)
            } else {
                symbol.rsplit_once("::").map(|(namespace, _)| namespace)
            };
            if let Some(group) = group {
                module = snake(group);
                let prefix = format!("{module}_");
                if let Some(local) = name.strip_prefix(&prefix) {
                    name = local.to_owned();
                } else if let Some(local) = name.strip_prefix(&format!("set_{prefix}")) {
                    name = format!("set_{local}");
                }
            }
        }
        register(id, &module, &name)?;
        if let Some(slot) = model.virtual_hooks.get(id) {
            register(slot, &module, &format!("{name}_virtual_index"))?;
        }
    }

    for (raw, ty) in types {
        for id in [format!("{raw}_destroy"), format!("{ADAPTER_NAMESPACE}{raw}_Destroy")] {
            if model.functions.binary_search_by(|f| f.name.cmp(&id)).is_ok() {
                register(&id, &snake(ty), "destroy")?;
            }
        }
    }

    if paths.len() != model.functions.len() {
        return Err("not all SDK operations have a Rust path".into());
    }

    Ok(paths
        .into_iter()
        .enumerate()
        .map(|(index, (path, id))| (id, RawName { path, index }))
        .collect())
}

fn type_names(model: &Model) -> Result<BTreeMap<String, String>> {
    let mut seen = BTreeSet::new();
    let mut used = BTreeSet::new();
    let mut names = BTreeMap::new();

    for (raw, ty) in &model.types {
        let mut overrides = model
            .ergonomic
            .type_names
            .iter()
            .filter(|(key, _)| key.strip_suffix('*').map_or(*key == raw, |prefix| raw.starts_with(prefix)));
        let override_name = overrides.next().map(|(key, value)| {
            used.insert(key);
            value.clone()
        });
        if overrides.next().is_some() {
            return Err(format!("multiple ergonomic type names match {raw}").into());
        }

        let name = override_name.unwrap_or_else(|| {
            let template;
            let raw = if without_hash(raw) != raw && ty.cpp.contains('<') {
                template = ty.cpp.replace('*', "_ptr_").replace('&', "_ref_").replace('-', "_negative_");
                template.as_str()
            } else {
                raw.as_str()
            };
            let raw = if raw.len() > 1 && matches!(raw.as_bytes()[0], b'C' | b'I') && raw.as_bytes()[1].is_ascii_uppercase() {
                &raw[1..]
            } else {
                raw
            };

            raw.split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|s| !s.is_empty())
                .map(|s| {
                    let mut chars = s.chars();
                    chars.next().unwrap().to_uppercase().collect::<String>() + chars.as_str()
                })
                .collect::<String>()
        });
        validate_identifier(&name)?;
        if name.len() > 120 {
            return Err(format!("ergonomic type name is too long for {raw}; set ergonomic.type_names").into());
        }
        if identifier(&name) != name {
            return Err(format!("ergonomic type name is a Rust keyword: {name}").into());
        }
        if !seen.insert(name.clone()) {
            return Err(format!("ergonomic type name collision: {name}; set ergonomic.type_names").into());
        }

        names.insert(raw.clone(), name);
    }

    for key in model.ergonomic.type_names.keys() {
        if !used.contains(key) {
            return Err(format!("unknown ergonomic type {key}").into());
        }
    }

    for raw in model.ergonomic.destructors.keys() {
        if !model.types.contains_key(raw) {
            return Err(format!("unknown ergonomic type {raw}").into());
        }
    }

    for (raw, name) in &model.ergonomic.destructors {
        let function = model
            .functions
            .iter()
            .find(|f| &f.name == name)
            .ok_or_else(|| format!("unknown destructor {name}"))?;
        if function.result.is_some() || function.parameters.len() != 1 || function.parameters[0].1.rust != format!("*mut types::{raw}") {
            return Err(format!("invalid in-place destructor {name}").into());
        }
    }

    Ok(names)
}

fn methods<'a>(model: &'a Model, names: &BTreeMap<String, String>) -> Result<Vec<Method<'a>>> {
    let mut result = Vec::new();
    let mut used_names = BTreeSet::new();
    let slots: BTreeSet<_> = model.virtual_hooks.values().collect();

    for function in &model.functions {
        if slots.contains(&function.name) {
            continue;
        }

        let adapter = function.name.strip_prefix(ADAPTER_NAMESPACE);
        let base = adapter.unwrap_or(&function.name);
        let owner_prefix = names
            .iter()
            .filter_map(|(raw, public)| {
                let prefix = if base.strip_prefix(raw.as_str()).is_some_and(|tail| tail.starts_with('_')) {
                    raw
                } else if adapter.is_some() && base.strip_prefix(public.as_str()).is_some_and(|tail| tail.starts_with('_')) {
                    public
                } else {
                    return None;
                };
                Some((raw, prefix.len()))
            })
            .max_by_key(|(_, length)| *length);
        let owner = owner_prefix.map(|(raw, _)| raw.clone());
        let tail = owner_prefix.map_or(base, |(_, length)| &base[length + 1..]);
        let tail = without_hash(tail);
        let constructor = owner.is_some() && tail == "construct";
        let native_destructor = owner.is_some() && (tail == "destroy" || (adapter.is_some() && tail == "Destroy"));
        if native_destructor {
            continue;
        }

        let receiver = !constructor
            && owner.as_ref().is_some_and(|owner| {
                function.parameters.first().is_some_and(|(name, ty)| {
                    (name == "this_" || adapter.is_some()) && record_pointer(&ty.rust, model).is_some_and(|(raw, _)| raw == owner)
                })
            });
        let is_const = receiver && function.parameters[0].1.rust.starts_with("*const ");
        let global = owner.is_none()
            && function.parameters.is_empty()
            && function.name.ends_with("_get")
            && function.result.as_ref().is_some_and(|ty| record_pointer(&ty.rust, model).is_some());
        let owner = if global {
            function
                .result
                .as_ref()
                .and_then(|ty| record_pointer(&ty.rust, model))
                .map(|(raw, _)| raw.into())
        } else {
            owner
        };

        let name = if constructor {
            "new".into()
        } else if global {
            "get".into()
        } else if function.declaration.contains(" -> ") {
            let (target, _) = record_pointer(&function.result.as_ref().unwrap().rust, model).ok_or("invalid base conversion")?;
            format!("as_{}", snake(&names[target]))
        } else if !function.declaration.contains('(') && tail.ends_with("_get_const") {
            snake(tail.trim_end_matches("_get_const"))
        } else if !function.declaration.contains('(') && tail.ends_with("_get") {
            let field = snake(tail.trim_end_matches("_get"));
            if receiver && !is_const { format!("{field}_mut") } else { field }
        } else if !function.declaration.contains('(') && tail.ends_with("_set") {
            format!("set_{}", snake(tail.trim_end_matches("_set")))
        } else {
            let tail = tail
                .strip_prefix("Get")
                .filter(|s| s.as_bytes().first().is_some_and(u8::is_ascii_uppercase))
                .unwrap_or(tail);
            snake(tail)
        };

        let mut overrides = model.ergonomic.method_names.iter().filter(|(key, _)| {
            if let Some(prefix) = key.strip_suffix('*') {
                function.name.starts_with(prefix) || function.declaration.starts_with(prefix)
            } else {
                **key == function.name || **key == function.declaration
            }
        });
        let selected = overrides.next();
        if overrides.next().is_some() {
            return Err(format!("multiple method names for {}", function.declaration).into());
        }

        let explicit_name = selected.is_some();
        let name = if let Some((key, value)) = selected {
            if !used_names.insert(key) {
                return Err(format!("method selector matches multiple declarations: {key}").into());
            }

            value.clone()
        } else {
            name
        };

        validate_identifier(&name)?;
        result.push(Method {
            function,
            owner,
            name,
            receiver,
            is_const,
            constructor,
            global,
            explicit_name,
        });
    }

    let parameter_types = |method: &Method<'_>| {
        method
            .function
            .parameters
            .iter()
            .skip(usize::from(method.receiver))
            .map(|(_, ty)| suffix(ty, names))
            .collect::<Vec<_>>()
    };

    let mut overloads = BTreeMap::new();

    for (index, method) in result.iter().enumerate() {
        overloads
            .entry((method.owner.clone(), method.name.clone()))
            .or_insert_with(Vec::new)
            .push(index);
    }

    for group in overloads.values().filter(|group| group.len() > 1) {
        let signatures: Vec<_> = group.iter().map(|&index| parameter_types(&result[index])).collect();
        for (ordinal, &index) in group.iter().enumerate() {
            let method = &mut result[index];
            if method.explicit_name {
                continue;
            }

            let parameters = &signatures[ordinal];
            let distinctive = parameters.iter().find(|ty| {
                signatures
                    .iter()
                    .enumerate()
                    .all(|(other, args)| other == ordinal || !args.contains(ty))
            });
            if !parameters.is_empty() {
                method.name = format!(
                    "{}_with_{}",
                    if method.constructor { "new" } else { &method.name },
                    distinctive.cloned().unwrap_or_else(|| parameters.join("_"))
                );
            }
            if method.receiver && !method.is_const {
                method.name.push_str("_mut");
            }
            if method.global {
                method.name = snake(&method.function.name);
            }
        }
    }

    let mut seen = BTreeSet::new();
    for method in &result {
        let key = (method.owner.clone(), method.name.clone());
        if matches!(method.name.as_str(), "as_ptr" | "as_const" | "from_raw") || !seen.insert(key.clone()) {
            return Err(format!(
                "ergonomic method name collision: {key:?} ({}); set ergonomic.method_names",
                method.function.name
            )
            .into());
        }
    }

    for operation in model.ergonomic.method_names.keys() {
        if !used_names.contains(operation) {
            return Err(format!("unknown ergonomic operation {operation}").into());
        }
    }

    Ok(result)
}

fn normalize_field_methods(model: &Model, methods: &mut [Method<'_>]) {
    let original: Vec<_> = methods.iter().map(|method| method.name.clone()).collect();
    for method in methods.iter_mut() {
        let Some(field) = model.field_names.get(&method.function.declaration) else {
            continue;
        };
        if method.explicit_name || method.owner.is_none() {
            continue;
        }

        method.name = if method.function.name.ends_with("_set") {
            format!("set_{field}")
        } else if method.receiver && !method.is_const {
            format!("{field}_mut")
        } else {
            field.clone()
        };
    }

    // Resolve a field's accessors together. Reverting one family can expose another collision.
    loop {
        let mut names = BTreeMap::<_, Vec<usize>>::new();
        let mut conflicts = BTreeSet::new();

        for (index, method) in methods.iter().enumerate() {
            names.entry((method.owner.as_deref(), method.name.clone())).or_default().push(index);
            if method.receiver && model.virtual_hooks.contains_key(&method.function.name) {
                names
                    .entry((method.owner.as_deref(), format!("{}_function", method.name)))
                    .or_default()
                    .push(index);
            }
            if validate_identifier(&method.name).is_err() || matches!(method.name.as_str(), "as_ptr" | "as_const" | "from_raw") {
                conflicts.insert(method.function.declaration.as_str());
            }
        }

        for group in names.values().filter(|group| group.len() > 1) {
            conflicts.extend(group.iter().map(|&index| methods[index].function.declaration.as_str()));
        }

        let mut changed = false;
        for (method, original) in methods.iter_mut().zip(&original) {
            if conflicts.contains(method.function.declaration.as_str()) && method.name != *original {
                method.name.clone_from(original);
                changed = true;
            }
        }

        if !changed {
            break;
        }
    }
}

fn destructor<'a>(model: &'a Model, raw: &str) -> Result<Option<Option<&'a Function>>> {
    let (trivial, nothrow) = model.destruction.get(raw).copied().unwrap_or_default();
    if trivial {
        return Ok(Some(None));
    }
    if !nothrow {
        return Ok(None);
    }

    let name = model
        .ergonomic
        .destructors
        .get(raw)
        .cloned()
        .unwrap_or_else(|| format!("{raw}_destroy"));
    let Some(function) = model.functions.iter().find(|function| function.name == name) else {
        if model.ergonomic.destructors.contains_key(raw) {
            return Err(format!("unknown destructor {name}").into());
        }
        return Ok(None);
    };
    if function.result.is_some() || function.parameters.len() != 1 || function.parameters[0].1.rust != format!("*mut types::{raw}") {
        return Err(format!("invalid in-place destructor {name}").into());
    }

    Ok(Some(Some(function)))
}

fn record_pointer<'a>(rust: &'a str, model: &Model) -> Option<(&'a str, bool)> {
    let (name, is_const) = if let Some(name) = rust.strip_prefix("*const types::") {
        (name, true)
    } else {
        (rust.strip_prefix("*mut types::")?, false)
    };
    model.types.contains_key(name).then_some((name, is_const))
}

fn argument(name: &str, ty: &WireType) -> (String, String) {
    let record = ty
        .rust
        .strip_prefix("*const types::")
        .map(|raw| (raw, false))
        .or_else(|| ty.rust.strip_prefix("*mut types::").map(|raw| (raw, true)));
    let reference = ty.cpp.starts_with("std::add_pointer_t<");
    if let Some((raw, mutable)) = record.filter(|_| reference) {
        let trait_name = if mutable { "AsNativeMut" } else { "AsNative" };
        let pointer = if mutable { "as_mut_ptr" } else { "as_ptr" };
        return (
            format!(
                "{name}: &{}impl crate::{trait_name}<types::{raw}>",
                if mutable { "mut " } else { "" }
            ),
            format!("crate::{trait_name}::{pointer}({name})"),
        );
    }

    (format!("{name}: {}", ty.rust), name.into())
}

fn suffix(ty: &WireType, names: &BTreeMap<String, String>) -> String {
    if ty.rust.starts_with("Option<unsafe extern") {
        return "callback".into();
    }

    let mut rust = ty
        .rust
        .replace("core::ffi::", "")
        .replace("*const ", "const_")
        .replace("*mut ", "mut_");
    let mut names = names.iter().collect::<Vec<_>>();
    names.sort_by_key(|(raw, _)| std::cmp::Reverse(raw.len()));

    for (raw, name) in names {
        rust = rust.replace(&format!("types::{raw}"), name);
    }

    snake(&rust)
}

fn without_hash(value: &str) -> &str {
    value
        .rsplit_once('_')
        .filter(|(_, suffix)| suffix.len() == 8 && suffix.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(|(head, _)| head)
        .unwrap_or(value)
}

pub(crate) fn snake(value: &str) -> String {
    let chars: Vec<_> = value.chars().collect();
    let mut result = String::new();

    for (index, &ch) in chars.iter().enumerate() {
        if !ch.is_ascii_alphanumeric() {
            if !result.ends_with('_') && !result.is_empty() {
                result.push('_');
            }
            continue;
        }

        if ch.is_ascii_uppercase() && index > 0 {
            let previous = chars[index - 1];
            let follows_word = previous.is_ascii_lowercase() || previous.is_ascii_digit();
            let follows_acronym = previous.is_ascii_uppercase() && chars.get(index + 1).is_some_and(char::is_ascii_lowercase);

            if follows_word || follows_acronym {
                result.push('_');
            }
        }

        result.push(ch.to_ascii_lowercase());
    }

    result.trim_matches('_').into()
}

fn validate_identifier(value: &str) -> Result<()> {
    if value.is_empty()
        || !value.as_bytes()[0].is_ascii_alphabetic()
        || !value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        || matches!(value, "self" | "Self" | "super" | "crate")
    {
        return Err(format!("invalid ergonomic Rust name {value:?}").into());
    }

    Ok(())
}

fn identifier(name: &str) -> String {
    if matches!(
        name,
        "type"
            | "if"
            | "else"
            | "for"
            | "while"
            | "break"
            | "continue"
            | "true"
            | "false"
            | "match"
            | "ref"
            | "move"
            | "loop"
            | "fn"
            | "in"
            | "as"
            | "use"
            | "mod"
            | "pub"
            | "where"
            | "return"
            | "async"
            | "await"
            | "dyn"
            | "const"
            | "static"
            | "unsafe"
            | "extern"
            | "impl"
            | "trait"
            | "enum"
            | "struct"
            | "let"
            | "mut"
            | "box"
            | "try"
            | "yield"
            | "gen"
            | "abstract"
            | "become"
            | "do"
            | "final"
            | "macro"
            | "override"
            | "priv"
            | "typeof"
            | "unsized"
            | "virtual"
    ) {
        format!("r#{name}")
    } else {
        name.into()
    }
}
