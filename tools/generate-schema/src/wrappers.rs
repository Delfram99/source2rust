use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use crate::Result;
use crate::emit::{HEADER, identifier, insert, literal};
use crate::model::{Atomic, Category, Field, FieldType, Schema};

enum Access {
    Scalar(&'static str, &'static str),
    Value(String, bool),
    String(bool),
    Collection(String, bool),
    Object(String),
    Handle(String),
}

impl Access {
    fn rust_type(&self) -> String {
        match self {
            Self::Scalar(ty, _) => ty.to_string(),
            Self::Value(ty, _) => ty.clone(),
            Self::String(true) => "String".into(),
            Self::String(false) => "crate::schema::StringPointer".into(),
            Self::Collection(inner, vector) => format!("crate::schema::Schema{}<{inner}>", if *vector { "Vector" } else { "Array" }),
            Self::Object(target) => format!("crate::schema::wrappers::{target}"),
            Self::Handle(target) => format!("crate::schema::EntityHandle<crate::schema::wrappers::{target}>"),
        }
    }
}

fn type_access(ty: &FieldType, schema: &Schema) -> Result<Option<Access>> {
    if ty.category == Category::Builtin {
        return Ok(match ty.name.as_str() {
            "int32" => Some(Access::Scalar("i32", "int")),
            "float32" => Some(Access::Scalar("f32", "float")),
            "bool" => Some(Access::Scalar("bool", "bool")),
            "int8" => Some(Access::Value("i8".into(), true)),
            "uint8" => Some(Access::Value("u8".into(), true)),
            "int16" => Some(Access::Value("i16".into(), true)),
            "uint16" => Some(Access::Value("u16".into(), true)),
            "uint32" => Some(Access::Value("u32".into(), true)),
            "int64" => Some(Access::Value("i64".into(), true)),
            "uint64" => Some(Access::Value("u64".into(), true)),
            "float64" => Some(Access::Value("f64".into(), true)),
            "char" => Some(Access::Value("crate::schema::SchemaChar".into(), true)),
            _ => None,
        });
    }
    if ty.category == Category::DeclaredEnum && schema.enums.contains_key(&ty.name) {
        return Ok(Some(Access::Value(
            format!("crate::schema::enums::{}", identifier(&ty.name)?),
            true,
        )));
    }
    if ty.category == Category::DeclaredClass && schema.classes.contains_key(&ty.name) {
        return Ok(Some(Access::Object(identifier(&ty.name)?)));
    }

    if let Some(inner) = &ty.inner {
        if matches!(ty.category, Category::FixedArray | Category::Pointer) && inner.name == "char" {
            return Ok(Some(Access::String(ty.category != Category::Pointer)));
        }
        if ty.category == Category::FixedArray || ty.atomic == Some(Atomic::Collection) {
            return Ok(
                type_access(inner, schema)?.map(|element| Access::Collection(element.rust_type(), ty.atomic == Some(Atomic::Collection)))
            );
        }

        if inner.category == Category::DeclaredClass && schema.classes.contains_key(&inner.name) {
            if ty.category == Category::Pointer {
                return Ok(Some(Access::Object(identifier(&inner.name)?)));
            }
            if ty.name.starts_with("CHandle<") {
                return Ok(Some(Access::Handle(identifier(&inner.name)?)));
            }
        }
    }

    let primitive = match ty.name.as_str() {
        "AttachmentHandle_t" => return Ok(Some(Access::Value("i8".into(), true))),
        "CUtlSymbolLarge" | "CUtlString" | "CGlobalSymbol" | "CGameSoundEventName" | "string_t" => return Ok(Some(Access::String(true))),
        "Vector2D" => "Vector2D",
        "Vector" | "VectorWS" | "RotationVector" => "Vector",
        "Vector4D" => "Vector4D",
        "QAngle" => "QAngle",
        "Quaternion" => "Quaternion",
        "Color" => "Color",
        "CTransform" | "CTransformWS" => "Transform",
        "matrix3x4_t" => "Matrix3x4",
        "CUtlStringToken" => "StringToken",
        "CEntityIndex" => "EntityIndex",
        "WorldGroupId_t" => "WorldGroupId",
        "CEntityHandle" => {
            return Ok(Some(Access::Value(
                "crate::schema::EntityHandle<crate::schema::wrappers::CEntityInstance>".into(),
                true,
            )));
        }
        name if name.starts_with("CStrongHandle<") || name.starts_with("CStrongHandleCopyable<") || name.starts_with("CWeakHandle<") => {
            return Ok(Some(Access::Value("crate::schema::ResourceHandle".into(), false)));
        }
        _ => return Ok(None),
    };

    Ok(Some(Access::Value(format!("crate::schema::{primitive}"), true)))
}

