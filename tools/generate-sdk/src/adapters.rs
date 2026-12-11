use clang::{Accessibility, Entity, EntityKind, TypeKind};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use crate::{Config, Result, model};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Collection {
    pub cpp: String,
    kind: CollectionKind,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum CollectionKind {
    Vector,
    Map,
    Dict,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Callback {
    owner: String,
    register: String,
    unregister: String,
    #[serde(default)]
    any_thread: bool,
}

pub fn collections(config: &mut Config) -> Result<String> {
    let mut source = String::from("#include <type_traits>\n#include <utility>\n#include <memory>\n#include <stdexcept>\n");

    for (alias, collection) in &config.collections {
        if model::identifier(alias) != *alias || config.aliases.contains_key(alias) {
            return Err(format!("invalid or conflicting collection name {alias}").into());
        }

        writeln!(source, "\nusing {alias} = {};", collection.cpp)?;
        writeln!(source, "\nnamespace source2rust::sdk_adapters\n{{")?;

        let mut add = |name: &str, result: &str, args: &str, body: &str| -> Result<()> {
            let name = format!("{alias}_{name}");
            writeln!(source, "\ninline {result} {name}({args})\n{{\n    {body}\n}}")?;
            config.functions.push(format!("source2rust::sdk_adapters::{name}"));

            Ok(())
        };

        add(
            "Count",
            &format!("decltype(std::declval<const {alias}&>().Count())"),
            &format!("const {alias}* self"),
            "return self->Count();",
        )?;

        let check = "if (!self->IsValidIndex(index))\n        throw std::out_of_range(\"collection index\");";
        match collection.kind {
            CollectionKind::Vector => {
                let value = format!("std::remove_cvref_t<decltype(std::declval<{alias}&>()[0])>");
                add(
                    "At",
                    &format!("const {value}*"),
                    &format!("const {alias}* self, int index"),
                    &format!("{check}\n\n    return std::addressof((*self)[index]);"),
                )?;
                add(
                    "AtMut",
                    &format!("{value}*"),
                    &format!("{alias}* self, int index"),
                    &format!("{check}\n\n    return std::addressof((*self)[index]);"),
                )?;
                add(
                    "Add",
                    "int",
                    &format!("{alias}* self, const {value}* value"),
                    "return self->AddToTail(*value);",
                )?;
                add(
                    "Remove",
                    "void",
                    &format!("{alias}* self, int index"),
                    &format!("{check}\n\n    self->Remove(index);"),
                )?;
            }
            CollectionKind::Map => {
                let index = format!("decltype(std::declval<const {alias}&>().FirstInorder())");
                let value = format!("std::remove_cvref_t<decltype(std::declval<{alias}&>().Element(0))>");
                let key = format!("std::remove_cvref_t<decltype(std::declval<const {alias}&>().Key(0))>");
                add("First", &index, &format!("const {alias}* self"), "return self->FirstInorder();")?;
                add(
                    "Next",
                    &index,
                    &format!("const {alias}* self, {index} index"),
                    &format!("{check}\n\n    return self->NextInorder(index);"),
                )?;
                add(
                    "IsValidIndex",
                    "bool",
                    &format!("const {alias}* self, {index} index"),
                    "return self->IsValidIndex(index);",
                )?;
                add(
                    "Key",
                    &format!("const {key}*"),
                    &format!("const {alias}* self, {index} index"),
                    &format!("{check}\n\n    return std::addressof(self->Key(index));"),
                )?;
                add(
                    "At",
                    &format!("const {value}*"),
                    &format!("const {alias}* self, {index} index"),
                    &format!("{check}\n\n    return std::addressof(self->Element(index));"),
                )?;
                add(
                    "AtMut",
                    &format!("{value}*"),
                    &format!("{alias}* self, {index} index"),
                    &format!("{check}\n\n    return std::addressof(self->Element(index));"),
                )?;
                add(
                    "Find",
                    &index,
                    &format!("const {alias}* self, const {key}* key"),
                    "return self->Find(*key);",
                )?;
                add(
                    "Insert",
                    &index,
                    &format!("{alias}* self, const {key}* key, const {value}* value"),
                    "return self->Insert(*key, *value);",
                )?;
                add(
                    "Remove",
                    "void",
                    &format!("{alias}* self, {index} index"),
                    &format!("{check}\n\n    self->RemoveAt(index);"),
                )?;
            }
            CollectionKind::Dict => {
                let index = format!("decltype(std::declval<const {alias}&>().First())");
                let value = format!("std::remove_cvref_t<decltype(std::declval<{alias}&>().Element(0))>");
                add("First", &index, &format!("const {alias}* self"), "return self->First();")?;
                add(
                    "Next",
                    &index,
                    &format!("const {alias}* self, {index} index"),
                    &format!("{check}\n\n    return self->Next(index);"),
                )?;
                add(
                    "IsValidIndex",
                    "bool",
                    &format!("const {alias}* self, {index} index"),
                    "return self->IsValidIndex(index);",
                )?;
                add(
                    "Key",
                    "const char*",
                    &format!("const {alias}* self, {index} index"),
                    &format!("{check}\n\n    return self->GetElementName(index);"),
                )?;
                add(
                    "At",
                    &format!("const {value}*"),
                    &format!("const {alias}* self, {index} index"),
                    &format!("{check}\n\n    return std::addressof(self->Element(index));"),
                )?;
                add(
                    "AtMut",
                    &format!("{value}*"),
                    &format!("{alias}* self, {index} index"),
                    &format!("{check}\n\n    return std::addressof(self->Element(index));"),
                )?;
                add(
                    "Find",
                    &index,
                    &format!("const {alias}* self, const char* key"),
                    "return self->Find(key);",
                )?;
                add(
                    "Insert",
                    &index,
                    &format!("{alias}* self, const char* key, const {value}* value"),
                    "return self->Insert(key, *value);",
                )?;
                add(
                    "Remove",
                    "void",
                    &format!("{alias}* self, {index} index"),
                    &format!("{check}\n\n    self->RemoveAt(index);"),
                )?;
            }
        }

        add("RemoveAll", "void", &format!("{alias}* self"), "self->RemoveAll();")?;
        writeln!(source, "}}")?;
    }

    Ok(source)
}

pub fn callbacks(root: Entity<'_>, config: &mut Config) -> Result<String> {
    let mut declarations = BTreeMap::new();
    model::index(root, &mut declarations);
    let mut source = String::new();
    if !config.callbacks.is_empty() {
        source.push_str("#include \"callbacks.hpp\"\n");
    }

    for (interface, callback) in &config.callbacks {
        if callback.register == callback.unregister {
            return Err(format!(
                "{interface}: register and unregister must be distinct methods on {}",
                callback.owner
            )
            .into());
        }

        let entity = *declarations
            .get(interface)
            .ok_or_else(|| format!("callback interface {interface} not found"))?;
        let methods = virtual_methods(entity)?;
        if methods.is_empty() {
            return Err(format!("{interface} has no callback methods").into());
        }

        let owner = declarations
            .get(&callback.owner)
            .ok_or_else(|| format!("callback owner {} not found", callback.owner))?;

        for method_name in [&callback.register, &callback.unregister] {
            let valid = owner
                .get_children()
                .into_iter()
                .filter(|m| m.get_name().as_ref() == Some(method_name))
                .filter(|m| {
                    m.get_accessibility() == Some(Accessibility::Public)
                        && !m.is_static_method()
                        && m.get_result_type().is_some_and(|r| r.get_kind() == TypeKind::Void)
                        && m.get_arguments().is_some_and(|args| {
                            args.len() == 1
                                && args[0].get_type().is_some_and(|t| {
                                    t.get_kind() == TypeKind::Pointer
                                        && t.get_pointee_type().is_some_and(|p| p.get_display_name() == *interface)
                                })
                        })
                })
                .count();
            if valid != 1 {
                return Err(format!(
                    "{interface}: {}::{method_name} must be an unambiguous public void registration method taking {interface}*",
                    callback.owner
                )
                .into());
            }
        }

        let id = model::identifier(interface);
        let mut parameters = vec![format!("{}* owner", callback.owner), "void* data".into()];
        let mut initializers = vec!["owner(owner)".into()];
        let mut fields = String::new();
        let mut overrides = String::new();
        let mut callback_names = Vec::new();
        writeln!(source, "\nnamespace source2rust::sdk_adapters\n{{")?;

        for (i, method) in methods.iter().enumerate() {
            let name = method.get_name().ok_or("unnamed callback method")?;
            let result = method.get_result_type().ok_or("callback without result")?.get_canonical_type();
            if matches!(
                result.get_kind(),
                TypeKind::Record | TypeKind::LValueReference | TypeKind::RValueReference
            ) {
                return Err(format!("{interface}::{name}: callback results require a scalar, pointer or void type").into());
            }

            let native_result = result.get_display_name();
            let mut native_args = Vec::new();
            let mut wire_args = vec!["void*".to_string()];
            let mut call_args = vec!["Data()".to_string()];

            for (j, argument) in method.get_arguments().unwrap_or_default().into_iter().enumerate() {
                let ty = model::parameter_type(*method, j, argument)?;
                let native = ty.get_display_name();
                native_args.push(format!("std::type_identity_t<{native}> a{j}"));
                match ty.get_kind() {
                    TypeKind::Record => {
                        wire_args.push(format!("const {native}*"));
                        call_args.push(format!("std::addressof(a{j})"));
                    }
                    TypeKind::LValueReference => {
                        wire_args.push(format!(
                            "{}*",
                            ty.get_pointee_type().ok_or("reference without pointee")?.get_display_name()
                        ));
                        call_args.push(format!("std::addressof(a{j})"));
                    }
                    TypeKind::RValueReference => {
                        return Err(format!("{interface}::{name}: consuming callbacks require an explicit ownership adapter").into());
                    }
                    _ => {
                        wire_args.push(native);
                        call_args.push(format!("a{j}"));
                    }
                }
            }

            let alias = format!("{id}_Callback{i}");
            writeln!(source, "using {alias} = {native_result} (*)({});", wire_args.join(", "))?;
            let parameter = if methods.iter().filter(|m| m.get_name().as_deref() == Some(&name)).count() > 1 {
                format!("{name}_{i}")
            } else {
                name.clone()
            };
            // This signature is part of the operation key. Spell the alias the same
            // way inside and outside the adapter namespace.
            parameters.push(format!("source2rust::sdk_adapters::{alias} {parameter}"));
            initializers.push(format!("callback{i}({parameter})"));
            callback_names.push(parameter);
            writeln!(fields, "    {alias} callback{i};")?;

            let qualifier = if method.is_const_method() { " const" } else { "" };
            writeln!(
                overrides,
                "\n    {native_result} {name}({}){qualifier} override\n    {{",
                native_args.join(", ")
            )?;

            let is_void = result.get_kind() == TypeKind::Void;
            if !is_void {
                writeln!(overrides, "        {native_result} result{{}};\n")?;
            }

            let assign = if is_void { "" } else { "result = " };
            writeln!(
                overrides,
                "        if (callback{i})
            Dispatch([&] {{ {assign}callback{i}({}); }});",
                call_args.join(", ")
            )?;
            if !is_void {
                writeln!(overrides, "\n        return result;")?;
            }
            writeln!(overrides, "    }}")?;
        }

        parameters.push("void (*release)(void*)".into());
        let args = callback_names.join(", ");
        writeln!(
            source,
            "
struct {id}_Proxy final : {interface}, source2rust::raw_sdk::Callback
{{
    {}* owner;
{fields}
    {id}_Proxy(
        {})
        : Callback(data, release{}),
          {}
    {{
    }}

    void Attach() override
    {{
        owner->{}(this);
    }}

    void Detach() noexcept override
    {{
        owner->{}(this);
    }}
{overrides}}};

inline uint64_t {id}_Subscribe(
    {})
{{
    if (!owner)
        return 0;

    return source2rust::raw_sdk::Subscribe(std::make_shared<{id}_Proxy>(owner, data, {args}, release));
}}

inline bool {id}_Unsubscribe(uint64_t token)
{{
    return source2rust::raw_sdk::Unsubscribe(token);
}}
}}",
            callback.owner,
            parameters.join(",\n        "),
            if callback.any_thread { ", true" } else { "" },
            initializers.join(",\n          "),
            callback.register,
            callback.unregister,
            parameters.join(",\n    ")
        )?;

        for suffix in ["Subscribe", "Unsubscribe"] {
            let operation = format!("source2rust::sdk_adapters::{id}_{suffix}");
            config.requirements.entry(operation.clone()).or_default().insert("callbacks".into());
            config.functions.push(operation);
        }

        let mut contract = serde_json::to_string(&(
            interface,
            &callback.owner,
            &callback.register,
            &callback.unregister,
            methods
                .iter()
                .map(|method| {
                    (
                        method.get_name(),
                        method.get_type().map(|t| t.get_canonical_type().get_display_name()),
                    )
                })
                .collect::<Vec<_>>(),
        ))?;
        if callback.any_thread {
            contract.push_str("\nany-thread-v1");
        }
        config
            .generated_adapters
            .insert(format!("source2rust::sdk_adapters::{id}_Subscribe"), contract);
    }

    Ok(source)
}

