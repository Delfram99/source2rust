use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::Result;
use crate::model::{Function, Model, WireType};

#[derive(Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub type_names: BTreeMap<String, String>,
    #[serde(default)]
    pub method_names: BTreeMap<String, String>,
    #[serde(default)]
    pub destructors: BTreeMap<String, String>,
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
    let values: BTreeMap<_, _> = root
        .get_children()
        .into_iter()
        .filter_map(|entity| {
            let name = entity.get_name()?;
            if !name.starts_with("S2ROwnership_") {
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
            model.destruction.insert(name.clone(), (trivial, nothrow));
        }
    }
    Ok(())
}

fn probe_id(name: &str) -> String {
    format!("S2ROwnership_{:x}", Sha256::digest(name.as_bytes()))
}

pub fn generate(model: &Model, contracts: &BTreeMap<String, String>) -> Result<(String, BTreeMap<String, String>)> {
    let names = type_names(model)?;
    let methods = methods(model, &names)?;
    let mut source =
        String::from("\n/// Generated native views. Every native call remains unsafe.\npub mod api {\n    use super::types;\n");
    let mut snapshot = BTreeMap::new();
    for (raw, name) in &names {
        writeln!(
            source,
            "    /// C++: `{}`. Non-owning view; native lifetime rules apply.\n    pub type {name}<'sdk> = crate::Object<'sdk, types::{raw}>;",
            model.types[raw].cpp
        )?;
        snapshot.insert(format!("type {name}"), raw.clone());
    }
    for method in methods {
        let function = method.function;
        let owner = method.owner.as_deref();
        let targets = if method.receiver && method.is_const {
            vec!["Object", "ConstObject"]
        } else {
            vec!["Object"]
        };
        for view in targets {
            if let Some(owner) = owner {
                writeln!(source, "    impl<'sdk> crate::{view}<'sdk, types::{owner}> {{")?;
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
            let mut name = method.name.clone();
            let mut prelude = String::new();
            let mut result = function.result.as_ref().map(|ty| ty.rust.clone()).unwrap_or("()".into());
            let call = format!("{sdk}.raw().{}({})", function.name, arguments.join(", "));
            let body;
            if let Some(unsubscribe) = model.subscriptions.get(&function.name) {
                if !method.receiver {
                    parameters[0] = "sdk: &crate::Sdk".into();
                }
                let index = model
                    .functions
                    .iter()
                    .position(|f| &f.name == unsubscribe)
                    .ok_or("missing callback unsubscribe operation")?;
                let key = crate::emit::key_bytes(&contracts[unsubscribe]);
                writeln!(
                    prelude,
                    "let cancel: unsafe extern \"C\" fn(u64, *mut bool) -> bool = unsafe {{ core::mem::transmute({sdk}.resolve({index}, &[{key}], {unsubscribe:?})?) }};"
                )?;
                result = "Option<crate::Subscription>".into();
                body = format!("let token = unsafe {{ {call}? }};\nOk(crate::Subscription::new({sdk}, token, cancel))");
            } else if function.record_result {
                let raw = function.result.as_ref().unwrap().rust.trim_start_matches("types::");
                if let Some(destructor) = destructor(model, raw)? {
                    let drop = if let Some(destructor) = destructor {
                        let index = model.functions.iter().position(|f| f.name == destructor.name).unwrap();
                        let key = crate::emit::key_bytes(&contracts[&destructor.name]);
                        writeln!(
                            prelude,
                            "let destroy: unsafe extern \"C\" fn(*mut types::{raw}) -> bool = unsafe {{ core::mem::transmute({sdk}.resolve({index}, &[{key}], {:?})?) }};",
                            destructor.name
                        )?;
                        "Some(destroy)"
                    } else {
                        "None"
                    };
                    result = format!("crate::Owned<{lifetime}, types::{raw}>");
                    arguments.push("output".into());
                    body = format!(
                        "unsafe {{ crate::Owned::construct({sdk}, {drop}, |output| {sdk}.raw().{}({})) }}",
                        function.name,
                        arguments.join(", ")
                    );
                } else {
                    name.push_str("_into");
                    parameters.push(format!("output: *mut types::{raw}"));
                    arguments.push("output".into());
                    result = "()".into();
                    body = format!("unsafe {{ {sdk}.raw().{}({}) }}", function.name, arguments.join(", "));
                }
            } else if let Some((raw, is_const)) = function.result.as_ref().and_then(|ty| record_pointer(&ty.rust, model)) {
                let wrapper = if is_const { "ConstObject" } else { "Object" };
                let handle = if is_const {
                    format!("crate::ConstObject<{lifetime}, types::{raw}>")
                } else {
                    format!("{}<{lifetime}>", names[raw])
                };
                let reference = function.result.as_ref().unwrap().cpp.starts_with("std::add_pointer_t<");
                // Global accessors and native references require a usable object; pointers remain optional.
                let required = method.global || reference || function.declaration.contains(" -> ");
                result = if required { handle } else { format!("Option<{handle}>") };
                body = if required {
                    format!(
                        "let pointer = unsafe {{ {call}? }};\nunsafe {{ crate::{wrapper}::from_raw({sdk}, pointer) }}.ok_or(crate::CallError::NullPointer {{ operation: {:?} }})",
                        function.declaration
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
            if function.name != name.trim_start_matches("r#") {
                writeln!(source, "        #[doc(alias = {:?})]", function.name)?;
            }
            if name == "new" {
                source.push_str("        #[allow(clippy::new_ret_no_self, reason = \"Native constructors return pinned ownership, not a borrowed view.\")]\n");
            }
            let ownership = if model.subscriptions.contains_key(&function.name) {
                "Registration owns userdata only on success. Keep retained native owners alive until\n        /// explicit unsubscribe or plugin cleanup; cancel before its destruction or a map change.\n        /// Callbacks and release must not unwind. Use unsubscribe() to observe cancellation errors."
            } else if result.starts_with("crate::Owned") {
                "Returns a pinned owned value. Its destructor and retained resources must remain\n        /// valid until Drop; never pass this storage to native delete or Release."
            } else if function.record_result {
                "Constructs a native value in caller-provided, aligned, uninitialized storage.\n        /// Keep it pinned and perform native destruction before freeing the storage."
            } else if function.result.as_ref().and_then(|ty| record_pointer(&ty.rust, model)).is_some() {
                "Returns a non-owning Rust view. Follow the native allocation/release contract;\n        /// this wrapper does not free the object. The engine or mutation may invalidate it."
            } else {
                "Follow the original operation's aliasing, ownership and retained-pointer contracts."
            };
            writeln!(
                source,
                "        /// C++: `{}`.\n        ///\n        /// # Safety\n        /// Keep the host and all native objects alive on the game thread. Follow the\n        /// original operation's threading and callback contracts.\n        /// {ownership}\n        #[inline]\n        {declaration} {{\n            {}{}\n        }}",
                function.declaration.replace('`', "'"),
                prelude,
                body
            )?;
            let scope = owner.map(|raw| names[raw].as_str()).unwrap_or("functions");
            let key = format!("{scope}{}::{name}", if view == "ConstObject" { " (const)" } else { "" });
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
                    "        /// Binds C++ `{}` using its compiler-derived virtual slot.\n        ///\n        /// # Safety\n        /// Keep the native object alive until all instance hooks are removed. Calls and\n        /// hooks retain the NativeFunction game-thread, signature and ownership contracts.\n        pub unsafe fn {native_name}(&self, scope: source2rust_host::native_functions::VirtualScope) -> Result<source2rust_host::native_functions::NativeFunction<{args}, {ret}>, crate::NativeAccessError> {{\n            let index = unsafe {{ self.sdk.raw().{slot}()? }};\n            Ok(unsafe {{ source2rust_host::native_functions::NativeFunction::from_virtual(self.as_ptr() as *mut core::ffi::c_void, index as usize, scope)? }})\n        }}",
                    function.declaration
                )?;
                let key = format!("{scope}{}::{native_name}", if view == "ConstObject" { " (const)" } else { "" });
                if snapshot
                    .insert(key.clone(), format!("(VirtualScope) -> NativeFunction<{args}, {ret}>"))
                    .is_some()
                {
                    return Err(format!("ergonomic API collision: {key}").into());
                }
            }
            if owner.is_some() {
                source.push_str("    }\n");
            }
        }
    }
    source.push_str("}\n");
    Ok((source, snapshot))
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
    for function in &model.functions {
        let adapter = function.name.strip_prefix("source2rust_sdk_adapters_");
        let base = adapter.unwrap_or(&function.name);
        let owner = model
            .types
            .keys()
            .filter(|name| base.starts_with(&format!("{name}_")))
            .max_by_key(|name| name.len())
            .cloned();
        let tail = owner.as_ref().map(|owner| &base[owner.len() + 1..]).unwrap_or(base);
        let tail = without_hash(tail);
        let constructor = tail == "construct";
        let native_destructor = tail == "destroy" || (adapter.is_some() && tail == "Destroy");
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
        let explicit_name = model.ergonomic.method_names.contains_key(&function.name);
        let name = model.ergonomic.method_names.get(&function.name).cloned().unwrap_or(name);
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
    let mut counts = BTreeMap::new();
    for method in &result {
        *counts.entry((method.owner.clone(), method.name.clone())).or_insert(0) += 1;
    }
    for method in &mut result {
        if counts[&(method.owner.clone(), method.name.clone())] > 1 && !method.explicit_name {
            let parameters = method
                .function
                .parameters
                .iter()
                .skip(usize::from(method.receiver))
                .map(|(_, ty)| suffix(ty, names))
                .collect::<Vec<_>>();
            if !parameters.is_empty() {
                method.name = format!(
                    "{}_with_{}",
                    if method.constructor { "new" } else { &method.name },
                    parameters.join("_")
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
        if !result.iter().any(|method| &method.function.name == operation) {
            return Err(format!("unknown ergonomic operation {operation}").into());
        }
    }
    Ok(result)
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
    let mut rust = ty.rust.replace("*const ", "const_").replace("*mut ", "mut_");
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

fn snake(value: &str) -> String {
    let chars: Vec<_> = value.chars().collect();
    let mut result = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if !c.is_ascii_alphanumeric() {
            if !result.ends_with('_') && !result.is_empty() {
                result.push('_');
            }
            continue;
        }
        if c.is_ascii_uppercase()
            && i > 0
            && !result.ends_with('_')
            && (chars[i - 1].is_ascii_lowercase()
                || chars[i - 1].is_ascii_digit()
                || (chars[i - 1].is_ascii_uppercase() && chars.get(i + 1).is_some_and(char::is_ascii_lowercase)))
        {
            result.push('_');
        }
        result.push(c.to_ascii_lowercase());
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