fn access(field: &Field, schema: &Schema) -> Result<Option<Access>> {
    type_access(&field.ty, schema)
}

// Pointer metadata uses an internal "unknown" name; render the actual pointee
// in documentation without changing the runtime schema representation.
fn documented_type(ty: &FieldType) -> String {
    match (ty.category, &ty.inner) {
        (Category::Pointer, Some(inner)) => format!("{}*", documented_type(inner)),
        (Category::FixedArray, Some(inner)) => format!("{}[{}]", documented_type(inner), ty.array_size.unwrap_or_default()),
        _ => ty.name.clone(),
    }
}

pub fn method_name(field: &str) -> String {
    let mut name = field.strip_prefix("m_").unwrap_or(field);
    for prefix in [
        "vec", "str", "arr", "isz", "uch", "ang", "sz", "fl", "ui", "us", "un", "p_", "h", "p", "b", "i", "n", "v", "f", "e",
    ] {
        if let Some(rest) = name.strip_prefix(prefix)
            && rest.starts_with(|c: char| c.is_ascii_uppercase())
        {
            name = rest;
            break;
        }
    }

    snake_case(name)
}

fn snake_case(name: &str) -> String {
    let chars: Vec<_> = name.chars().collect();
    let mut out = String::new();

    for (index, &ch) in chars.iter().enumerate() {
        if ch.is_ascii_uppercase() && index > 0 {
            let previous = chars[index - 1];
            let follows_word = previous.is_ascii_lowercase() || previous.is_ascii_digit();
            let follows_acronym = previous.is_ascii_uppercase() && chars.get(index + 1).is_some_and(char::is_ascii_lowercase);

            if follows_word || follows_acronym {
                out.push('_');
            }
        }

        out.push(ch.to_ascii_lowercase());
    }

    out
}

fn unique(base: String, names: &mut BTreeSet<String>, prefixes: &[&str]) -> String {
    let mut candidate = base.clone();
    let mut index = 2;

    while prefixes.iter().any(|prefix| names.contains(&format!("{prefix}{candidate}"))) {
        candidate = format!("{base}_{index}");
        index += 1;
    }

    for prefix in prefixes {
        names.insert(format!("{prefix}{candidate}"));
    }

    candidate
}

fn getter(out: &mut String, method: &str, ty: &str, body: &str, context: &str) -> Result<()> {
    writeln!(
        out,
        "    ///\n    /// Panics on invalid object or incompatible schema; use `try_{method}` to handle errors.\n    #[track_caller]\n    pub fn {method}(&self) -> {ty} {{\n        crate::schema::expect_access(self.try_{method}(), {context})\n    }}"
    )?;
    writeln!(
        out,
        "\n    /// Reads `{method}`, returning an error for an invalid object or incompatible schema.\n    pub fn try_{method}(&self) -> Result<{ty}, crate::ApiError> {{\n        {body}\n    }}"
    )?;
    Ok(())
}

fn setter(out: &mut String, method: &str, ty: &str, body: &str, context: &str) -> Result<()> {
    writeln!(
        out,
        "\n    /// Writes `{method}` and notifies networking when applicable.\n    ///\n    /// Panics on failure; use `try_set_{method}` to handle errors.\n    #[track_caller]\n    pub fn set_{method}(&self, value: {ty}) {{\n        crate::schema::expect_access(self.try_set_{method}(value), {context});\n    }}"
    )?;
    writeln!(
        out,
        "\n    /// Writes `{method}` with network notification, returning access errors to the caller.\n    pub fn try_set_{method}(&self, value: {ty}) -> Result<(), crate::ApiError> {{\n        {body}\n    }}"
    )?;
    Ok(())
}