fn hook_methods<'tu>(root: Entity<'tu>, config: &Config) -> BTreeMap<String, Entity<'tu>> {
    let mut declarations = BTreeMap::new();
    model::index(root, &mut declarations);
    let mut methods = BTreeMap::new();
    fn visit<'tu>(entity: Entity<'tu>, methods: &mut BTreeMap<String, Entity<'tu>>, seen: &mut BTreeSet<String>) {
        let Some(owner) = model::qualified(entity) else { return };
        if !seen.insert(owner.clone()) {
            return;
        }

        for child in entity.get_children() {
            if child.get_kind() == EntityKind::BaseSpecifier {
                if let Some(base) = child.get_type().and_then(model::type_declaration) {
                    visit(base, methods, seen);
                }
            } else if child.get_kind() == EntityKind::Method
                && child.is_virtual_method()
                && child.get_accessibility() == Some(Accessibility::Public)
                && !child.is_variadic()
                && child.get_type().and_then(|ty| ty.get_ref_qualifier()).is_none()
            {
                methods.insert(
                    format!(
                        "{owner}::{} {}",
                        child.get_name().unwrap(),
                        child.get_type().unwrap().get_display_name()
                    ),
                    child,
                );
            }
        }
    }

    let mut seen = BTreeSet::new();
    for name in &config.types {
        if let Some(entity) = declarations.get(name) {
            visit(*entity, &mut methods, &mut seen);
        }
    }

    methods
}

