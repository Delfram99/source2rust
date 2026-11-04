use clang::{Accessibility, Entity, EntityKind, TypeKind};
use serde::Deserialize;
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
            parameters.push(format!("{alias} {parameter}"));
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
        : Callback(data, release),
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
            initializers.join(",\n          "),
            callback.register,
            callback.unregister,
            parameters.join(",\n    ")
        )?;

        for suffix in ["Subscribe", "Unsubscribe"] {
            let operation = format!("source2rust::sdk_adapters::{id}_{suffix}");
            let required = config.requirements.entry(operation.clone()).or_default();
            if !required.iter().any(|service| service == "callbacks") {
                required.push("callbacks".into());
            }
            config.functions.push(operation);
        }

        config.generated_adapters.insert(
            format!("source2rust::sdk_adapters::{id}_Subscribe"),
            serde_json::to_string(&(
                interface,
                &callback.owner,
                &callback.register,
                &callback.unregister,
                methods
                    .iter()
                    .map(|method| (method.get_name(), method.get_type().map(|t| t.get_display_name())))
                    .collect::<Vec<_>>(),
            ))?,
        );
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
                .and_then(|t| t.get_declaration())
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