fn is_entity(name: &str, schema: &Schema) -> bool {
    let mut name = Some(name);
    while let Some(current) = name {
        if current == "CEntityInstance" {
            return true;
        }

        name = schema.classes.get(current).and_then(|class| class.parent.as_deref());
    }

    false
}

pub fn generate(schema: &Schema, files: &mut BTreeMap<String, String>) -> Result<()> {
    let mut module = String::from(HEADER);
    writeln!(
        module,
        "//! All {} generated CS2 schema classes.\n//!\n//! Browse the alphabetical [class list](#structs) below, or use rustdoc search\n//! with an engine class name such as `CBaseEntity` or `CCSPlayerPawn`.\n//! Each class page lists its declared fields, engine types and typed accessors.\n//! Inherited fields are available through the linked base class and rustdoc's\n//! **Methods from Deref** sections.\n//!\n//! These are checked paths into engine objects, not owned copies of C++ structs.\n//! Read the [schema guide](crate::schema) for examples and access errors.\n//! The catalog covers the classes and fields selected by this SDK's generator,\n//! not every internal engine type. Field offsets are resolved at runtime.\n//!\n//! See also [enum types](crate::schema::enums) and\n//! [field descriptors](crate::schema::generated::classes).\n",
        schema.classes.len()
    )?;
    module.push_str("#![allow(non_snake_case, non_camel_case_types)]\n\n");

    for (name, class) in &schema.classes {
        let ident = identifier(name)?;
        writeln!(
            module,
            "#[path = {}]\nmod _{ident};\npub use _{ident}::{ident};",
            literal(&format!("{ident}.rs"))
        )?;
        let parent = class
            .parent
            .as_ref()
            .filter(|p| schema.classes.contains_key(*p))
            .map(|p| identifier(p))
            .transpose()?;
        let storage = parent.as_ref().map_or("SchemaObject".to_owned(), |p| format!("super::{p}"));
        let mut docs = format!(
            "/// Checked schema path to an engine `{name}`.\n///\n/// Cloning keeps a path, not the engine object alive. Access resolves the path again.\n/// See the [schema guide](crate::schema) for lifetimes, networking and examples.\n///\n/// # Fields and inheritance\n///\n"
        );
        if let Some(parent) = &parent {
            writeln!(
                docs,
                "/// Inherits from [`{parent}`](crate::schema::wrappers::{parent}). Base-class\n/// fields and methods are available through `Deref`; follow the base class\n/// link for its field table.\n///"
            )?;
        }
        writeln!(
            docs,
            "/// [Field descriptors and metadata](crate::schema::generated::classes::{ident})\n/// are also available for manual schema access.\n///"
        )?;
        if class.fields.is_empty() {
            docs.push_str("/// No declared fields are exposed by this SDK for this class.\n");
        } else {
            docs.push_str(
                "/// The table lists fields declared by this class and selected by the generator.\n/// Read methods returning values and write methods also have fallible `try_*`\n/// variants. Object, handle and collection navigation returns a lazy path;\n/// validation happens when that path is accessed.\n///\n/// | Engine field | Schema type | Read / navigate | Write |\n/// | --- | --- | --- | --- |\n",
            );
        }

        let mut out = String::from(HEADER);
        out.push_str("use source2rust_host::schema::SchemaObject;\n\n");
        let docs_position = out.len();
        writeln!(
            out,
            "#[derive(Debug, Clone, PartialEq, Eq, Hash)]\npub struct {ident}(pub(crate) {storage});\n\nimpl {ident} {{"
        )?;
        writeln!(
            out,
            "    #[allow(dead_code)]\n    pub(crate) fn new(object: SchemaObject) -> Self {{"
        )?;
        match &parent {
            Some(parent) => writeln!(out, "        Self(super::{parent}::new(object))")?,
            None => writeln!(out, "        Self(object)")?,
        }
        out.push_str("    }\n\n    pub(crate) fn object(&self) -> &SchemaObject {\n");
        out.push_str(if parent.is_some() {
            "        self.0.object()\n"
        } else {
            "        &self.0\n"
        });
        out.push_str("    }\n\n");
        out.push_str("    /// Borrows the underlying checked schema path.\n    pub fn schema(&self) -> &crate::schema::SchemaObject {\n        self.object()\n    }\n\n");
        out.push_str("    /// Resolves this path as `T`, returning `None` if validation fails.\n    pub fn cast<T: crate::schema::SchemaRead>(&self) -> Option<T> {\n        T::read_schema(self.object().clone()).ok()\n    }\n\n");
        writeln!(
            out,
            "    /// Checks whether this path currently resolves to the expected engine class.\n    pub fn is_valid(&self) -> bool {{\n        self.object().is_valid(c{})\n    }}",
            literal(name)
        )?;
        if is_entity(name, schema) {
            writeln!(
                out,
                "\n    /// Resolves a full entity handle (index and serial), validating the expected class.\n    pub fn from_handle(handle: i32) -> Option<Self> {{\n        let value = Self::new(SchemaObject::from_entity(handle));\n        value.is_valid().then_some(value)\n    }}"
            )?;
        }

        let mut methods: BTreeSet<String> = ["new", "object", "schema", "cast", "is_valid", "from_handle", "parent"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        let mut constants: BTreeSet<String> = ["CLASS"].into_iter().map(str::to_owned).collect();
        let mut descriptors = String::new();

        for field in &class.fields {
            let access = access(field, schema)?;
            let prefixes: &[&str] = match &access {
                Some(Access::Scalar(_, _) | Access::Value(_, true) | Access::String(true)) => &["", "try_", "set_", "try_set_"],
                Some(Access::Value(_, false) | Access::String(false)) => &["", "try_"],
                Some(Access::Handle(_)) => &["", "set_", "try_set_"],
                _ => &[""],
            };
            let method = unique(identifier(&method_name(&field.name))?, &mut methods, prefixes);
            let constant = unique(
                identifier(&snake_case(field.name.strip_prefix("m_").unwrap_or(&field.name)).to_uppercase())?,
                &mut constants,
                &[""],
            );
            let Some(access) = access else {
                writeln!(
                    docs,
                    "/// | `{}` | `{}` | Metadata only; no typed accessor | None |",
                    field.name,
                    documented_type(&field.ty)
                )?;
                eprintln!("Warning: no accessor for {}::{} ({})", name, field.name, field.ty.name);
                continue;
            };

            let marker = access.rust_type();
            let read_type = match &access {
                Access::Handle(target) => format!("crate::schema::wrappers::{target}"),
                Access::String(_) => "String".into(),
                _ => marker.clone(),
            };
            let write = match &access {
                Access::Scalar(_, _) | Access::Value(_, true) | Access::String(true) => {
                    format!("[`set_{method}()`](Self::set_{method})")
                }
                Access::Handle(_) => format!("[`set_{method}(i32)`](Self::set_{method}) (full handle)"),
                Access::Object(_) => "Through the returned object".into(),
                Access::Collection(_, _) => "Through supported collection operations".into(),
                Access::Value(_, false) | Access::String(false) => "Read only".into(),
            };

            writeln!(
                docs,
                "/// | `{}` | `{}` | [`{method}()`](Self::{method}) → `{}` | {write} |",
                field.name,
                documented_type(&field.ty),
                read_type.replace("crate::schema::", "")
            )?;
            writeln!(
                descriptors,
                "\n/// Typed descriptor for `{}::{}`; offsets are resolved at runtime.\npub const {constant}: crate::schema::SchemaField<{marker}> = crate::schema::SchemaField::new(c{}, c{});",
                name,
                field.name,
                literal(name),
                literal(&field.name)
            )?;
            let member = format!("let field = &fields::{constant};");
            let context = literal(&format!("{name}::{}", field.name));
            writeln!(
                out,
                "\n    /// Accesses engine field `{}::{}` (`{}`).",
                name,
                field.name,
                documented_type(&field.ty)
            )?;
            match access {
                Access::Scalar(ty, api) => {
                    getter(
                        &mut out,
                        &method,
                        ty,
                        &format!("{member}\n        self.object().get_{api}(field.class, field.field)"),
                        &context,
                    )?;
                    setter(
                        &mut out,
                        &method,
                        ty,
                        &format!("{member}\n        self.object().set_{api}(field.class, field.field, value, true)"),
                        &context,
                    )?;
                }
                Access::Value(ty, writable) => {
                    getter(
                        &mut out,
                        &method,
                        &ty,
                        &format!(
                            "{member}\n        <{ty} as crate::schema::SchemaRead>::read_schema(self.object().follow(field.class, field.field))"
                        ),
                        &context,
                    )?;
                    if writable {
                        setter(
                            &mut out,
                            &method,
                            &ty,
                            &format!(
                                "{member}\n        crate::schema::SchemaWrite::write_schema(&value, &self.object().follow(field.class, field.field))"
                            ),
                            &context,
                        )?;
                    }
                }
                Access::String(writable) => {
                    getter(
                        &mut out,
                        &method,
                        "String",
                        &format!("{member}\n        self.object().follow(field.class, field.field).read_string()"),
                        &context,
                    )?;
                    if writable {
                        setter(
                            &mut out,
                            &method,
                            "&str",
                            &format!("{member}\n        self.object().follow(field.class, field.field).write_string(value, true)"),
                            &context,
                        )?;
                    }
                }
                Access::Collection(_, _) => {
                    writeln!(
                        out,
                        "    pub fn {method}(&self) -> {marker} {{\n        {member}\n        <{marker}>::new(self.object().follow(field.class, field.field))\n    }}"
                    )?;
                }
                Access::Object(target) => {
                    writeln!(
                        out,
                        "    pub fn {method}(&self) -> super::{target} {{\n        {member}\n        super::{target}::new(self.object().follow(field.class, field.field))\n    }}"
                    )?;
                }
                Access::Handle(target) => {
                    writeln!(
                        out,
                        "    pub fn {method}(&self) -> super::{target} {{\n        {member}\n        super::{target}::new(self.object().entity(field.class, field.field))\n    }}"
                    )?;
                    setter(
                        &mut out,
                        &method,
                        "i32",
                        &format!("{member}\n        self.object().set_handle(field.class, field.field, value, true)"),
                        &context,
                    )?;
                }
            }
        }

        if let Some(parent) = &parent {
            writeln!(
                out,
                "\n    /// Views the same checked path as its `{parent}` base class.\n    pub fn parent(&self) -> super::{parent} {{\n        self.0.clone()\n    }}"
            )?;
        }
        out.push_str("}\n");
        writeln!(
            out,
            "\nimpl crate::schema::SchemaRead for {ident} {{\n    fn read_schema(object: SchemaObject) -> Result<Self, crate::ApiError> {{\n        let value = Self::new(object);\n        if value.is_valid() {{\n            Ok(value)\n        }} else {{\n            Err(crate::ApiError::SchemaAccessFailed)\n        }}\n    }}\n}}"
        )?;

        if let Some(parent) = parent {
            writeln!(
                out,
                "\nimpl core::ops::Deref for {ident} {{\n    type Target = super::{parent};\n\n    fn deref(&self) -> &Self::Target {{\n        &self.0\n    }}\n}}"
            )?;
        }
        out.insert_str(docs_position, &docs);
        if !descriptors.is_empty() {
            out.insert_str(HEADER.len(), &format!("use super::super::classes::{ident} as fields;\n"));
        }
        files
            .get_mut(&format!("classes/{ident}.rs"))
            .ok_or("class description missing")?
            .push_str(&descriptors);
        insert(files, format!("wrappers/{ident}.rs"), out)?;
    }

    insert(files, "wrappers/mod.rs".into(), module)?;
    files
        .get_mut("mod.rs")
        .ok_or("schema module missing")?
        .push_str("\n/// Typed, checked accessors for engine schema classes.\npub mod wrappers;\n");

    Ok(())
}