pub fn native_hook_probes(root: Entity<'_>, config: &Config) -> Result<String> {
    if !config.typed_virtual_hooks {
        return Ok(String::new());
    }

    let mut source = String::from(
        r#"
#include <type_traits>
template<class T, class = void> struct RSHookType { static constexpr bool returns = false; };
template<class T> struct RSHookType<T, std::void_t<decltype(sizeof(T))>> {
    static constexpr bool returns = std::is_default_constructible_v<T> && std::is_copy_constructible_v<T>
        && std::is_copy_assignable_v<T> && std::is_nothrow_destructible_v<T>;
};
"#,
    );

    for (declaration, method) in hook_methods(root, config) {
        let hash = hex::encode(Sha256::digest(declaration.as_bytes()));
        let result = method.get_result_type().unwrap().get_canonical_type();
        if result.get_kind() == TypeKind::Record {
            writeln!(
                source,
                "inline constexpr bool RSHookReturn_{hash} = RSHookType<{}>::returns;",
                result.get_display_name()
            )?;
        }

        for (i, arg) in method.get_arguments().unwrap_or_default().into_iter().enumerate() {
            let ty = model::parameter_type(method, i, arg)?;
            if matches!(ty.get_kind(), TypeKind::Record | TypeKind::LValueReference) && template_arguments_complete(ty) {
                writeln!(
                    source,
                    "inline constexpr bool RSHookArgument_{hash}_{i} = RSHookType<std::remove_reference_t<{}>>::returns;",
                    ty.get_display_name()
                )?;
            }
        }
    }

    Ok(source)
}

fn template_arguments_complete(ty: clang::Type<'_>) -> bool {
    let ty = ty.get_canonical_type();
    if ty.get_kind() == TypeKind::LValueReference {
        return ty.get_pointee_type().is_some_and(template_arguments_complete);
    }

    ty.get_template_argument_types().is_none_or(|args| {
        args.into_iter().flatten().all(|arg| {
            let arg = arg.get_canonical_type();
            arg.get_kind() != TypeKind::Record
                || (arg.get_declaration().is_some_and(|decl| {
                    decl.get_definition().is_some() || decl.get_template().is_some_and(|template| template.get_definition().is_some())
                }) && template_arguments_complete(arg))
        })
    })
}

pub fn native_hooks(root: Entity<'_>, config: &mut Config) -> Result<String> {
    if !config.typed_virtual_hooks {
        return Ok(String::new());
    }

    let methods = hook_methods(root, config);
    let mut declarations = BTreeMap::new();
    model::index(root, &mut declarations);
    let mut source = String::from("#include \"hooks.hpp\"\n");
    let mut names = BTreeMap::<String, usize>::new();

    for method in methods.values() {
        *names.entry(model::qualified(*method).unwrap()).or_default() += 1;
    }

    for (declaration, method) in methods {
        let qualified = model::qualified(method).ok_or("unnamed virtual method")?;
        if config.exclusion(&qualified, &declaration).is_some() {
            continue;
        }

        let owner = model::qualified(method.get_semantic_parent().ok_or("method without owner")?).ok_or("unnamed owner")?;
        let result = method.get_result_type().ok_or("method without return")?.get_canonical_type();
        if matches!(result.get_kind(), TypeKind::LValueReference | TypeKind::RValueReference)
            || (result.get_kind() == TypeKind::Record && result.get_sizeof().is_err())
        {
            config.unsupported_adapters.insert(
                format!("virtual hook: {declaration}"),
                "Reference or incomplete return values cannot be stored by KHook.".into(),
            );
            continue;
        }

        let args = method
            .get_arguments()
            .unwrap_or_default()
            .into_iter()
            .enumerate()
            .map(|(index, arg)| model::parameter_type(method, index, arg))
            .collect::<Result<Vec<_>>>()?;
        if args.iter().any(|ty| ty.get_display_name().contains("__va_list_tag")) {
            config.unsupported_adapters.insert(
                format!("virtual hook: {declaration}"),
                "Compiler va_list arguments require a native variadic adapter.".into(),
            );
            continue;
        }
        if args.iter().any(|ty| {
            ty.get_kind() == TypeKind::RValueReference
                || (ty.get_kind() == TypeKind::Record && ty.get_sizeof().is_err())
                || (ty.get_kind() == TypeKind::LValueReference && ty.get_pointee_type().is_none_or(|p| p.get_sizeof().is_err()))
        }) {
            config.unsupported_adapters.insert(
                format!("virtual hook: {declaration}"),
                "Rvalue references or incomplete arguments require a dedicated hook adapter.".into(),
            );
            continue;
        }
        if args.iter().copied().chain([result]).any(nested_callback_adapter) {
            config.unsupported_adapters.insert(
                format!("virtual hook: {declaration}"),
                "Nested callbacks with C++ values or references require a dedicated adapter.".into(),
            );
            continue;
        }

        let name = method.get_name().unwrap();
        let signature = args.iter().map(|ty| ty.get_display_name()).collect::<Vec<_>>().join(", ");
        let callback_args = args.iter().map(|ty| {
            let ty = ty.get_display_name();
            format!(", std::add_pointer_t<std::conditional_t<std::is_reference_v<{ty}>, std::remove_reference_t<{ty}>, std::remove_cv_t<{ty}>>>")
        })
            .collect::<String>();
        let const_ = if method.is_const_method() { " const" } else { "" };
        let hash = hex::encode(Sha256::digest(declaration.as_bytes()));
        if result.get_kind() == TypeKind::Record {
            let probe = declarations
                .get(&format!("RSHookReturn_{hash}"))
                .ok_or("missing virtual hook return probe")?;
            if !matches!(
                probe.evaluate(),
                Some(clang::EvaluationResult::UnsignedInteger(1) | clang::EvaluationResult::SignedInteger(1))
            ) {
                config.unsupported_adapters.insert(
                    format!("virtual hook: {declaration}"),
                    "KHook requires a default-constructible, copyable return value with a noexcept destructor.".into(),
                );
                continue;
            }
        }

        let id = format!("{}_Hook{}_{}", model::identifier(&owner), model::identifier(&name), &hash[..8]);
        let result = result.get_display_name();
        writeln!(
            source,
            r#"
namespace source2rust::sdk_adapters
{{
using {id}_Result = {result};
using {id}_Method = {id}_Result ({owner}::*)({signature}){const_};
using {id}_Callback = int (*)(void*, bool, {owner}*{callback_args}, {id}_Result*);
inline uint64_t {id}({owner}* sample, bool whole_vtable, bool post, bool any_thread, {id}_Callback callback, void* data, void (*release)(void*))
{{
#ifdef RS_BINDINGS_PARSE
    return 0;
#else
    return source2rust::raw_sdk::SubscribeNativeHook(static_cast<{id}_Method>(&{qualified}), sample, whole_vtable, post, any_thread, callback, data, release);
#endif
}}
}}
"#
        )?;
        let operation = format!("source2rust::sdk_adapters::{id}");
        let mut public = format!("hook_{}", crate::ergonomic::snake(&name));
        if names[&qualified] > 1 {
            let suffix = if signature.is_empty() {
                "default".into()
            } else {
                crate::ergonomic::snake(&model::identifier(&signature))
            };
            public.push_str(&format!("_with_{suffix}{}", if method.is_const_method() { "_const" } else { "" }));
        }
        if !config
            .ergonomic
            .method_names
            .keys()
            .any(|name| name == &operation || name.strip_suffix('*').is_some_and(|prefix| operation.starts_with(prefix)))
        {
            config.ergonomic.method_names.insert(operation.clone(), public);
        }
        config.adapters.entry(qualified.clone()).or_default().push(operation.clone());
        config.functions.push(operation.clone());
        config
            .requirements
            .entry(operation.clone())
            .or_default()
            .insert("typed_hooks".into());
        config
            .subscriptions
            .insert(operation.clone(), "source2rust::sdk_adapters::NativeHook_Unsubscribe".into());
        config.generated_adapters.insert(
            operation,
            format!("typed-virtual-hook-v1:{declaration}:borrowed-arguments:actions-0-2"),
        );
    }

    source.push_str("\nnamespace source2rust::sdk_adapters { inline bool NativeHook_Unsubscribe(uint64_t token) { return source2rust::raw_sdk::Unsubscribe(token); } }\n");
    config.functions.push("source2rust::sdk_adapters::NativeHook_Unsubscribe".into());

    Ok(source)
}

fn nested_callback_adapter(ty: clang::Type<'_>) -> bool {
    let ty = ty.get_canonical_type();
    match ty.get_kind() {
        TypeKind::Pointer | TypeKind::LValueReference => ty.get_pointee_type().is_some_and(nested_callback_adapter),
        TypeKind::FunctionPrototype => {
            ty.is_variadic()
                || ty
                    .get_argument_types()
                    .unwrap_or_default()
                    .into_iter()
                    .chain(ty.get_result_type())
                    .any(|ty| {
                        matches!(
                            ty.get_canonical_type().get_kind(),
                            TypeKind::Record | TypeKind::LValueReference | TypeKind::RValueReference
                        ) || nested_callback_adapter(ty)
                    })
        }
        _ => false,
    }
}

pub fn steam_callbacks(root: Entity<'_>, config: &mut Config) -> Result<String> {
    if !config.steam_callbacks {
        return Ok(String::new());
    }

    let mut declarations = BTreeMap::new();
    model::index(root, &mut declarations);
    let mut source = String::from("#include <steam/steam_api_common.h>\n#include \"callbacks.hpp\"\n");

    for name in config.types.clone() {
        let Some(entity) = declarations.get(&name) else { continue };

        let callback_id = entity
            .get_children()
            .into_iter()
            .filter(|child| child.get_kind() == EntityKind::EnumDecl)
            .flat_map(|child| child.get_children())
            .find(|value| value.get_name().as_deref() == Some("k_iCallback"))
            .and_then(|value| value.get_enum_constant_value());
        let Some((callback_id, _)) = callback_id else { continue };

        let id = model::identifier(&name);
        writeln!(
            source,
            r#"
namespace source2rust::sdk_adapters
{{
using {id}_Notification = void (*)(void*, const {name}*, bool);

struct {id}_SteamProxy final : source2rust::raw_sdk::Callback
{{
    {id}_Notification callback;
    SteamAPICall_t call;
    CCallbackManual<{id}_SteamProxy, {name}, true> notification;
    CCallResult<{id}_SteamProxy, {name}> result;

    {id}_SteamProxy(SteamAPICall_t call, {id}_Notification callback, void* data, void (*release)(void*))
        : Callback(data, release), callback(callback), call(call) {{}}

    void Attach() override
    {{
        if (call)
        {{
            result.SetGameserverFlag();
            result.Set(call, this, &{id}_SteamProxy::OnResult);
        }}
        else
            notification.Register(this, &{id}_SteamProxy::OnNotification);
    }}

    void Detach() noexcept override
    {{
        notification.Unregister();
        result.Cancel();
    }}

    void OnNotification({name}* value)
    {{
        Dispatch([&] {{ callback(Data(), value, false); }});
    }}

    void OnResult({name}* value, bool failed)
    {{
        auto keep_alive = shared_from_this();
        Dispatch([&] {{ callback(Data(), value, failed); }});
    }}
}};

inline uint64_t {id}_Subscribe({id}_Notification callback, void* data, void (*release)(void*))
{{
    if (!callback || !release)
        return 0;
    return source2rust::raw_sdk::Subscribe(std::make_shared<{id}_SteamProxy>(0, callback, data, release));
}}

inline uint64_t {id}_CallResult(SteamAPICall_t call, {id}_Notification callback, void* data, void (*release)(void*))
{{
    if (!call || !callback || !release)
        return 0;
    return source2rust::raw_sdk::Subscribe(std::make_shared<{id}_SteamProxy>(call, callback, data, release));
}}

inline bool {id}_Unsubscribe(uint64_t token)
{{
    return source2rust::raw_sdk::Unsubscribe(token);
}}
}}
"#
        )?;
        let cancel = format!("source2rust::sdk_adapters::{id}_Unsubscribe");

        for suffix in ["Subscribe", "CallResult", "Unsubscribe"] {
            let operation = format!("source2rust::sdk_adapters::{id}_{suffix}");
            config.functions.push(operation.clone());
            config.requirements.entry(operation.clone()).or_default().insert("callbacks".into());
            config
                .generated_adapters
                .insert(operation.clone(), format!("steam-gameserver-v1:{name}:{callback_id}:{suffix}"));
            if suffix != "Unsubscribe" {
                config.subscriptions.insert(operation, cancel.clone());
            }
        }
    }

    Ok(source)
}

fn virtual_methods(entity: Entity<'_>) -> Result<Vec<Entity<'_>>> {
    fn visit<'tu>(entity: Entity<'tu>, found: &mut BTreeMap<String, Entity<'tu>>, visited: &mut BTreeSet<String>) -> Result<()> {
        if !visited.insert(model::qualified(entity).ok_or("unnamed interface")?) {
            return Ok(());
        }

        for base in entity
            .get_children()
            .into_iter()
            .filter(|m| m.get_kind() == EntityKind::BaseSpecifier)
        {
            let base = base
                .get_type()
                .and_then(model::type_declaration)
                .ok_or("incomplete callback base")?;
            visit(base, found, visited)?;
        }

        for method in entity
            .get_children()
            .into_iter()
            .filter(|m| m.get_kind() == EntityKind::Method && m.is_virtual_method())
        {
            if method.get_accessibility() != Some(Accessibility::Public)
                || method.is_variadic()
                || method.get_type().and_then(|t| t.get_ref_qualifier()).is_some()
            {
                return Err("callback interfaces require public, non-variadic, unqualified virtual methods".into());
            }

            let key = format!("{}:{}", method.get_name().unwrap(), method.get_type().unwrap().get_display_name());
            found.insert(key, method);
        }

        Ok(())
    }

    let mut found = BTreeMap::new();
    visit(entity, &mut found, &mut BTreeSet::new())?;

    Ok(found.into_values().collect())
}
